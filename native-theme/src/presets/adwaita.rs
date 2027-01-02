//! The `adwaita` preset's builder (spec §6): GNOME's libadwaita, light and
//! dark.
//!
//! The builder runs in three steps: the preset's constants, one table per
//! scheme for the colours and plain constants for the rest; the colour roles
//! and the globals made from them; the widgets derived from the roles, the
//! globals and the colours. A widget's colour that is a role's colour is
//! taken from the roles, not from a second copy of the constant. The system's
//! settings ([`ResolveInputs::system`]) are laid over the constants where
//! given, and what 0.7.2's portal reader derives from them the builder
//! derives (spec §8, "The GNOME part"): from the accent, the accent's fill,
//! the tint of selected rows and of selected text, the tab's indicator, the
//! info status, and, through libadwaita's standalone colour (the
//! `adw_standalone` kernel), the focus ring and the links;
//! from the UI font, the body and the type scale libadwaita sizes as a share
//! of it; the monospace font, the text's hinting, the overlay scroll bars, the
//! icon and cursor themes, the title bar's buttons, the mouse's settings, the
//! switch's marks and the caret's blink as given, the icon theme in both
//! schemes.
//!
//! The active palette ([`ResolveInputs::palette`]) and then an explicit
//! accent ([`ResolveInputs::accent`]) are laid over the system's settings
//! (spec §6, resolution step 2, layer 3). A palette states the roles its
//! slots name (spec §7, "The roles a palette states"), and each slot whose
//! libadwaita colour has the slot's name replaces that colour and every
//! widget colour the preset takes from it (libadwaita 1.10.0
//! `src/stylesheet/_colors.scss:12-71`): `window_bg` is `window_bg_color`,
//! so also the inactive title bar (`headerbar_backdrop_color`,
//! `_colors.scss:43`); `view_bg` is `view_bg_color`; `header_bg` is
//! `headerbar_bg_color`, the active title bar; `sidebar_bg` is
//! `sidebar_bg_color`; `surface_bg` is `card_bg_color`, `dialog_bg_color`
//! and `popover_bg_color`, the card's, the dialog's and the panels of the
//! popover, the menu, the drop-down's list and the calendar; a message's fill
//! has no slot and is then unstated; `foreground` is every `*_fg_color` of those surfaces, the
//! window text the preset letters its widgets in, and the tooltip's text with
//! `tooltip_bg` (§7: one text colour for the eight surfaces), and with it
//! every layer of the window text (`currentColor` at a part of its alpha):
//! the fills of the push button, the drop-down, the entry and the toggle
//! group's track, the hovered, pressed and checked layers of the toolbar's
//! and the flat button, a toggle, a list's row, a menu's item, a menu bar's
//! title, a card and an expander's header, the scroll bar's handle and
//! groove, the slider's and the progress bar's groove, and the dimmed texts
//! (the placeholder, a list header's label, a closed expander's arrow, an
//! inactive window's title, a disabled link, flat or toolbar button and
//! toggle), and, derived again ([`lay_text_layers_over`]), a hovered tab's
//! and side bar row's and a pressed row's fills, the unchecked box's, the
//! separator's and the splitter's line and the selected segment's text;
//! `accent` is `accent_bg_color`, the accent's fill and the tab's active
//! indicator, from which the focus ring and an open expander's arrow are
//! derived again through `adw_standalone`; `error`, `warning` and `success`
//! are `destructive_bg_color`, `warning_bg_color` and `success_bg_color`, the
//! destructive button's colour derived from the first through the same
//! kernel. A slot with no libadwaita colour of its name states its role alone
//! (§7): `foreground_muted`, `border` (the default
//! border, and so every outline drawn in it, the menu's separator and the
//! side bar's edge),
//! `divider`, `accent_fg`, `selection_bg`, `selection_fg`, `link` (from which
//! a hovered and a visited link are derived), `caret` and `info`; the
//! selection's slots stand over the accent the preset would take them from
//! (spec §6: a derivation never replaces a colour a palette states in a slot
//! of its own), and the unfocused and the text selection, which the preset
//! takes from the selection, follow them, as the disabled text follows the
//! window text. A status colour keeps the preset's text where that is
//! readable on the palette's fill, else it takes the palette's window
//! background, its foreground, white or black, the first that is
//! ([`Palette::text_on`]); a hovered or a visited link whose shade is not
//! readable is the palette's `link` ([`Palette::link_shade`]). The selected
//! toggle is `view_bg` in light and a layer of `foreground` in dark, where
//! libadwaita's is white. Every other colour keeps the preset's value: the
//! tooltip's outline, the switch's thumb and the slider's handle, the lines
//! and shadows round windows and panels. An explicit accent is libadwaita's accent as the system's accent
//! is ([`lay_accent_over`]), the later statement of layer 3: it replaces the
//! palette's `accent`, `selection_bg`, `link`, `info`, and with the accent its
//! text (`accent_fg`, `selection_fg`), which are then the preset's.
//!
//! Defined by the preset (spec §1, "Axis values without data"): the variants
//! `ButtonVariant::Primary` (0.7.2's `primary_*` fields),
//! `ButtonVariant::Destructive` (libadwaita's `.destructive-action` button)
//! and `ButtonVariant::Flat` (its `.flat` button), a list's alternate rows (`ListKind::alternate`), the two orientations of the scroll bar and
//! of the slider's groove, no control size, and the contrast levels `Normal`
//! and `High`. `High` states values of its own: the focus ring's alpha
//! 0.8 ([`FOCUS_RING_ALPHA_HIGH`]); the disabled opacity 0.4, which every
//! widget's `disabled_opacity` takes ([`DISABLED_OPACITY_HIGH`]), and the
//! disabled colours of a link and a checked toolbar button, which carry it,
//! a flat button's and a toggle's staying at 0.3
//! ([`strongly_disabled`]); the border
//! opacity 0.5 (`layout.border_opacity`, [`BORDER_OPACITY_HIGH`]); the
//! notebook's line under its tabs and a hovered tab's line at 0.5 of the
//! window text ([`TAB_LINE_ALPHA_HIGH`]); the default border colour, the
//! menu's separator, the separator's line, the unchecked box's and circle's
//! outline and the splitter's line, the window text at 0.5, translucent; a
//! line in the same inside the edge of a button, a field, a drop-down, a
//! toggle group, a groove and a filled row, and round a card and a popover;
//! stronger grooves, scroll bar handles and dimmed texts; the lines of a
//! window and a dialog, white at 0.3 inside and black at 0.8 outside
//! ([`lay_high_contrast_over`], [`ContrastValues::HIGH`]; a palette's
//! `border` slot stays its own, its other lines and fills are of its text).
//! Every other value at `High` is `Normal`'s. A query for anything else returns
//! the part's base style. A maximized or full-screen window is square, with
//! neither line nor shadow, its title bar the normal window's, and a tiled
//! one square with no shadow.
//!
//! A part's exclusive state group names only the flags that part has a rule
//! for: a state without data of its own returns what the query returns
//! without that state, so a flag the part does not style removes no other.
//! The groups: the button's body, the scroll bar's handle, the window's
//! caption button and a tab's close button `PRESSED, HOVER`; every other part
//! none.
//!
//! Where two rules can both match, the later one wins (spec §3, "State
//! combinations a source does not state"); the precedences, each with its
//! source:
//! - the button's body: the pressed fill over the hovered fill (0.7.2's
//!   pressed colours win over its hover colours), both over the checked fill
//!   alone and under the checked and hovered or pressed one's own; a
//!   variant's fills over all of these, each variant's pressed fill over its
//!   hovered one and both over its rest fill. Its label: the disabled colour
//!   over the checked one, and a variant's disabled colour over that;
//! - the check box's and the radio button's indicator: the checked fill and
//!   outline over the hovered fill, as 0.7.2's egui connector draws a checked
//!   box ("`checkbox.hover_background` is the unchecked box's hover fill, so
//!   the hovered entry holds the checked fill too":
//!   `connectors/native-theme-egui/src/style/variants.rs`);
//! - the switch's track: the hovered on track (`HOVER | CHECKED`), whose
//!   colour 0.7.2 states apart (`switch.hover_checked_background`), over the
//!   hovered and the checked track, its rule last;
//! - the list's row highlight, the sidebar's item and the segmented
//!   control's segment: the selected fill over the hovered fill (a tab has no
//!   selected fill, and a hovered selected tab takes the hover fill, as
//!   gnome-black-box.md GN-46 reads it), as 0.7.2's
//!   egui connector puts the selection's colour in the selection's fill and
//!   the hover colour in the hovered widgets' fill
//!   (`connectors/native-theme-egui/src/mapping.md`) and egui fills a
//!   selected item with the selection's fill over its hovered look (egui
//!   0.37.0 `src/style.rs`, `Style::interact_selectable`). The list row's
//!   label: the disabled colour over the selection's;
//! - the toolbar's button: the pressed fill over the hovered one, the checked
//!   and hovered or pressed fills over the checked one (gnome.md 1.36).
//!
//! An inactive window (`ThemeContext::window_active` false) has the inactive
//! title bar (`window.inactive_title_bar_background`, the active one's fill
//! but under a palette), its title and its caption buttons at half opacity
//! (gnome.md 3.14, E15; measured/gnome.md R13), and shadows of its own; its
//! content is an active window's.
//!
//! Of the context it acts on the scheme, on the contrast (`High`, above) and
//! on the direction: the side bar's line lies on its edge to the content, the
//! right one from left to right and the left one from right to left; every
//! other per-side value has equal left and right sides, placed by the shared
//! helper ([`physical_edges`]), or is mirrored by who draws it (the line of a
//! number field's step button); it states no per-corner radius. The text scale is linear (spec §6,
//! resolution step 2): every font size, converted at the font DPI, times the
//! text scale, not rounded (0.7.2 rounds a size only where the preset states
//! `font_whole_pixels`, which `adwaita.toml` does not), and every line height
//! times it too; each `defined_size` stays the unscaled size. The motion
//! preference: `MotionPreference::None` sets the dialog's entrance to
//! `DialogEntranceStyle::None` and takes every transition to 0 ms (the
//! spinner and a busy progress bar go on); no source the builder reads states a policy of GNOME's for `MotionPreference::Reduced`, which
//! therefore changes nothing. The accessibility flags change nothing here.
//!
//! Sources: each constant's citation names its own, a row of the fact files
//! (`gnome.md`, `gnome-rows.md`), `docs/platform-facts.md` by section or the
//! upstream file at its pinned version; a value the 0.7.2 TOML
//! (`src/presets/adwaita.toml`) marks ❓ has no source. An upstream file a
//! citation names without a version (`_buttons.scss:28-33`) is that of the
//! versions the TOML's header names: libadwaita 1.10.0 (c9ab1186, GNOME 51),
//! GTK 4.24.1 and gsettings-desktop-schemas 51.0. 0.7.2's inheritance rules
//! (`src/resolve/inheritance.rs`, `src/resolve/validate.rs`,
//! `src/resolve/validate_helpers.rs`; `docs/inheritance-rules.toml`) where
//! 0.7.2 fills a value the TOML does not state; 0.7.2's GNOME reader
//! (`src/gnome/accent.rs`, `focus_ring`) for the focus ring's alpha under high
//! contrast.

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
    TabIndicatorSide, TitleAlign,
};
use crate::marks::{MarkShape, Marks};
use crate::motion::{
    CaretShape, CaretSpec, DialogEntranceStyle, DragRule, MotionTokens, ThemeChangePolicy, Timing,
    TooltipReshowFrom, Transition, UiTimings,
};
use crate::paint::Paint;
use crate::palette::Palette;
use crate::platform::adw_standalone::adw_standalone;
use crate::preset::{Preset, ResolveInputs};
use crate::presets::helpers::{
    Motion, bottom_line, dialog_entrance, from_the_edge, from_the_ends, linear_font_px, motion,
    motion_tokens, physical_edges, rest_color_rules, transition,
};
use crate::query::{
    ButtonShape, ButtonVariant, CalendarDay, Contrast, Direction, InputVariant, ListVariant,
    Orientation, Scheme, ThemeContext, WidgetState,
};
use crate::reader::{OsFont, SystemOverrides};
use crate::required::{RequiredValue, Unstated};
use crate::roles::{
    AccentColors, ColorRoles, RoleOrigin, SelectionColors, StatusColors, SurfaceColors,
};
use crate::rules::{
    ButtonMatcher, IconProp, ListMatcher, PartProp, Patched, RuleBuilder, RuleSelector, RuleSet,
    TextProp,
};
use crate::style::{
    DecorationKind, FocusIndicator, FocusKind, FocusTravel, FocusTrigger, FontSize, FontStyle,
    IconStyle, PartStyle, TextDecoration, TextStated, TextStyle,
};
use crate::typography::{
    Antialiasing, FontHinting, MnemonicUnderline, TextCoverage, TextRendering, Typography,
};
use crate::widgets::{
    ArcMotion, ArcTurns, ButtonInteraction, CaretTyping, ComboBoxInteraction, IndeterminateMotion,
    InputInteraction, ListInteraction, MenuInteraction, ProgressLabelLayout, RowCheckPlacement,
    ScrollbarReveal, SidebarInteraction, SidebarWidth, SpinnerKind, StepButtons,
    ToolbarButtonFocus, TooltipDismissal,
};
use crate::widgets::{
    BadgeWidget, BreadcrumbWidget, CalendarWidget, GroupBoxWidget, MessageWidget, RichTextWidget,
    TagWidget,
};
use crate::widgets::{
    ButtonWidget, CardWidget, CheckboxWidget, ComboBoxWidget, DialogWidget, ExpanderWidget,
    InputWidget, LinkWidget, ListWidget, MenuBarWidget, MenuWidget, PopoverWidget,
    ProgressBarWidget, RadioWidget, ResolvedTheme, ScrollbarWidget, SegmentedControlWidget,
    SeparatorWidget, SidebarWidget, SliderInteraction, SliderWidget, SpinnerWidget, SplitterWidget,
    StatusBarWidget, SwitchWidget, TabInteraction, TabLayout, TabWidget, ToolbarWidget,
    TooltipWidget, TreeWidget, WidgetOrigin,
};
use crate::window::{CaptionButtonKind, CaptionLayout, TiledFrame, WindowChrome};

mod contrast;

use contrast::{CONTROL_LINE_WIDTH, ContrastValues, lay_high_contrast_over, outlined};

// ---------------------------------------------------------------------------
// The constants
// ---------------------------------------------------------------------------

/// The colours of one scheme the builder works from: the constants
/// `adwaita.toml` states, each colour from its 8-bit sRGB channels
/// ([`srgb8`]). A key 0.7.2 states with the same colour in both schemes as
/// another key's, for the same libadwaita colour, shares that key's field;
/// each key's citation stands at the field.
#[derive(Clone, Copy)]
struct SchemeColors {
    window_background: Color,
    /// libadwaita's `window_fg_color`, which the view's, the header bar's,
    /// the sidebar's, the card's and the popover's text colours equal.
    window_foreground: Color,
    window_foreground_muted: Color,
    window_border: Color,
    view_background: Color,
    dialog_background: Color,
    accent: Color,
    /// libadwaita's standalone colour of the accent, `--accent-color`: the
    /// focus ring's, and an expanded row's arrow's.
    accent_standalone: Color,
    accent_foreground: Color,
    /// A message's fill; `None` under a palette, which has no slot for it.
    banner_background: Option<Color>,
    /// A link's text, hovered and visited: [`lay_link_over`].
    link: Color,
    link_hover: Color,
    link_visited: Color,
    error: Color,
    /// libadwaita's standalone colour of the error ([`standalone`]): the
    /// destructive button's.
    error_standalone: Color,
    error_foreground: Color,
    warning: Color,
    warning_foreground: Color,
    success: Color,
    success_foreground: Color,
    view_active: Color,
    active_layer: Color,
    hover_layer: Color,
    frame: Color,
    menu_separator: Color,
    popover_background: Color,
    /// The line round an overlay scroll bar's handle.
    scrollbar_thumb_edge: Color,
    segment_selected: Color,
    segment_selected_foreground: Color,
    sidebar_background: Color,
    /// The line at the side bar's edge to the content.
    sidebar_border: Color,
    /// The line above a dialog's buttons while more of its text lies below.
    dialog_area_line: Color,
    slider_thumb: Color,
    slider_thumb_hover: Color,
    /// The paned separator's line, in every state.
    splitter_line: Color,
    switch_thumb: Color,
    /// The switch's thumb when off, where stated; unstated, 0.7.2's
    /// `switch.unchecked_thumb_background` is `thumb_background`.
    switch_thumb_off: Option<Color>,
    tooltip_background: Color,
    tooltip_foreground: Color,
    tooltip_border: Color,
    /// The active window's title bar, where a palette states it; else the
    /// window's background shows through it.
    title_bar_background: Option<Color>,
    /// The line inside a window's and a dialog's edge, as wide as the
    /// default border.
    window_inner_line: Color,
    /// The layer over what lies behind a dialog.
    scrim: Color,
    /// The card's fill, where stated; unstated, 0.7.2's
    /// `card.background_color` is `defaults.surface_color`.
    card_background: Option<Color>,
    /// The alphas and lines that change with the contrast.
    contrast: ContrastValues,
}

/// The light scheme's constants.
const LIGHT: SchemeColors = SchemeColors {
    // `defaults.background_color`: platform-facts.md (§2.1.3): window_bg_color #fafafb (libadwaita
    // 1.10.0 _colors.scss:32)
    // `window.title_bar(…).fill`: gnome.md E9 and the 0.8.4 specification §3 (gnome-rows.md
    // GN-20): a header bar in an AdwToolbarView has no fill of its own, the window's #fafafb shows
    // `window.inactive_title_bar_background`: platform-facts.md (§2.2): headerbar:backdrop fills
    // --headerbar-backdrop-color = @window_bg_color #fafafb (libadwaita 1.10.0
    // _header-bar.scss:41-42, _colors.scss:43, :32)
    window_background: srgb8(0xfafa_fbff),
    // `colors.scrim`: gnome.md E12; gnome-rows.md GN-14 (measured)
    scrim: srgb8(0x0000_0624),
    // `defaults.text_color`, `button.font.color`, `input.font.color`, `popover.font.color`,
    // `sidebar.font.color`, `window.title_bar_font.color`, `switch.label`: gnome.md 1.1:
    // window_fg_color, view_fg_color, headerbar_fg_color, sidebar_fg_color, card_fg_color and
    // popover_fg_color RGB(0 0 6 / 80%) (_colors.scss:33, :37, :41, :49, :62, :71 at libadwaita
    // 1.10.0), the alpha kept; 0.8 × 255 = 204 = 0xcc
    // `button.hover_text_color`, `button.active_text_color`, `button.checked_text_color`,
    // `list.hover_text_color`, `menu.hover_text_color`, `tab.active_text_color`,
    // `tab.hover_text_color`: gnome.md 1.1: no hover, pressed or checked rule sets a text colour
    // (_buttons.scss:35-55, _lists.scss:75-78, _menus.scss:141-148, _notebook.scss:127-129)
    // `defaults.disabled_text_color`: platform-facts.md (§2.1.3): the normal text colour;
    // libadwaita dims a disabled widget by opacity alone
    // `input.caret_color`: platform-facts.md (§2.4): caret-color currentColor, the entry's text
    // colour, input.font.color (libadwaita 1.10.0 _entries.scss:11), #000006cc (gnome.md 1.1)
    window_foreground: srgb8(0x0000_06cc),
    // `defaults.muted_color`: gnome.md 1.2: .dimmed { opacity: var(--dim-opacity) }, 55 %
    // (_labels.scss:13-15, _colors.scss:319 at libadwaita 1.10.0), of the text: 0.8 × 0.55 = 0.44
    window_foreground_muted: srgb8(0x0000_0670),
    // `defaults.border.color`: platform-facts.md (§2.1.3): $border_color, window fg RGB(0 0 6 /
    // 80%) at --border-opacity 15% over #fafafb (libadwaita 1.10.0 _colors.scss:32-33, :257,
    // :263, :318); gnome-black-box.md GN-46 (measured: `frame__rest`'s PNG draws the line #dcdcdd
    // over #fafafb, both runs, where §2.1.3's computed #dcdcde rounds the blue channel up)
    window_border: srgb8(0xdcdc_ddff),
    // `defaults.surface_color`: platform-facts.md (§2.1.3): view_bg_color #ffffff (libadwaita
    // 1.10.0 _colors.scss:36)
    // `list.header_background`: platform-facts.md (§2.15): the header's buttons are transparent at
    // rest (_column-view.scss:12-13) over the column view's .view fill, --view-bg-color #ffffff
    // (_column-view.scss:72-76, _views.scss:1-4, _colors.scss:36, libadwaita 1.10.0)
    // `list.container`, `text_area.field` fill: gnome.md 3.5, 3.17: var(--view-bg-color)
    // (_lists.scss:5-8, _views.scss:1-4 at libadwaita 1.10.0)
    view_background: srgb8(0xffff_ffff),
    // `dialog.panel` fill: gnome.md 3.2: var(--dialog-bg-color) (_message-dialog.scss:53-58 at
    // libadwaita 1.10.0); gnome-rows.md GN-56 (measured): #fafafb
    dialog_background: srgb8(0xfafa_fbff),
    // `defaults.accent_color`: platform-facts.md (§2.1.3): the portal accent; libadwaita's
    // default, blue #3584e4 (libadwaita 1.10.0 adw-accent-color.c:16, :53-54)
    // `defaults.info_color`: platform-facts.md (§2.1.4): libadwaita 1.10.0 names no info colour;
    // the deprecated GtkInfoBar draws its info type from --accent-bg-color
    // (_deprecated.scss:174), the default accent #3584e4 (adw-accent-color.c:53-54)
    // `tab.active_indicator_color`: platform-facts.md (§2.11): a checked notebook tab is inset 0
    // -4px var(--accent-bg-color) (_notebook.scss:19), the default accent #3584e4
    accent: srgb8(0x3584_e4ff),
    // `defaults.accent_text_color`: platform-facts.md (§2.1.3): accent_fg_color white (libadwaita
    // 1.10.0 adw-style-manager.c:161)
    // `defaults.info_text_color`: platform-facts.md (§2.1.4): accent_fg_color white, the text on
    // the accent (libadwaita 1.10.0 adw-style-manager.c:161)
    accent_foreground: srgb8(0xffff_ffff),
    // `message.container` fill: gnome.md E67; gnome-rows.md GN-60 (measured): AdwBanner #d4d4d7
    banner_background: Some(srgb8(0xd4d4_d7ff)),
    // `defaults.focus_ring_color`: platform-facts.md §2.1.5 focus_ring_color: $focus_border_color,
    // the standalone accent, gnome.md 1.3, #0461be, which FOCUS_RING_ALPHA makes translucent
    // (libadwaita 1.10.0 _drawing.scss:20, _colors.scss:260, :307, :146;
    // adw-accent-color.c:130-157)
    // `input.focus_border_color`: platform-facts.md §2.4 focus_border_color: $focus_border_color,
    // the focus ring's colour (_entries.scss:17, _colors.scss:307)
    // `expander.arrow` OPEN: gnome.md 1.22: color var(--accent-color) (_lists.scss:408-415)
    accent_standalone: srgb8(0x0461_beff),
    // `defaults.link_color`: gnome.md 1.3: $link_color is var(--accent-color), the standalone
    // accent (_colors.scss:265 at libadwaita 1.10.0); gnome-rows.md GN-59 (measured): #0461be
    link: srgb8(0x0461_beff),
    // `link.hover_text_color`: gnome.md 1.4: HSL(from $link_color h calc(s * 1.1) calc(l * 1.1))
    // (_links.scss:11-13 at libadwaita 1.10.0); gnome-rows.md GN-59 (measured): #006adb
    link_hover: srgb8(0x006a_dbff),
    // `link.visited_text_color`: gnome.md 3.18: color-mix(in srgb, var(--accent-color) 80%,
    // var(--view-fg-color)) (_colors.scss:266 at libadwaita 1.10.0); gnome-rows.md GN-59
    // (measured): #03519ff5
    link_visited: srgb8(0x0351_9ff5),
    // `defaults.danger_color`: platform-facts.md (§2.1.4): destructive_bg_color @red_3 #e01b24
    // (libadwaita 1.10.0 _colors.scss:12, _palette.scss:23)
    error: srgb8(0xe01b_24ff),
    // `button.label` `variant=Destructive`: gnome.md E11; gnome-rows.md GN-38 (measured): #c30000
    error_standalone: srgb8(0xc300_00ff),
    // `defaults.danger_text_color`: platform-facts.md (§2.1.4): destructive_fg_color white
    // (libadwaita 1.10.0 _colors.scss:13)
    error_foreground: srgb8(0xffff_ffff),
    // `defaults.warning_color`: platform-facts.md (§2.1.4): warning_bg_color @yellow_5 #e5a50a
    // (libadwaita 1.10.0 _colors.scss:19, _palette.scss:15)
    warning: srgb8(0xe5a5_0aff),
    // `defaults.warning_text_color`: gnome.md 1.10: warning_fg_color RGB(0 0 0 / 80%)
    // (_colors.scss:20 at libadwaita 1.10.0)
    warning_foreground: srgb8(0x0000_00cc),
    // `defaults.success_color`: platform-facts.md (§2.1.4): success_bg_color @green_4 #2ec27e
    // (libadwaita 1.10.0 _colors.scss:16, _palette.scss:9)
    success: srgb8(0x2ec2_7eff),
    // `defaults.success_text_color`: platform-facts.md (§2.1.4): success_fg_color white
    // (libadwaita 1.10.0 _colors.scss:17)
    success_foreground: srgb8(0xffff_ffff),
    // `list.highlight` PRESSED, `expander.header` PRESSED: gnome-rows.md GN-49 (measured): a
    // pressed row #00000610; $view_active_color and %boxed_list_row's :active, the text at 8 %
    // (_lists.scss:75-78, :352-360, :524-526, _colors.scss:275)
    view_active: srgb8(0x0000_0610),
    // `tab.close_button` PRESSED, `tab.scroll_button` PRESSED: gnome.md E19; gnome-rows.md GN-77
    // (measured): #00000621
    // `sidebar.item` PRESSED: $active_color, the text at 16 % (_sidebars.scss:126-129,
    // _colors.scss:269, :49), the same #00000621
    active_layer: srgb8(0x0000_0621),
    // `tab.hover_background`: a notebook tab hovered or pressed, `&:hover, &:active {
    // background-color: $hover_color }`, the text at 7 % (_notebook.scss:127-129,
    // _colors.scss:268), #0000060e as in gnome.md 2.7
    // `sidebar.hover_background`: gnome.md 2.7: $hover_color (_sidebars.scss:126-127);
    // gnome-rows.md GN-50 (measured): fg 7 %
    hover_layer: srgb8(0x0000_060e),
    // `checkbox.unchecked_border_color`, `separator.line_color`: gnome-black-box.md GN-46's dumps
    // (`out/sheet/run{1,2}/light_normal_t1/`, both runs alike): `separator__rest`'s line and the
    // unchecked `check_off__rest` and `radio_off__rest` outlines rgba(0,0,6,0.12), libadwaita's
    // $border_color, the window text at 15 %, translucent (0.12 × 255 = 30.6, 0x1f), where 0.7.2
    // adwaita.toml stated #d5d5d5 without a source
    frame: srgb8(0x0000_061f),
    // `menu.separator_color`: gnome.md 3.4: $border_color, the text at 15 % (_menus.scss:68-70 at
    // libadwaita 1.10.0); gnome-rows.md GN-47 (measured): 1 px fg 15 %
    menu_separator: srgb8(0x0000_061f),
    // `popover.background_color`: popover_bg_color #ffffff (libadwaita 1.10.0 _colors.scss:70)
    // `menu.panel` fill: gnome.md 3.3: a menu is a popover (_popovers.scss:16)
    popover_background: srgb8(0xffff_ffff),
    // `scrollbar.thumb` shadows, the overlay handle's edge: gnome.md 3.11: 1 px of white at 60 %
    // (_scrolling.scss:76-77, _colors.scss:80 at libadwaita 1.10.0)
    scrollbar_thumb_edge: srgb8(0xffff_ff99),
    // `segmented_control.active_background`: platform-facts.md (§2.25): AdwToggleGroup's checked
    // toggle is `--active-toggle-bg-color`, "`#ffffff` in light", and --active-toggle-fg-color
    // RGB(0 0 6 / 80%) over it (libadwaita 1.10.0 _toggle-group.scss:79-81, _colors.scss:238-239)
    segment_selected: srgb8(0xffff_ffff),
    // `segmented_control.active_text_color`: gnome.md 2.6: RGB(0 0 6 / 80%) (_toggle-group.scss:81,
    // _colors.scss:239 at libadwaita 1.10.0), its alpha kept as the other texts'
    segment_selected_foreground: srgb8(0x0000_06cc),
    // `sidebar.background_color`: sidebar_bg_color #ebebed (libadwaita 1.10.0 _colors.scss:48)
    sidebar_background: srgb8(0xebeb_edff),
    // `sidebar.border`: gnome.md 3.22: #00000612 (_sidebars.scss:21-39, _colors.scss:52 at
    // libadwaita 1.10.0)
    sidebar_border: srgb8(0x0000_0612),
    // `dialog.area_line`: gnome-rows.md GN-92.11 (measured)
    dialog_area_line: srgb8(0x0000_060d),
    // `slider.thumb_color`: platform-facts.md §2.9 thumb_color: $slider_color, white 80 % over the
    // view's #ffffff (libadwaita 1.10.0 _scale.scss:50, _colors.scss:288, :36)
    slider_thumb: srgb8(0xffff_ffff),
    // `slider.thumb_hover_color`, `slider.thumb(PRESSED).fill`: $slider_hover_color, white, under
    // `&:hover, &:active` (libadwaita 1.10.0 _scale.scss:62-76, _colors.scss:289), where 0.7.2
    // adwaita.toml states #ebebeb without a source
    slider_thumb_hover: srgb8(0xffff_ffff),
    // `splitter.handle` in every state: the separator's `box-shadow: inset 1px 0 $border_color`
    // with no :hover or :active rule (libadwaita 1.10.0 _paned.scss:1-36); $border_color is
    // currentColor at --border-opacity 15 % (_colors.scss:263, :257), currentColor rgb(0 0 6 / 80
    // %) (_colors.scss:33), so rgb(0 0 6 / 12 %), 8-bit rounded; platform-facts.md (§2.17)
    // `hover_color`
    splitter_line: srgb8(0x0000_061f),
    // `switch.thumb_background`: gnome.md 2.8
    switch_thumb: srgb8(0xffff_ffff),
    switch_thumb_off: None,
    // `tooltip.background_color`: gnome.md 2.9: RGB(0 0 6 / 80%) (_tooltip.scss:5 at libadwaita
    // 1.10.0); gnome-rows.md GN-69 (measured): rgba(0,0,6,0.8), light and dark alike
    tooltip_background: srgb8(0x0000_06cc),
    // `tooltip.font.color`: gnome-rows.md GN-22 (measured): white, light and dark alike
    tooltip_foreground: srgb8(0xffff_ffff),
    // `tooltip.border.color`: gnome.md 3.12: RGB(255 255 255 / 10%) (_tooltip.scss:7,
    // _colors.scss:299 at libadwaita 1.10.0); gnome-rows.md GN-69 (measured): the same, under high
    // contrast too
    tooltip_border: srgb8(0xffff_ff1a),
    title_bar_background: None,
    // `window.frame`, `dialog.panel` stroke: gnome.md 3.13: 1 px RGB(255 255 255 / 7%) inside
    // (_window.scss:3-10, _colors.scss:303 at libadwaita 1.10.0); measured/gnome.md GN-64
    window_inner_line: srgb8(0xffff_ff12),
    card_background: None,
    contrast: ContrastValues::NORMAL,
};

/// The dark scheme's constants.
const DARK: SchemeColors = SchemeColors {
    // `defaults.background_color`: window_bg_color #222226 (libadwaita 1.10.0 _colors.scss:95)
    // `window.title_bar(…).fill`: gnome.md E9 and the 0.8.4 specification §3 (gnome-rows.md
    // GN-20): a header bar in an AdwToolbarView has no fill of its own, the window's #222226 shows
    // `window.inactive_title_bar_background`: platform-facts.md (§2.2): headerbar:backdrop fills
    // --headerbar-backdrop-color = @window_bg_color #222226 (libadwaita 1.10.0
    // _header-bar.scss:41-42, _colors.scss:43, :95)
    window_background: srgb8(0x2222_26ff),
    // `colors.scrim`: gnome.md E12; gnome-rows.md GN-14 (measured)
    scrim: srgb8(0x0000_0680),
    // `defaults.text_color`: window_fg_color white (libadwaita 1.10.0 _colors.scss:96)
    // `defaults.disabled_text_color`: platform-facts.md (§2.1.3): the normal text colour;
    // libadwaita dims a disabled widget by opacity alone
    // `input.caret_color`: platform-facts.md (§2.4): caret-color currentColor, the entry's text
    // colour, input.font.color (libadwaita 1.10.0 _entries.scss:11), #ffffff (gnome.md 2.1)
    // `button.font.color`, `button.hover_text_color`, `button.active_text_color`,
    // `button.checked_text_color`: the plain button sets no colour (libadwaita 1.10.0
    // _buttons.scss:19-27), so its label takes the inherited `color` (GTK 4.24.1
    // gtk/gtkcssstylepropertyimpl.c:874-879), on the window window_fg_color white (libadwaita
    // 1.10.0 _colors.scss:96)
    // `popover.font.color`: popover_fg_color white (libadwaita 1.10.0 _colors.scss:133)
    // `sidebar.font.color`: sidebar_fg_color white (libadwaita 1.10.0 _colors.scss:111)
    // `window.title_bar_font.color`: headerbar_fg_color white (libadwaita 1.10.0
    // _colors.scss:104)
    // `input.font.color`, `switch.label`: view_fg_color and card_fg_color white (_colors.scss:100,
    // :124 at libadwaita 1.10.0)
    // `list.hover_text_color`, `menu.hover_text_color`, `tab.active_text_color`,
    // `tab.hover_text_color`: gnome.md 1.1: no hover, pressed or checked rule sets a text colour
    // (_lists.scss:75-78, _menus.scss:141-148, _notebook.scss:127-129)
    window_foreground: srgb8(0xffff_ffff),
    // `defaults.muted_color`: gnome.md 1.2: .dimmed { opacity: var(--dim-opacity) }, 55 %
    // (_labels.scss:13-15, _colors.scss:319 at libadwaita 1.10.0), of the text
    window_foreground_muted: srgb8(0xffff_ff8c),
    // `defaults.border.color`: platform-facts.md (§2.1.3): $border_color, white at
    // --border-opacity 15% over #222226 (libadwaita 1.10.0 _colors.scss:95-96, :257, :263, :318);
    // gnome-black-box.md GN-46 (measured: `frame__rest`'s PNG draws the line #434346 over
    // #222226, both runs, where §2.1.3's computed #434347 rounds the blue channel up)
    window_border: srgb8(0x4343_46ff),
    // `defaults.surface_color`: platform-facts.md (§2.1.3): view_bg_color #1d1d20 (libadwaita
    // 1.10.0 _colors.scss:99)
    // `list.header_background`: platform-facts.md (§2.15): the header's buttons are transparent at
    // rest (_column-view.scss:12-13) over the column view's .view fill, --view-bg-color #1d1d20
    // (_column-view.scss:72-76, _views.scss:1-4, _colors.scss:99, libadwaita 1.10.0)
    // `list.container`, `text_area.field` fill: gnome.md 3.5, 3.17: var(--view-bg-color)
    // (_lists.scss:5-8, _views.scss:1-4 at libadwaita 1.10.0)
    view_background: srgb8(0x1d1d_20ff),
    // `dialog.panel` fill: gnome.md 3.2: var(--dialog-bg-color) #36363a
    // (_message-dialog.scss:53-58, _colors.scss:128 at libadwaita 1.10.0)
    dialog_background: srgb8(0x3636_3aff),
    // `defaults.accent_color`: accent-color's default 'blue' (gsettings-desktop-schemas 51.0
    // org.gnome.desktop.interface.gschema.xml.in:314-315), #3584e4 (libadwaita 1.10.0
    // adw-accent-color.c:53-54)
    // `defaults.info_color`: gnome.md 1.8: the deprecated GtkInfoBar's info type is
    // --accent-bg-color, with no dark variant (_deprecated.scss:174 at libadwaita 1.10.0)
    // `tab.active_indicator_color`: platform-facts.md (§2.11): a checked notebook tab is inset 0
    // -4px var(--accent-bg-color) (_notebook.scss:19), the default accent #3584e4
    accent: srgb8(0x3584_e4ff),
    // `defaults.accent_text_color`: accent_fg_color white (libadwaita 1.10.0
    // adw-style-manager.c:161)
    // `defaults.info_text_color`: gnome.md 1.8: accent_fg_color white, the text on the accent
    // (libadwaita 1.10.0 adw-style-manager.c:161)
    accent_foreground: srgb8(0xffff_ffff),
    // `message.container` fill: gnome.md E67; gnome-rows.md GN-60 (measured): AdwBanner #3d3d42
    banner_background: Some(srgb8(0x3d3d_42ff)),
    // `defaults.focus_ring_color`: platform-facts.md §2.1.5 focus_ring_color: $focus_border_color,
    // the standalone accent, gnome.md 1.3, #81d0ff, which FOCUS_RING_ALPHA makes translucent
    // (libadwaita 1.10.0 _drawing.scss:20, _colors.scss:260, :307, :151;
    // adw-accent-color.c:130-157)
    // `input.focus_border_color`: platform-facts.md §2.4 focus_border_color: $focus_border_color,
    // the focus ring's colour (_entries.scss:17, _colors.scss:307)
    // `expander.arrow` OPEN: gnome.md 1.22: color var(--accent-color) (_lists.scss:408-415)
    accent_standalone: srgb8(0x81d0_ffff),
    // `defaults.link_color`: gnome.md 1.3: $link_color is var(--accent-color), the standalone
    // accent (_colors.scss:265 at libadwaita 1.10.0); gnome-rows.md GN-59 (measured): #81d0ff
    link: srgb8(0x81d0_ffff),
    // `link.hover_text_color`: gnome.md 1.4: HSL(from $link_color h calc(s * 1.1) calc(l * 1.1))
    // (_links.scss:11-13 at libadwaita 1.10.0); gnome-rows.md GN-59 (measured): #ccedff
    link_hover: srgb8(0xcced_ffff),
    // `link.visited_text_color`: gnome.md 3.18: color-mix(in srgb, var(--accent-color) 80%,
    // var(--view-fg-color)) (_colors.scss:266 at libadwaita 1.10.0); gnome-rows.md GN-59
    // (measured): #9adaff
    link_visited: srgb8(0x9ada_ffff),
    // `defaults.danger_color`: destructive_bg_color @red_4 #c01c28 (libadwaita 1.10.0
    // _colors.scss:83, _palette.scss:24)
    error: srgb8(0xc01c_28ff),
    // `button.label` `variant=Destructive`: gnome.md E11; gnome-rows.md GN-38 (measured): #ff938c
    error_standalone: srgb8(0xff93_8cff),
    // `defaults.danger_text_color`: destructive_fg_color white (libadwaita 1.10.0 _colors.scss:13)
    error_foreground: srgb8(0xffff_ffff),
    // `defaults.warning_color`: warning_bg_color #cd9309 (libadwaita 1.10.0 _colors.scss:85)
    warning: srgb8(0xcd93_09ff),
    // `defaults.warning_text_color`: gnome.md 1.10: warning_fg_color RGB(0 0 0 / 80%), which the
    // dark block, :82-143, does not redefine (_colors.scss:20 at libadwaita 1.10.0)
    warning_foreground: srgb8(0x0000_00cc),
    // `defaults.success_color`: success_bg_color @green_5 #26a269 (libadwaita 1.10.0
    // _colors.scss:84, _palette.scss:10)
    success: srgb8(0x26a2_69ff),
    // `defaults.success_text_color`: success_fg_color white (libadwaita 1.10.0 _colors.scss:17)
    success_foreground: srgb8(0xffff_ffff),
    // `list.highlight` PRESSED, `expander.header` PRESSED: gnome-rows.md GN-49 (measured): a
    // pressed row at 8 % of the text, here #ffffff14 (0.08 × 255 = 20.4, 0x14); $view_active_color
    // and %boxed_list_row's :active (_lists.scss:75-78, :352-360, :524-526, _colors.scss:275)
    view_active: srgb8(0xffff_ff14),
    // `tab.close_button` PRESSED, `tab.scroll_button` PRESSED: gnome.md E19; gnome-rows.md GN-77
    // (measured): #ffffff29
    // `sidebar.item` PRESSED: $active_color, the text at 16 % (_sidebars.scss:126-129,
    // _colors.scss:269, :111), the same #ffffff29
    active_layer: srgb8(0xffff_ff29),
    // `tab.hover_background`: a notebook tab hovered or pressed, `&:hover, &:active {
    // background-color: $hover_color }`, the text at 7 % (_notebook.scss:127-129,
    // _colors.scss:268), #ffffff12 as in gnome.md 2.7
    // `sidebar.hover_background`: gnome.md 2.7: $hover_color (_sidebars.scss:126-127);
    // gnome-rows.md GN-50 (measured): fg 7 %
    hover_layer: srgb8(0xffff_ff12),
    // `checkbox.unchecked_border_color`, `separator.line_color`: gnome-black-box.md GN-46's dumps
    // (`out/sheet/run{1,2}/dark_normal_t1/`, both runs alike): `separator__rest`'s line and the
    // unchecked `check_off__rest` and `radio_off__rest` outlines rgba(255,255,255,0.15), the
    // window text at 15 %, translucent (0.15 × 255 = 38.25, 0x26), where 0.7.2 adwaita.toml stated
    // #4a4a4e without a source
    frame: srgb8(0xffff_ff26),
    // `menu.separator_color`: gnome.md 3.4: $border_color, the text at 15 % (_menus.scss:68-70 at
    // libadwaita 1.10.0); gnome-rows.md GN-47 (measured): 1 px fg 15 %
    menu_separator: srgb8(0xffff_ff26),
    // `popover.background_color`: popover_bg_color #36363a (libadwaita 1.10.0 _colors.scss:132)
    // `menu.panel` fill: gnome.md 3.3: a menu is a popover (_popovers.scss:16)
    popover_background: srgb8(0x3636_3aff),
    // `scrollbar.thumb` shadows, the overlay handle's edge: gnome.md 3.11: 1 px of RGB(0 0 12 /
    // 95%) at 60 % (_scrolling.scss:76-77, _colors.scss:142 at libadwaita 1.10.0); 0.57 × 255 =
    // 145 = 0x91
    scrollbar_thumb_edge: srgb8(0x0000_0c91),
    // `segmented_control.active_background`: platform-facts.md (§2.25): AdwToggleGroup's checked
    // toggle is `--active-toggle-bg-color`, "`rgb(255 255 255 / 20%)` in dark", a layer over the
    // group's own fill (the track), and --active-toggle-fg-color #ffffff over it (libadwaita
    // 1.10.0 _toggle-group.scss:79-81, _colors.scss:245-248), where 0.7.2 stated it laid over the
    // window, opaque
    segment_selected: Color::new(1.0, 1.0, 1.0, 0.2),
    // `segmented_control.active_text_color`: gnome.md 2.6
    segment_selected_foreground: srgb8(0xffff_ffff),
    // `sidebar.background_color`: sidebar_bg_color #2e2e32 (libadwaita 1.10.0 _colors.scss:110)
    sidebar_background: srgb8(0x2e2e_32ff),
    // `sidebar.border`: gnome.md 3.22: #0000065c (_sidebars.scss:21-39, _colors.scss:114 at
    // libadwaita 1.10.0)
    sidebar_border: srgb8(0x0000_065c),
    // `dialog.area_line`: gnome-rows.md GN-92.11 (measured)
    dialog_area_line: srgb8(0x0000_0630),
    // `slider.thumb_color`: platform-facts.md §2.9 thumb_color: $slider_color, white 80 % over the
    // view's #1d1d20 (libadwaita 1.10.0 _scale.scss:50, _colors.scss:288, :99)
    slider_thumb: srgb8(0xd2d2_d2ff),
    // `slider.thumb_hover_color`, `slider.thumb(PRESSED).fill`: $slider_hover_color, white, under
    // `&:hover, &:active` (libadwaita 1.10.0 _scale.scss:62-76, _colors.scss:289), where 0.7.2
    // adwaita.toml states #3a3a3e without a source
    slider_thumb_hover: srgb8(0xffff_ffff),
    // `splitter.handle` in every state: the separator's $border_color line, as the light scheme's
    // (libadwaita 1.10.0 _paned.scss:1-36), currentColor #ffffff (_colors.scss:96) at 15 %
    // (:263, :318); platform-facts.md (§2.17) `hover_color`
    splitter_line: srgb8(0xffff_ff26),
    // `switch.thumb_background`: gnome.md 2.8
    switch_thumb: srgb8(0xffff_ffff),
    // `switch.unchecked_thumb_background`: platform-facts.md (§2.21): $slider_color, white 80% over
    // view_bg_color #1d1d20; checked is white
    switch_thumb_off: Some(srgb8(0xd2d2_d2ff)),
    // `tooltip.background_color`: gnome.md 2.9: RGB(0 0 6 / 80%) (_tooltip.scss:5 at libadwaita
    // 1.10.0); gnome-rows.md GN-69 (measured): rgba(0,0,6,0.8), light and dark alike
    tooltip_background: srgb8(0x0000_06cc),
    // `tooltip.font.color`: gnome-rows.md GN-22 (measured): white, light and dark alike
    tooltip_foreground: srgb8(0xffff_ffff),
    // `tooltip.border.color`: gnome.md 3.12: RGB(255 255 255 / 10%) (_tooltip.scss:7,
    // _colors.scss:299 at libadwaita 1.10.0); gnome-rows.md GN-69 (measured): the same, under high
    // contrast too
    tooltip_border: srgb8(0xffff_ff1a),
    title_bar_background: None,
    // `window.frame`, `dialog.panel` stroke: gnome.md 3.13: 1 px RGB(255 255 255 / 7%) inside
    // (_window.scss:3-10, _colors.scss:303 at libadwaita 1.10.0); measured/gnome.md GN-64
    window_inner_line: srgb8(0xffff_ff12),
    // `card.background_color`: platform-facts.md (§2.26): .card fills var(--card-bg-color) =
    // card_bg_color RGB(255 255 255 / 8%), alpha 0x14 (libadwaita 1.10.0 _misc.scss:203,
    // _colors.scss:123)
    card_background: Some(srgb8(0xffff_ff14)),
    contrast: ContrastValues::NORMAL,
};

/// The line under a misspelt word, in both schemes.
// `colors.spelling_error`: gnome.md E64; gnome-rows.md GN-83.25 (measured): libspelling's
// #e01b24, light and dark
const SPELLING_ERROR: Color = srgb8(0xe01b_24ff);

/// What a hovered link's HSL saturation and lightness are multiplied by
/// ([`link_hovered`]).
// gnome.md 1.4: HSL(from $link_color h calc(s * 1.1) calc(l * 1.1))
const LINK_HOVER_FACTOR: f32 = 1.1;

/// The view text's share in a visited link's colour.
// gnome.md 3.18: color-mix(in srgb, var(--accent-color) 80%, var(--view-fg-color)): the rest,
// 1 - 0.8 = 0.2
const LINK_VISITED_TEXT_SHARE: f32 = 0.2;

/// A selected row's fill, the accent's share of it; hovered and pressed.
// gnome.md 1.6, 3.7: var(--accent-bg-color) 25, 32 and 39 % (_colors.scss:276-278 at libadwaita
// 1.10.0); gnome-rows.md GN-3 (measured): 25 %, hovered 32 %
const SELECTION_ALPHA: f32 = 0.25;
const SELECTION_HOVER_ALPHA: f32 = 0.32;
const SELECTION_PRESSED_ALPHA: f32 = 0.39;

/// The selected text's background, the accent's share of it.
// gnome.md 1.7: var(--accent-bg-color) 30% (_common.scss:64-71 at libadwaita 1.10.0);
// gnome-rows.md GN-3 (measured)
const TEXT_SELECTION_ALPHA: f32 = 0.3;

/// The selected text's background in a field without the focus, the window
/// text's share of it.
// gnome.md 1.7: var(--view-fg-color) 10% (_common.scss:64-71 at libadwaita 1.10.0)
const TEXT_SELECTION_UNFOCUSED_ALPHA: f32 = 0.1;

/// A link's background, at rest and under the pointer: transparent.
// `link.background_color`: gnome.md 2.11: none, transparent
// `link.hover_background`: platform-facts.md (§2.28): GNOME hover_background **(none)**,
// transparent as background_color
const LINK_BACKGROUND: Color = srgb8(0x0000_0000);

/// The UI font's family.
// `defaults.font.family`: font-name's default 'Adwaita Sans 11' (gsettings-desktop-schemas 51.0
// org.gnome.desktop.interface.gschema.xml.in:107-108)
const FONT_FAMILY: &str = "Adwaita Sans";

/// The UI font's size, in points.
// `defaults.font.size`, `defaults.font.defined_size`: font-name's default 'Adwaita Sans 11'
// (gsettings-desktop-schemas 51.0 org.gnome.desktop.interface.gschema.xml.in:107-108)
const FONT_SIZE_PT: f32 = 11.0;

/// The UI font's weight.
// `defaults.font.weight`: .body { font-weight: 400 } (libadwaita 1.10.0 _labels.scss:59-62)
const FONT_WEIGHT: u16 = 400;

/// The monospace font's family.
// `defaults.mono_font.family`: monospace-font-name's default 'Adwaita Mono 11'
// (gsettings-desktop-schemas 51.0 org.gnome.desktop.interface.gschema.xml.in:165-166), the
// family libadwaita's --monospace-font-family takes (libadwaita 1.10.0
// adw-style-manager.c:198-200, _labels.scss:81-84)
const MONO_FAMILY: &str = "Adwaita Mono";

/// The monospace font's size, in points.
// `defaults.mono_font.size`, `defaults.mono_font.defined_size`: monospace-font-name's default
// 'Adwaita Mono 11' (gsettings-desktop-schemas 51.0
// org.gnome.desktop.interface.gschema.xml.in:165-166), the size libadwaita's
// --monospace-font-size takes (libadwaita 1.10.0 adw-style-manager.c:205-214, _labels.scss:81-84)
const MONO_SIZE_PT: f32 = 11.0;

/// The monospace font's weight.
// `defaults.mono_font.weight`: .monospace sets no weight (libadwaita 1.10.0 _labels.scss:81-84)
// and libadwaita's font CSS none (adw-style-manager.c:169-225), so CSS's initial font-weight,
// PANGO_WEIGHT_NORMAL = 400 (GTK 4.24.1 gtk/gtkcssstylepropertyimpl.c:921-926; pango 1.58.2
// pango/pango-font.h:136)
const MONO_WEIGHT: u16 = 400;

/// The line height, a multiple of the font size.
// `defaults.line_height`: gnome.md 1.11, choice (a): Adwaita Sans's own box, which the CSS
// value `normal` takes: (1984 + 494 + 0) / 2048 = 1.20996 (adwaita-fonts 51.0), rounded to 1.21
const LINE_HEIGHT: f32 = 1.21;

/// The monospace font's line height, a multiple of its size.
// `typography.monospace.line_height`: gnome.md 3.20: Adwaita Mono's own box, (965 + 285) / 1000
// (adwaita-fonts 51.0)
const MONO_LINE_HEIGHT: f32 = 1.25;

/// The caption's line height, a multiple of its size.
// `typography.caption.line_height`: gnome.md 3.20: .caption { line-height: 140% } (libadwaita
// 1.10.0 _labels.scss:69-73)
const CAPTION_LINE_HEIGHT: f32 = 1.4;

/// The ascent and the descent of the UI font and of the monospace font, each
/// in the font's units, and how many of them its size is.
// gnome.md 1.11, 3.20: the ascents and descents of Adwaita Sans and Adwaita Mono (adwaita-fonts
// 51.0)
const FONT_BOX: [f32; 3] = [1984.0, 494.0, 2048.0];
/// See [`FONT_BOX`].
// gnome.md 3.20: 965 and 285 of 1000
const MONO_BOX: [f32; 3] = [965.0, 285.0, 1000.0];

/// What lies between two lines of one text.
// `line_gap` of every text: gnome-rows.md GN-91.2, GN-83.16 (measured): nothing
const LINE_GAP: f32 = 0.0;

/// The section heading's weight; its size is the UI font's (0.7.2's
/// `resolve_text_scale_entry`).
// `text_scale.section_heading.weight`: .heading { font-weight: 700 } (libadwaita 1.10.0
// _labels.scss:55-57), the preferences group's title (adw-preferences-group.ui:26)
const HEADLINE_WEIGHT: u16 = 700;

/// The dialog title's text style's weight.
// `text_scale.dialog_title.weight`: .title-2 { font-weight: 800 } (libadwaita 1.10.0
// _labels.scss:40-43), the alert dialog's heading (adw-alert-dialog.ui:46)
const TITLE1_WEIGHT: u16 = 800;

/// The display style's weight.
// `text_scale.display.weight`: .title-1 { font-weight: 800 } (libadwaita 1.10.0
// _labels.scss:35-38)
const DISPLAY_WEIGHT: u16 = 800;

/// The default corner radius.
// `defaults.border.corner_radius`: gnome.md 2.12
const CORNER_RADIUS: f32 = 9.0;

/// The large corner radius.
// `defaults.border.corner_radius_lg`: gnome.md 2.12
const CORNER_RADIUS_LG: f32 = 15.0;

/// The default border width.
// `defaults.border.line_width`: gnome.md 2.12
const BORDER_WIDTH: f32 = 1.0;

/// The border opacity.
// `defaults.border.opacity`: $border_opacity 15%, --border-opacity (libadwaita 1.10.0
// _colors.scss:257, :318)
const BORDER_OPACITY: f32 = 0.15;

/// The border opacity under `Contrast::High`.
// `defaults.border.opacity` under high contrast: gnome-black-box.md GN-46's high-contrast dumps
// (`out/sheet/run{1,2}/{light,dark}_hc_t1/notebook__rest.nodes.txt`): the notebook's 1 px frame
// rgba(0,0,6,0.4) light and rgba(255,255,255,0.5) dark, the text (rgba(0,0,6,0.8), #ffffff) at
// 50 %, where at normal contrast it is rgba(0,0,6,0.12) / rgba(255,255,255,0.15), the text at
// [`BORDER_OPACITY`]; the same sheet's `frame__rest` (a `GtkFrame`) the same in both
const BORDER_OPACITY_HIGH: f32 = 0.5;

/// Whether surfaces cast shadows.
// `defaults.border.shadow_enabled`: gnome.md 2.13
const SHADOW_ENABLED: bool = true;

/// The opacity of a disabled control.
// `defaults.disabled_opacity`: platform-facts.md (§2.1.6): --disabled-opacity 50%, the only
// disabled mechanism
const DISABLED_OPACITY: f32 = 0.5;

/// The opacity of a disabled control under `Contrast::High`: libadwaita's
/// `--disabled-opacity: 40%` under `prefers-contrast: more` (libadwaita
/// 1.10.0 `_colors.scss:323-328`).
// `defaults.disabled_opacity` under high contrast: gnome-rows.md GN-4 (measured): 0.4, from 0.5
const DISABLED_OPACITY_HIGH: f32 = 0.4;

/// The focus ring's width.
// `defaults.focus_ring_width`: platform-facts.md (§2.1.5): focus_ring_width: libadwaita CSS 2px
// (`focus-ring($width: 2px)`, _drawing.scss at libadwaita 1.10.0)
const FOCUS_RING_WIDTH: f32 = 2.0;

/// The focus ring's offset from the control's edge.
// `defaults.focus_ring_offset`: platform-facts.md (§2.1.5): focus_ring_offset: libadwaita CSS -2px,
// inset (`$offset: -$width`, _drawing.scss at libadwaita 1.10.0)
const FOCUS_RING_OFFSET: f32 = -2.0;

/// The primary (suggested-action) button's ring offset: `%opaque_button`
/// includes `focus-ring($outer: true, $offset: 1px)` (_buttons.scss:158 at
/// libadwaita 1.10.0), which `.suggested-action` extends (:220-221).
// `button.body` `variant=Primary` focus: gnome-rows.md GN-15 (measured): offset +1, the ring's
// outer edge 3 px outside
const PRIMARY_BUTTON_FOCUS_RING_OFFSET: f32 = 1.0;

/// How long the focus ring stays after the last key.
// `focus_ring.timeout_ms`: gnome-rows.md GN-32, GN-84.13 (measured on buttons): about 3 s, 2.9 to
// 3.7 s after the key on a clock of whole seconds
const FOCUS_RING_TIMEOUT_MS: u32 = 3000;

/// How far outside its place the focus ring begins: its line comes in from
/// nothing.
// `focus_ring.travel`: gnome-rows.md GN-84.13 (measured): at the share 0.156 of its colour the
// ring's outer edge is 3.376 out, 4 × (1 − 0.156), and its line 0.31 wide, 2 × 0.156, so the inner
// edge comes the line's 2 further
const FOCUS_RING_TRAVEL: FocusTravel = FocusTravel::new(4.0, 4.0 + FOCUS_RING_WIDTH);

/// The alpha of `currentColor` in the layer over a hovered checked or mixed
/// check, radio or switch: `color-mix(in srgb, currentColor 10%,
/// transparent)` (_checks.scss:58, _switch.scss:45 at libadwaita 1.10.0).
// `checkbox.indicator`, `radio.indicator`, `switch.track` CHECKED and HOVER: gnome-rows.md GN-41,
// GN-42 (measured): the accent under white at 10 %
const CHECKED_HOVER_LAYER_ALPHA: f32 = 0.1;

/// The alpha of the window text an off switch's track is filled with:
/// `$trough_color`, `color-mix(in srgb, currentColor 15%, transparent)`
/// (_switch.scss:6, _colors.scss:280 at libadwaita 1.10.0), translucent over
/// what lies behind; currentColor is `window_fg_color`, RGB(0 0 6 / 80%) in
/// light, so RGB(0 0 6 / 12%), white in dark, so RGB(255 255 255 / 15%)
/// (_colors.scss:33, :96).
// `switch.unchecked_background`: platform-facts.md (§2.21): Adwaita `$trough_color`, the text at
// 15 %
const TROUGH_ALPHA: f32 = 0.15;

/// The alpha of the window text a hovered off switch's track is filled with:
/// `$trough_hover_color`, `color-mix(in srgb, currentColor 20%, transparent)`
/// in place of the rest `$trough_color` (_switch.scss:6-8, _colors.scss:280-281 at
/// libadwaita 1.10.0), translucent over what lies behind as [`TROUGH_ALPHA`]:
/// RGB(0 0 6 / 16%) in light, RGB(255 255 255 / 20%) in dark; also the
/// outline of an unchecked check box and radio button under the pointer, an
/// inset 2px box-shadow (_checks.scss:20-35).
// `switch.hover_unchecked_background`: platform-facts.md (§2.21): Adwaita `$trough_hover_color`
const TROUGH_HOVER_ALPHA: f32 = 0.2;

/// The alpha of the window text an unchecked check box and radio button and
/// an off switch's track are filled with when pressed:
/// `$trough_active_color`, currentColor 25 % (_checks.scss:42-44,
/// _switch.scss:9, _colors.scss:282 at libadwaita 1.10.0).
// `checkbox.indicator`, `radio.indicator`, `switch.track` PRESSED: gnome-rows.md GN-41, GN-42
// (measured): 25 %
const TROUGH_PRESSED_ALPHA: f32 = 0.25;

/// The alpha of the window text a hovered toolbar or flat button is filled
/// with: $hover_color, `color-mix(in srgb, currentColor 7%, transparent)`
/// (_colors.scss:268, _buttons.scss:250-251 at libadwaita 1.10.0;
/// platform-facts.md (§2.13)).
const TOOLBAR_BUTTON_HOVER_ALPHA: f32 = 0.07;

/// The alpha of the window text a pressed toolbar or flat button is filled
/// with: $active_color, currentColor 16 % (_colors.scss:269,
/// _buttons.scss:254-256 at libadwaita 1.10.0; platform-facts.md (§2.13)).
const TOOLBAR_BUTTON_PRESSED_ALPHA: f32 = 0.16;

/// The alpha of the window text a checked toolbar or flat button is filled
/// with: $selected_color, currentColor 10 % (_colors.scss:270,
/// _buttons.scss:259-260 at libadwaita 1.10.0; platform-facts.md (§2.13)).
const TOOLBAR_BUTTON_CHECKED_ALPHA: f32 = 0.1;

/// The alpha of the window text a hovered checked flat button is filled
/// with: `background: $selected_hover_color` (_buttons.scss:262-263 at
/// libadwaita 1.10.0), `color-mix(in srgb, currentColor 13%, transparent)`
/// (_colors.scss:271;
/// `docs/facts/gnome/button.toml` on `v0.8.0-rc1` at `78ee0efd`).
// `toolbar.button`, `button.body` `variant=Flat` CHECKED and HOVER: gnome.md 1.36; gnome-rows.md
// GN-51, GN-76 (measured): 13 %
const FLAT_CHECKED_HOVER_ALPHA: f32 = 0.13;

/// The alpha of the window text a pressed checked flat button is filled
/// with: `background: $selected_active_color` (_buttons.scss:267-268 at
/// libadwaita 1.10.0), `color-mix(in srgb, currentColor 19%, transparent)`
/// (_colors.scss:272;
/// `docs/facts/gnome/button.toml` on `v0.8.0-rc1` at `78ee0efd`).
// `toolbar.button`, `button.body` `variant=Flat` CHECKED and PRESSED: gnome.md 1.36;
// gnome-rows.md GN-51, GN-76 (measured): 19 %
const FLAT_CHECKED_PRESSED_ALPHA: f32 = 0.19;

/// The alpha of the window text a push button is filled with at rest:
/// `$button_color`, `color-mix(in srgb, currentColor 10%, transparent)`, on
/// `%button_basic_raised` (_buttons.scss:1, :28-29 at libadwaita 1.10.0;
/// `docs/facts/gnome/button.toml` on `v0.8.0-rc1` at `78ee0efd`;
/// platform-facts.md (§2.3)); also the drop-down's trigger at rest, a raised
/// button (§2.24), the entry's fill (_entries.scss:9; §2.4), and so the text
/// area's, which [`input`] builds as the entry, and the toggle group's track
/// (_toggle-group.scss:12; §2.25).
const BUTTON_ALPHA: f32 = 0.1;

/// The alpha of the window text a hovered push button is filled with:
/// `$button_hover_color`, `color-mix(in srgb, currentColor 15%,
/// transparent)`, on `&:hover` (_buttons.scss:2, :35-36 at libadwaita 1.10.0;
/// `docs/facts/gnome/button.toml` on `v0.8.0-rc1` at `78ee0efd`); also the
/// hovered drop-down's trigger, a raised button (platform-facts.md (§2.24)).
const BUTTON_HOVER_ALPHA: f32 = 0.15;

/// The alpha of the window text a pressed push button is filled with:
/// `$button_active_color`, `color-mix(in srgb, currentColor 30%,
/// transparent)`, on `&.keyboard-activating, &:active` (_buttons.scss:3,
/// :39-41 at libadwaita 1.10.0; `docs/facts/gnome/button.toml` on
/// `v0.8.0-rc1` at `78ee0efd`); also the pressed drop-down's trigger, a
/// raised button (_dropdowns.scss:1-12 adds no fill).
// `button.body` PRESSED: gnome-rows.md GN-38 (measured): 30 %
const BUTTON_PRESSED_ALPHA: f32 = 0.3;

/// The alpha of the window text a checked push button is filled with:
/// `$button_checked_color`, `color-mix(in srgb, currentColor 30%,
/// transparent)`, on `&:checked` (_buttons.scss:4, :44-45 at libadwaita
/// 1.10.0; `docs/facts/gnome/button.toml` on `v0.8.0-rc1` at `78ee0efd`;
/// platform-facts.md (§2.3)).
const BUTTON_CHECKED_ALPHA: f32 = 0.3;

/// The alpha of the window text a hovered checked push button is filled
/// with: `$button_checked_hover_color`, `color-mix(in srgb, currentColor
/// 35%, transparent)`, on `&:checked { &:hover` (_buttons.scss:5, :47-48 at
/// libadwaita 1.10.0; `docs/facts/gnome/button.toml` on `v0.8.0-rc1` at
/// `78ee0efd`).
// `button.body` CHECKED and HOVER: gnome-rows.md GN-38 (measured): 35 %
const BUTTON_CHECKED_HOVER_ALPHA: f32 = 0.35;

/// The alpha of the window text a pressed checked push button is filled
/// with: `$button_checked_active_color`, `color-mix(in srgb, currentColor
/// 40%, transparent)`, on `&:checked { &.keyboard-activating, &:active`
/// (_buttons.scss:6, :51-53 at libadwaita 1.10.0; `docs/facts/gnome/button.toml`
/// on `v0.8.0-rc1` at `78ee0efd`).
// `button.body` CHECKED and PRESSED: $button_checked_active_color, currentColor 40 %
// (`docs/facts/gnome/button.toml` on `v0.8.0-rc1` at `78ee0efd`)
const BUTTON_CHECKED_PRESSED_ALPHA: f32 = 0.4;

/// The layer over a pressed checked or mixed check, radio or switch:
/// `RGB(0 0 6 / 20%)` (_checks.scss:59, _switch.scss:46 at libadwaita
/// 1.10.0), 20 % of 255 being 51 exactly.
// `checkbox.indicator`, `radio.indicator`, `switch.track` CHECKED and PRESSED: gnome-rows.md
// GN-41, GN-42 (measured): black at 20 %, their dumps' rgba(0,0,6,0.2), #00000633
const CHECKED_PRESSED_LAYER: Color = srgb8(0x0000_0633);

/// The alpha of its text a destructive button is filled with at rest.
// `button.body` `variant=Destructive`: gnome.md E11; gnome-rows.md GN-38 (measured): #c3000026
// light and #ff938c26 dark, the button's text #c30000 / #ff938c at 15 %
const DESTRUCTIVE_ALPHA: f32 = 0.15;

/// The alpha of its text a hovered destructive button is filled with.
// gnome.md E11; gnome-rows.md GN-38 (measured): #c3000033 light; dark computed by the same part
const DESTRUCTIVE_HOVER_ALPHA: f32 = 0.2;

/// The alpha of its text a pressed destructive button is filled with.
// gnome.md E11; gnome-rows.md GN-38 (measured): #c3000059 light; dark computed by the same part
const DESTRUCTIVE_PRESSED_ALPHA: f32 = 0.35;

/// The part of its opacity a disabled flat button, toolbar button, toggle
/// label or link keeps.
// gnome.md 3.23: $strong_disabled_opacity 30 %, `&:disabled:not(:checked)` (_buttons.scss:272-274,
// _colors.scss:311 at libadwaita 1.10.0); measured/gnome.md 4d and R6, gnome.md E8 (measured):
// 0.3 for a flat and a toolbar button, a link and a toggle's label
const STRONG_DISABLED_OPACITY: f32 = 0.3;

/// The alpha of the text in dimmed text: the placeholder and a closed
/// expander's arrow.
// `input.placeholder_color`, `expander.arrow_color`: gnome.md 1.35, 1.22: .dimmed { opacity:
// var(--dim-opacity) }, 55 % (_entries.scss:20-22, _lists.scss:389-390, _labels.scss:13-15,
// _colors.scss:319 at libadwaita 1.10.0); gnome-rows.md GN-39 (measured)
const DIM_OPACITY: f32 = 0.55;

/// The alpha of the window text a hovered list row is filled with.
// `list.hover_background`: gnome.md 2.3: $view_hover_color, currentColor 4 % (_lists.scss:75-76,
// _colors.scss:274 at libadwaita 1.10.0); a hovered card's layer too: gnome.md E13,
// gnome-rows.md GN-53 (measured): #00000608 / #ffffff0a
const VIEW_HOVER_ALPHA: f32 = 0.04;

/// The alpha of the window text in a pressed card's layer.
// gnome.md E13; gnome-rows.md GN-53 (measured): #00000610 / #ffffff14: 8 % of the text, whose own
// alpha is 0.8 light
const CARD_PRESSED_ALPHA: f32 = 0.08;

/// The alpha of the window text a hovered expander's header is filled with.
// `expander.hover_background`: gnome.md 1.21: %boxed_list_row's :hover, currentColor 3 %
// (_lists.scss:352-355, :524-526 at libadwaita 1.10.0); gnome-rows.md GN-54 (measured): #00000606
const BOXED_ROW_HOVER_ALPHA: f32 = 0.03;

/// The alpha of the window text a hovered or open menu item is filled with.
// `menu.hover_background`, `menu_bar.item` HOVER, OPEN: gnome.md 2.4: $selected_color,
// currentColor 10 % (_menus.scss:141-144, _colors.scss:270 at libadwaita 1.10.0); gnome.md E14;
// gnome-rows.md GN-47, GN-83.14 (measured): #00000614 / #ffffff1a
const MENU_HOVER_ALPHA: f32 = 0.1;

/// The alpha of the window text a pressed menu item is filled with.
// gnome.md 3.4: $selected_active_color, currentColor 19 % (_menus.scss:146-148, _colors.scss:272
// at libadwaita 1.10.0)
const MENU_PRESSED_ALPHA: f32 = 0.19;

/// The alpha of the window text in a list header's label at rest.
// gnome.md 3.15: a column title at 40 % (_column-view.scss:27-48 at libadwaita 1.10.0);
// gnome-rows.md GN-49 (measured): #00000652
const LIST_HEADER_ALPHA: f32 = 0.4;

/// The alpha of the window text in a hovered list header's label; a
/// pressed one's is the whole text.
// gnome.md 3.15: 70 % hovered, 100 % pressed (_column-view.scss:27-48 at libadwaita 1.10.0)
const LIST_HEADER_HOVER_ALPHA: f32 = 0.7;

/// The alpha of the window text the scroll bar's handle is filled with at
/// rest.
// `scrollbar.thumb_color`: gnome.md 1.19: currentColor 20 % (_scrolling.scss:19 at libadwaita
// 1.10.0); gnome-rows.md GN-45 (measured)
const SCROLLBAR_THUMB_ALPHA: f32 = 0.2;

/// The alpha of the window text a hovered handle is filled with.
// `scrollbar.thumb_hover_color`: gnome.md 2.5: currentColor 40 % (_scrolling.scss:21 at
// libadwaita 1.10.0); gnome-rows.md GN-45 (measured)
const SCROLLBAR_THUMB_HOVER_ALPHA: f32 = 0.4;

/// The alpha of the window text a pressed handle is filled with.
// `scrollbar.thumb_active_color`: gnome.md 1.20: currentColor 60 % (_scrolling.scss:23 at
// libadwaita 1.10.0); gnome-rows.md GN-45 (measured)
const SCROLLBAR_THUMB_PRESSED_ALPHA: f32 = 0.6;

/// The alpha of the window text an overlay scroll bar's groove is filled
/// with under the pointer; at rest it has no fill.
// gnome.md 3.11: the trough at 10 % with the pointer on the bar (_scrolling.scss:47-63 at
// libadwaita 1.10.0); gnome-rows.md GN-84.19 (measured): #00000614
const SCROLLBAR_TRACK_HOVER_ALPHA: f32 = 0.1;

/// The line round a tiled window, and its width.
// `window.tiled.line`: gnome.md E16, E72; measured/gnome.md GN-67 (measured): rgba(0, 0, 6, 0.12),
// an outset shadow with a spread of 1 and no blur, in light and dark
const TILED_LINE_COLOR: Color = srgb8(0x0000_061f);
const TILED_LINE_WIDTH: f32 = 1.0;

/// The opacity of an inactive window's title.
// `window.title` of an inactive window: gnome.md 3.14: `&:backdrop > windowhandle { opacity: 0.5
// }` (_header-bar.scss:41-47 at libadwaita 1.10.0); measured/gnome.md R13 (GN-5, GN-66): the
// header bar's whole content at 0.5
const BACKDROP_OPACITY: f32 = 0.5;

/// The switch's thumb's shadow, off and on, in both schemes.
// gnome.md 3.19: 0 2px 4px RGB(0 0 6 / 20%) (_switch.scss:29 at libadwaita 1.10.0);
// gnome-rows.md GN-42 (measured): #00000633, blur 4, 2 down
const SWITCH_THUMB_SHADOW: ShadowLayer = shadow(2.0, 4.0, 0.0, 0x0000_0633);

/// The slider's handle's edge, in both schemes, all a disabled one has of
/// [`SLIDER_THUMB_SHADOWS`].
// `slider.thumb` shadows: gnome.md 3.9: 0 0 0 1px RGB(0 0 6 / 10%) (_scale.scss:31, :51 at
// libadwaita 1.10.0); gnome-rows.md GN-43 (measured); disabled: platform-facts.md (§2.9) and the
// sheet's `scale__disabled` (measured)
const SLIDER_THUMB_EDGE: ShadowLayer = shadow(0.0, 0.0, 1.0, 0x0000_061a);

/// The slider's handle's edge and shadow, in both schemes.
// `slider.thumb` shadows: gnome.md 3.9: the edge and 0 2px 4px RGB(0 0 6 / 20%) (_scale.scss:31,
// :51 at libadwaita 1.10.0); gnome-rows.md GN-43 (measured)
const SLIDER_THUMB_SHADOWS: [ShadowLayer; 2] = [SLIDER_THUMB_EDGE, SWITCH_THUMB_SHADOW];

/// The outline and the two shadows of a card and of a boxed list, in both
/// schemes.
// `card.container`, `expander.container` shadows: gnome.md 3.21: 0 0 0 1px RGB(0 0 6 / 3%), 0 1px
// 3px 1px RGB(0 0 6 / 7%), 0 2px 6px 2px RGB(0 0 6 / 3%) (_misc.scss:206-208 at libadwaita
// 1.10.0); 0.07 × 255 = 17.85, 0x12; 0.03 × 255 = 7.65, 0x08
const CARD_SHADOWS: [ShadowLayer; 3] = [
    shadow(0.0, 0.0, 1.0, 0x0000_0608),
    shadow(1.0, 3.0, 1.0, 0x0000_0612),
    shadow(2.0, 6.0, 2.0, 0x0000_0608),
];

/// The two shadows of a toggle group's selected toggle, a card's without its
/// outline, in both schemes.
// `segmented_control.segment(SELECTED)` shadows: gnome.md E6; gnome-rows.md GN-83.7 (measured)
const SEGMENT_SELECTED_SHADOWS: [ShadowLayer; 2] = [
    shadow(1.0, 3.0, 1.0, 0x0000_0612),
    shadow(2.0, 6.0, 2.0, 0x0000_0608),
];

/// The outline and the two shadows of a popover and of a menu, in both
/// schemes.
// `popover.panel`, `menu.panel`, `combo_box.list` shadows: gnome.md 3.21, E5: 0 0 0 1px RGB(0 0 0 /
// 5%), 0 1px 5px 1px RGB(0 0 0 / 9%), 0 2px 14px 3px RGB(0 0 0 / 5%) (_popovers.scss:19-21 at
// libadwaita 1.10.0); gnome-rows.md GN-47, GN-83.6 (measured)
const POPOVER_SHADOWS: [ShadowLayer; 3] = [
    shadow(0.0, 0.0, 1.0, 0x0000_000d),
    shadow(1.0, 5.0, 1.0, 0x0000_0017),
    shadow(2.0, 14.0, 3.0, 0x0000_000d),
];

/// The active window's shadows and outline, in both schemes.
// `window.frame` shadows: gnome.md 3.13 (_window.scss:3-10 at libadwaita 1.10.0); measured/gnome.md
// GN-64 (measured): 15 % blur 14 spread 5, 10 % blur 5 spread 2, 5 % spread 1, none offset
const WINDOW_SHADOWS: [ShadowLayer; 3] = [
    shadow(0.0, 14.0, 5.0, 0x0000_0026),
    shadow(0.0, 5.0, 2.0, 0x0000_001a),
    shadow(0.0, 0.0, 1.0, 0x0000_000d),
];

/// An inactive window's shadow and outline, in both schemes.
// `window.frame` shadows of an inactive window: gnome.md E4; measured/gnome.md GN-64 (measured):
// 8 % blur 10 spread 5, 5 % spread 1
const WINDOW_INACTIVE_SHADOWS: [ShadowLayer; 2] = [
    shadow(0.0, 10.0, 5.0, 0x0000_0014),
    shadow(0.0, 0.0, 1.0, 0x0000_000d),
];

/// The dialog's shadows and outline, in both schemes.
// `dialog.panel` shadows: gnome.md 3.13: 0 0 14px 2px RGB(0 0 6 / 3%), 0 0 5px 2px RGB(0 0 6 /
// 10%) (_dialogs.scss:78-82 at libadwaita 1.10.0), the outline RGB(0 0 0 / 5%)
const DIALOG_SHADOWS: [ShadowLayer; 3] = [
    shadow(0.0, 14.0, 2.0, 0x0000_0608),
    shadow(0.0, 5.0, 2.0, 0x0000_061a),
    shadow(0.0, 0.0, 1.0, 0x0000_000d),
];
/// The switch's ring offset: `switch` includes `focus-ring($offset: 1px,
/// $outer: true)` (_switch.scss:18 at libadwaita 1.10.0), outside the track.
// `switch.track` focus: gnome-rows.md GN-15 (measured): offset +1, 52 x 32 round the 46 x 26
const SWITCH_FOCUS_RING_OFFSET: f32 = 1.0;

/// The slider thumb's ring offset: `scale` includes `focus-ring("> trough >
/// slider", $offset: 0)` (_scale.scss:29 at libadwaita 1.10.0).
// `slider.thumb` focus: gnome-rows.md GN-15, GN-43 (measured): 24 x 24 round the thumb of 20, so
// 2 px of ring on each side and 0 between
const SLIDER_THUMB_FOCUS_RING_OFFSET: f32 = 0.0;

/// A segment's ring offset: a toggle group's `> toggle` includes
/// `focus-ring($outer: true, $offset: 0)` (_toggle-group.scss:28, :63 at
/// libadwaita 1.10.0).
// `segmented_control.segment` focus: gnome-rows.md GN-15 (measured): radius 8 round the toggle's 6,
// so 2 px of ring and 0 between
const SEGMENT_FOCUS_RING_OFFSET: f32 = 0.0;

/// The expander header's ring offset: the header is a `%boxed_list_row`
/// (_lists.scss:524-526 at libadwaita 1.10.0), which includes
/// `focus-ring($offset: -1px)` (:343-344).
// `expander.header` focus: %boxed_list_row's ring, offset -1 (_lists.scss at libadwaita 1.10.0); no
// run drew it yet
const EXPANDER_HEADER_FOCUS_RING_OFFSET: f32 = -1.0;

/// An activatable card's ring offset: the ring's outer edge 1 px outside the
/// card, so its inner edge 1 px inside.
// gnome.md E13; gnome-rows.md GN-15 (measured): 2 px, 1 px outside, radius 13 round the card's 12
const CARD_FOCUS_RING_OFFSET: f32 = -1.0;

/// The focus ring's alpha: libadwaita's `$focus_border_color`, the
/// standalone accent at 50 % (libadwaita 1.10.0 `_colors.scss:260`, `:307`;
/// `_drawing.scss:20`), as 0.7.2's GNOME reader states it for the system's
/// accent (`src/gnome/accent.rs`, `focus_ring`).
// `defaults.focus_ring_color`: gnome-rows.md GN-15 (measured): #0461be80, #81d0ff80 dark: 50 %
const FOCUS_RING_ALPHA: f32 = 0.5;

/// The focus ring's alpha under `Contrast::High`: libadwaita's
/// `$focus_border_color_hc`, the standalone accent at 80 % where it draws
/// the ring at 50 % otherwise (libadwaita 1.10.0 `_colors.scss:261`, `:308`;
/// `_drawing.scss:24-26`), as 0.7.2's GNOME reader states it
/// (`src/gnome/accent.rs`, `focus_ring`). It applies to the default accent
/// too: the ring is `var(--accent-color)`, the standalone colour of whatever
/// `--accent-bg-color` is (libadwaita 1.10.0 `_colors.scss:166-170`).
// `defaults.focus_ring_color` under high contrast: gnome-rows.md GN-4, GN-15 (measured): 80 %
const FOCUS_RING_ALPHA_HIGH: f32 = 0.8;

/// The icon set.
// `Resolved.icon_set`: GtkIconTheme follows the freedesktop Icon Theme Specification (GTK 4.24.1
// gtk/gtkicontheme.c:75)
const ICON_SET: IconSet = IconSet::Freedesktop;

/// The icon theme.
// `Resolved.icon_theme`: icon-theme's default 'Adwaita' (gsettings-desktop-schemas 51.0
// org.gnome.desktop.interface.gschema.xml.in:86-87)
const ICON_THEME: &str = "Adwaita";

/// The pointer's theme.
// `layout.cursor_theme`: gnome-rows.md GN-1 (measured): the schema's default
const CURSOR_THEME: &str = "Adwaita";

/// The pointer's size.
// `layout.cursor_size_px`: gnome-rows.md GN-1 (measured): the schema's default
const CURSOR_SIZE: f32 = 24.0;

/// A toolbar icon's size.
// `defaults.icon_sizes.toolbar`: -gtk-icon-size's initial value, 16px (GTK 4.24.1
// gtk/gtkcssstylepropertyimpl.c:1285-1290)
const ICON_TOOLBAR: f32 = 16.0;

/// A small icon's size.
// `defaults.icon_sizes.small`: .normal-icons { -gtk-icon-size: 16px } (libadwaita 1.10.0
// _common.scss:34-36)
const ICON_SMALL: f32 = 16.0;

/// A large icon's size.
// `defaults.icon_sizes.large`: .large-icons { -gtk-icon-size: 32px } (libadwaita 1.10.0
// _common.scss:38-41)
const ICON_LARGE: f32 = 32.0;

/// The gap between widgets.
// `layout.widget_gap`: gnome.md 2.14, choice (a): a preferences group's border-spacing 6px
// (libadwaita 1.10.0 _preferences.scss:7-9)
const WIDGET_GAP: f32 = 6.0;

/// A container's margin.
// `layout.container_margin`: gnome.md 2.15, choice (a): a preferences page's margin 24px 12px, its
// sides' (libadwaita 1.10.0 _preferences.scss:1-3)
const CONTAINER_MARGIN: f32 = 12.0;

/// A window's margin.
// `layout.window_margin`: gnome.md 2.15, choice (a): a preferences page's margin 24px 12px, its
// sides' (libadwaita 1.10.0 _preferences.scss:1-3)
const WINDOW_MARGIN: f32 = 12.0;

/// The gap between sections.
// `layout.section_gap`: gnome.md 2.16, choice (a): border-spacing 24px between preferences groups
// (libadwaita 1.10.0 _preferences.scss:1-3)
const SECTION_GAP: f32 = 24.0;

/// The delay before a tooltip shows.
// `tooltip.show_delay`: platform-facts.md (§2.7): GTK HOVER_TIMEOUT 500 (gtktooltip.c:71-73)
const TOOLTIP_SHOW_MS: u32 = 500;

/// The double-click interval.
// `timings.double_click_ms`: gnome.md E25; gnome-rows.md GN-1 (measured): the schema's default
const DOUBLE_CLICK_MS: u32 = 400;

/// The distance that starts a drag, along either axis.
// `timings.drag_threshold_px`: gnome.md E25; gnome-rows.md GN-1 (measured): the schema's default
const DRAG_THRESHOLD: f32 = 8.0;

/// The time within which the next control's tooltip comes sooner.
// `timings.tooltip_reshow_ms`, `timings.tooltip_reshow_from`: gnome-rows.md GN-92.12 (measured): the
// sooner one where it is due within 500 ms of the last one's closing (the latest at 497.6), however
// long that had been shown
const TOOLTIP_RESHOW_MS: u32 = 500;

/// The delay before the next control's tooltip shows, one just shown.
// `timings.tooltip_reshow_delay_ms`: gnome-rows.md GN-92.12 (measured): 61 ms after the pointer's
// last move (60.6 to 68.1 in 125 trials), which refines GN-84.3's 75 and gnome.md E65
const TOOLTIP_RESHOW_DELAY_MS: u32 = 61;

/// How long a tooltip stays after the pointer has left its control.
// `timings.tooltip_linger_ms`: gnome-rows.md GN-84.2, GN-84.3 (measured): gone in the frame the
// pointer leaves in
const TOOLTIP_LINGER_MS: u32 = 0;

/// How long an overlay scroll bar stays after the last move.
// `timings.scrollbar_auto_hide_ms`: gnome.md E24; gnome-rows.md GN-84.19 (measured)
const SCROLLBAR_AUTO_HIDE_MS: u32 = 2000;

/// The delay before a hovered item's submenu opens.
// `timings.menu_hover_open_ms`: gnome-rows.md GN-84.7 (measured): a nested submenu is there on the
// first frame
const MENU_HOVER_OPEN_MS: u32 = 0;

/// The delay before a submenu left by the pointer closes.
// `timings.menu_hover_close_ms`: gnome-rows.md GN-84.7 (measured): about 97 ms after the pointer
// moved to another item
const MENU_HOVER_CLOSE_MS: u32 = 97;

/// How long Alt is held before the labels' mnemonics are underlined.
// `typography.mnemonic_delay_ms`: gnome.md E26; gnome-rows.md GN-35 (measured): about 300 ms
const MNEMONIC_DELAY_MS: u32 = 300;

/// The delay before a held key repeats.
// `timings.key_repeat_delay_ms`: gnome.md E23; gnome-rows.md GN-84.12 (measured)
const KEY_REPEAT_DELAY_MS: u32 = 500;

/// The time between a held key's repeats.
// `timings.key_repeat_interval_ms`: gnome.md E23; gnome-rows.md GN-84.12 (measured)
const KEY_REPEAT_INTERVAL_MS: u32 = 30;

/// The delay before a held step button repeats.
// `timings.spin_repeat_delay_ms`: gnome.md E23; gnome-rows.md GN-84.11 (measured)
const SPIN_REPEAT_DELAY_MS: u32 = 500;

/// The time between a held step button's steps.
// `timings.spin_repeat_interval_ms`: gnome.md E23; gnome-rows.md GN-84.11 (measured)
const SPIN_REPEAT_INTERVAL_MS: u32 = 50;

/// The caret's visible half of a blink.
// `input.caret_blink_on`: platform-facts.md (§2.4): half cursor-blink-time, 1200 by default
// (org.gnome.desktop.interface.gschema.xml.in:70-77 at gsettings-desktop-schemas 51.0;
// gtktext.c:6866-6873 at GTK 4.24.1)
const CARET_BLINK_ON_MS: u32 = 600;

/// The caret's hidden half of a blink.
// `input.caret_blink_off`: platform-facts.md (§2.4): the other half, hidden
const CARET_BLINK_OFF_MS: u32 = 600;

/// How long the caret blinks before it stays visible.
// `input.caret_blink_timeout`: platform-facts.md (§2.4): cursor-blink-timeout, 10 s by default
// (org.gnome.desktop.interface.gschema.xml.in:78-85 at gsettings-desktop-schemas 51.0)
const CARET_BLINK_TIMEOUT_MS: u32 = 10_000;

/// How long each edge of a blink fades, inside the blink's two halves.
// `caret.fade_ms`: gnome-rows.md GN-33, GN-74 (measured): a linear fade of 300 ms
const CARET_FADE_MS: u32 = 300;

/// The caret's width as a part of its line's height, one pixel added and the
/// sum cut to whole pixels ([`caret_width`]).
// `caret.width`: gnome-rows.md GN-34 (measured): int(line height x 0.04 + 1), 1 px at a line of 18,
// 2 at 27
const CARET_ASPECT_RATIO: f32 = 0.04;

/// The weight of a button's, a drop-down's and a toggle's label.
// `button.label`, `segmented_control.label`, `combo_box.label` weight: gnome.md 3.1: font-weight:
// bold (_buttons.scss:24, _toggle-group.scss:30 at libadwaita 1.10.0); gnome-rows.md GN-52
// (measured): a drop-down's label Bold 11
const BUTTON_LABEL_WEIGHT: u16 = 700;

/// The push button's least width, a label-only button's.
// `button.min_width`: gnome.md 1.14: min-width 16 plus the label-only button's padding, 17 + 17
// (_buttons.scss:21, :72-75 at libadwaita 1.10.0; gtksizerequest.c:297-298 at GTK 4.24.1);
// gnome-rows.md GN-38 (measured): an "OK" button is 56 wide
const BUTTON_MIN_WIDTH: f32 = 50.0;

/// The push button's least height.
// `button.min_height`: min-height 24px (libadwaita 1.10.0 _buttons.scss:20) plus the padding
// above and below, 5 + 5 (_buttons.scss:22), which GTK adds to the CSS minimum (GTK 4.24.1
// gtk/gtksizerequest.c:194-197, :297): 34, as platform-facts.md (§2.3) `min_height` has it
const BUTTON_MIN_HEIGHT: f32 = 34.0;

/// The push button's padding left and right.
// `button.border.padding.left`, `button.border.padding.right`: platform-facts.md (§2.3):
// Adwaita CSS, a label-only button (.text-button, _buttons.scss:72-75) 17; 5
const BUTTON_PADDING_HORIZONTAL: f32 = 17.0;

/// The push button's padding above and below.
// `button.border.padding.top`, `button.border.padding.bottom`: padding: 5px 10px (libadwaita
// 1.10.0 _buttons.scss:22), which a label-only button keeps above and below (:72-74)
const BUTTON_PADDING_VERTICAL: f32 = 5.0;

/// The push button's outline width.
// `button.border.line_width`: platform-facts.md §2.3 border.line_width: 0 at rest, a
// $button_color fill with no border; the inset 1px line only under prefers-contrast: more
// (_buttons.scss:28-33)
const BUTTON_BORDER_WIDTH: f32 = 0.0;

/// The gap between a button's icon and its text.
// `button.icon_text_gap`: gnome.md 1.15: buttoncontent > box { border-spacing: 6px }
// (_buttons.scss:626-628 at libadwaita 1.10.0); gnome-rows.md GN-38 (measured): 6
const BUTTON_ICON_TEXT_GAP: f32 = 6.0;

/// The pill button's height, its corners' radius half of it.
// `button.body` `shape=Pill`: gnome.md E73: `.pill` 44 high, corners 22
const PILL_BUTTON_HEIGHT: f32 = 44.0;

/// The pill button's padding left and right.
// gnome.md E73: 32 of room at each side
const PILL_BUTTON_PADDING_HORIZONTAL: f32 = 32.0;

/// An icon button's side, square or round.
// `button.body` `shape=Square`, `shape=Circle`: gnome-rows.md GN-38 (measured): an image button 34
// x 34 with a 16 px icon; gnome.md E73: `.circular` 34 x 34, round
const ICON_BUTTON_SIZE: f32 = 34.0;

/// The room round an icon button's icon box, on every side.
// gnome-rows.md GN-13, GN-76 (measured): a 34 x 34 image button's content is 24 x 24, so 5
const ICON_BUTTON_PADDING: f32 = 5.0;

/// How a button's, a check's, a column title's, a slider's groove's, a
/// switch's track's and a toolbar button's colours go from one state's to the
/// next, and how the focus ring comes and goes; a row, an expander's arrow and
/// a switch's thumb change at once, a scroll bar evenly
/// ([`SCROLLBAR_TRANSITION`]).
// gnome-rows.md GN-92.5, GN-92.6, GN-92.8 to GN-92.10 and GN-92.16 (measured): 200 ms on
// cubic-bezier(0.25, 0.46, 0.45, 0.94), both ways, no frame off it by more than 0.001 of the way
// (colours recorded in 8 bits: by about what those round off), on a column's title, a slider's
// groove and its filled part, a check box and a radio button, a push button, a switch's track, a
// caption button and the ring. No recording frame by frame of a tool bar's button, a drop-down's
// field and a toggle: one stylesheet, eight parts measured on it, so the same
const STATE_TRANSITION: Transition = Transition {
    duration_ms: 200,
    delay_ms: 0,
    timing: Timing::CubicBezier(0.25, 0.46, 0.45, 0.94),
};

/// A part GNOME changes, or a panel it shows, at once.
// `transition` of row fills, a switch's thumb and the panels: gnome-rows.md GN-30, GN-73, GN-84.1,
// GN-84.2 (measured): in one frame, so 0 ms; the others name their row
const NO_TRANSITION: Transition = Transition {
    duration_ms: 0,
    delay_ms: 0,
    timing: Timing::Linear,
};

/// The size of a check box's box and of a radio button's circle.
// `checkbox.indicator_width`: platform-facts.md (§2.5): min-width 14 plus padding 3 on each side
const CHECKBOX_INDICATOR_SIZE: f32 = 20.0;

/// The check box's corner radius.
// `checkbox.border.corner_radius`: platform-facts.md §2.5 border.corner_radius: $check_radius 6
// (libadwaita 1.10.0 _checks.scss:1, :67-68)
const CHECKBOX_CORNER_RADIUS: f32 = 6.0;

/// The width of an unchecked check box's and radio button's outline.
// `checkbox.border.line_width`: gnome.md 1.18: inset 0 0 0 2px (_checks.scss:27, :35 at libadwaita
// 1.10.0); gnome-rows.md GN-41 (measured): a 2 px inset line
const CHECKBOX_OUTLINE_WIDTH: f32 = 2.0;

/// The indicator's padding left and right.
// `checkbox.border.padding.left`, `checkbox.border.padding.right`: platform-facts.md (§2.5):
// Adwaita CSS check { padding: 3px }
const CHECKBOX_PADDING_HORIZONTAL: f32 = 3.0;

/// The indicator's padding above and below.
// `checkbox.border.padding.top`, `checkbox.border.padding.bottom`: gnome.md 2.17
const CHECKBOX_PADDING_VERTICAL: f32 = 3.0;

/// The radio button's dot.
// `checkbox.radio_dot_diameter`: platform-facts.md (§2.5): bullet.svg, a circle of radius 4
const RADIO_DOT_SIZE: f32 = 8.0;

/// The check mark's stroke width.
// `checkbox.check_mark_stroke_width`: platform-facts.md (§2.5): check.svg (libadwaita 1.10.0), a
// stroke 2 wide
const CHECK_MARK_STROKE_WIDTH: f32 = 2.0;

/// The gap between the indicator and its label.
// `checkbox.label_gap`: gnome.md 1.28: border-spacing 4px (_checks.scss:4 at libadwaita 1.10.0);
// gnome-rows.md GN-41 (measured): the box 20 at 4, the label at 28
const CHECKBOX_LABEL_GAP: f32 = 4.0;

/// The room round the indicator and the label, on every side.
// `checkbox.container`, `radio.container` padding: gnome-rows.md GN-41 (measured): checkbutton 4
const CHECK_CONTAINER_PADDING: f32 = 4.0;

/// The least height of a check box's or a radio button's row.
// `checkbox.container`, `radio.container` least size: gnome-rows.md GN-13, GN-41 (measured): 28
const CHECK_CONTAINER_MIN_HEIGHT: f32 = 28.0;

/// The corners of the whole check box, which its ring follows.
// `checkbox.container` corners: gnome-rows.md GN-15 (measured): the ring round the box and its
// label, radius 9
const CHECKBOX_CONTAINER_RADIUS: f32 = 9.0;

/// The corners of the whole radio button, which its ring follows.
// `radio.container` corners: gnome-rows.md GN-15 (measured): radius 14
const RADIO_CONTAINER_RADIUS: f32 = 14.0;

/// A list row's padding left and right (spec §5, `L4`: GNOME's list padding
/// cell is the row's own padding, "plain list=2 (`padding: 2px`)":
/// platform-facts.md (§2.15)).
// `list.border.padding.left`, `list.border.padding.right`: platform-facts.md (§2.15): Adwaita CSS
// plain list context, 2
const LIST_ROW_PADDING_HORIZONTAL: f32 = 2.0;

/// A list row's padding above and below.
// `list.border.padding.top`, `list.border.padding.bottom`: gnome.md 2.18: padding 2px
// (_lists.scss at libadwaita 1.10.0); gnome-rows.md GN-49 (measured): a plain row 22 high round
// its 18 px line
const LIST_ROW_PADDING_VERTICAL: f32 = 2.0;

/// A table row's padding above and below.
// `list.row` `variant=Table` padding: gnome.md E37; gnome-rows.md GN-49 (measured): rows 34 high
// round an 18 px line
const TABLE_ROW_PADDING_VERTICAL: f32 = 8.0;

/// A table cell's padding at its sides, its title's too.
// `list.row` `variant=Table` padding: gnome-rows.md GN-95.1, GN-91.3 (measured)
const TABLE_ROW_PADDING_HORIZONTAL: f32 = 6.0;

/// A list row's icon's size, the same at every text scale.
// `list.icon_size`, `list.item_icon`: gnome.md E21; gnome-rows.md GN-83.11 (measured)
const LIST_ICON_SIZE: f32 = 16.0;

/// A list row's icon's distance from the row's start.
// `list.icon_inset`: gnome.md E21; gnome-rows.md GN-83.11 (measured)
const LIST_ICON_INSET: f32 = 14.0;

/// The gap between a list row's icon and its title.
// `list.icon_text_gap`: gnome.md E21; gnome-rows.md GN-83.11 (measured)
const LIST_ICON_TEXT_GAP: f32 = 12.0;

/// The alpha of the window text in a sorted column's arrow.
// `list.sort_arrow` colour: gnome.md E21; gnome-rows.md GN-49 (measured): #000006 at 0.128 light,
// white at 0.16 dark
const LIST_SORT_ARROW_ALPHA: f32 = 0.16;

/// A list header's height.
// `list.header_height`: platform-facts.md (§2.15): the column title button's min-height 24 +
// padding 3 + 3 (_column-view.scss:12-35; _buttons.scss:18-22)
const LIST_HEADER_HEIGHT: f32 = 30.0;

/// A list header's padding above and below.
// `list.header` padding: gnome-rows.md GN-91.3 (measured): 3 above and below, 6 at the sides
const LIST_HEADER_PADDING_VERTICAL: f32 = 3.0;

/// A list header's padding left and right.
// `list.header` padding: gnome-rows.md GN-91.3 (measured): 3 above and below, 6 at the sides
const LIST_HEADER_PADDING_HORIZONTAL: f32 = 6.0;

/// The thickness of a classic scroll bar, and of an overlay one with the
/// pointer on it.
// `scrollbar.groove_width`: gnome.md 2.19: the handle's 8 and margins of 8 (_scrolling.scss:12-15,
// :42-45, :66-68, :108-111 at libadwaita 1.10.0); gnome-rows.md GN-45, GN-84.19 (measured): 24
const SCROLLBAR_GROOVE_WIDTH: f32 = 24.0;

/// The thickness of an overlay scroll bar at rest.
// gnome.md 2.19, E38; gnome-rows.md GN-84.19 (measured): 11
const SCROLLBAR_REST_GROOVE_WIDTH: f32 = 11.0;

/// How a scroll bar's widths and fills go from one state's to the next:
/// evenly, where the other parts slow down ([`STATE_TRANSITION`]).
// `scrollbar.track`, `scrollbar.thumb` transition: gnome-rows.md GN-92.16 (measured on an overlay
// bar, the pointer onto its groove, onto its handle and off): 200 ms, linear, no frame off it by
// more than its 8 bits round off; STATE_TRANSITION's curve is off by 0.13 there. No delay, 0: the
// start is fitted to the frames and not measured apart. No recording of a classic bar: one
// stylesheet, so the same
const SCROLLBAR_TRANSITION: Transition = Transition {
    duration_ms: 200,
    delay_ms: 0,
    timing: Timing::Linear,
};

/// How an overlay scroll bar's opacity comes and goes.
// `scrollbar.reveal_transition`, `scrollbar.hide_transition`: gnome-rows.md GN-84.19, fitted to all
// its kept frames (runs 51931111166 and 51932562319, twelve showings and twelve hidings): 1000 ms
// on a cubic ease-out (1/3, 1, 2/3, 1), no frame off it by more than 0.0038, one step of its 8
// bits; C200 is off by 0.022, a straight line by 0.082. The 870 ms of the row are where that curve
// rounds to the whole. No delay, 0: the start is fitted to the frames and not measured apart
const SCROLLBAR_COMES_AND_GOES: Transition = Transition {
    duration_ms: 1000,
    delay_ms: 0,
    timing: Timing::CubicBezier(1.0 / 3.0, 1.0, 2.0 / 3.0, 1.0),
};

/// The width the groove's fill is painted in.
// `scrollbar.track_painted_width`: gnome.md 2.19; gnome-rows.md GN-84.19 (measured): the trough
// under the pointer 8 wide
const SCROLLBAR_TROUGH_WIDTH: f32 = 8.0;

/// The corner radius of the groove's fill: its ends are half circles.
// `scrollbar.track.corners`: gnome-rows.md GN-92.30 (measured): 4
const SCROLLBAR_TROUGH_CORNER_RADIUS: f32 = 4.0;

/// The space between each end of the groove and the end of its view, which
/// the handle keeps too, where the groove is not painted as well.
// `scrollbar.track.margin`: gnome-rows.md GN-92.30 (measured): 9, overlay and classic, at rest and
// under the pointer, upright and flat
const SCROLLBAR_TROUGH_END_MARGIN: f32 = 9.0;

/// The handle's thickness, an overlay one's with the pointer on the bar.
// `scrollbar.thumb_width`: gnome.md 2.20 (_scrolling.scss:2-3 at libadwaita 1.10.0); gnome-rows.md
// GN-45, GN-84.19 (measured)
const SCROLLBAR_THUMB_WIDTH: f32 = 8.0;

/// The thickness of an overlay scroll bar's handle at rest.
// gnome.md E38; gnome-rows.md GN-26, GN-84.19 (measured): 3
const SCROLLBAR_REST_THUMB_WIDTH: f32 = 3.0;

/// The space between the handle and its view's edge, an overlay one's with
/// the pointer on the bar, and an overlay one's at rest.
// `scrollbar.thumb.margin`: gnome-rows.md GN-45 (measured): 8 from the outer edge; gnome.md 2.19
// (_scrolling.scss:12-15 at libadwaita 1.10.0): the same 8 of an overlay bar's 24
const SCROLLBAR_THUMB_MARGIN: f32 = 8.0;
// gnome-rows.md GN-84.19 (measured): the handle 3 wide at x 213 of a list 220 wide; gnome.md 2.19:
// 3 + 4 + 4
const SCROLLBAR_REST_THUMB_MARGIN: f32 = 4.0;

/// The handle's corner radius.
// `scrollbar.thumb` corners: gnome-rows.md GN-45 (measured): 4
const SCROLLBAR_THUMB_CORNER_RADIUS: f32 = 4.0;

/// The width of the line round an overlay scroll bar's handle.
// gnome.md 3.11: 1 px (_scrolling.scss:76-77 at libadwaita 1.10.0)
const SCROLLBAR_THUMB_EDGE_WIDTH: f32 = 1.0;

/// The handle's least length.
// `scrollbar.min_thumb_length`: gnome.md 2.20 (_scrolling.scss:12-13 at libadwaita 1.10.0);
// gnome-rows.md GN-45 (measured)
const SCROLLBAR_MIN_THUMB_LENGTH: f32 = 40.0;

/// Whether the scroll bar overlays the content.
// `scrollbar.overlay_mode`: platform-facts.md (§2.8): gsettings overlay-scrolling, default true
// (gsettings-desktop-schemas 51.0 org.gnome.desktop.interface.gschema.xml.in:261-262)
const SCROLLBAR_OVERLAY: bool = true;

/// The tooltip's padding left and right.
// `tooltip.border.padding.left`, `tooltip.border.padding.right`: platform-facts.md (§2.7): Adwaita
// CSS 10; 6
const TOOLTIP_PADDING_HORIZONTAL: f32 = 10.0;

/// The tooltip's padding above and below.
// `tooltip.border.padding.top`, `tooltip.border.padding.bottom`: gnome.md 2.21
const TOOLTIP_PADDING_VERTICAL: f32 = 6.0;

/// The width a tooltip's text wraps at, in digits of its font.
// `tooltip.panel` greatest width: gnome.md 2.22: `max-width-chars` 50 (ui/gtktooltipwindow.ui:17-18
// at GTK 4.24.1); gnome.md E55 (measured): 50 digits, windows 470 wide at text scale 1 and 720 at
// 1.5
const TOOLTIP_MAX_DIGITS: f32 = 50.0;

/// The width of Adwaita Sans's widest digit, as a part of the font's size;
/// GTK counts it in whole pixels.
// gnome.md 2.22: 0.646 em; gnome.md E55 (measured): 9 at 14.667 px, 14 at 22 px
const FONT_DIGIT_WIDTH: f32 = 0.646;

/// The text field's least height.
// `input.min_height`: gnome.md 2.23
const INPUT_MIN_HEIGHT: f32 = 34.0;

/// The text field's padding left and right.
// `input.border.padding.left`, `input.border.padding.right`: platform-facts.md (§2.4): Adwaita CSS
// 9; 0 (CSS sets no vertical padding)
const INPUT_PADDING_HORIZONTAL: f32 = 9.0;

/// The text field's padding above and below.
// `input.border.padding.top`, `input.border.padding.bottom`: gnome.md 2.23
const INPUT_PADDING_VERTICAL: f32 = 0.0;

/// The width of each of a number field's two step buttons.
// `input.step_buttons`: gnome.md E22; gnome-rows.md GN-39 (measured): 33 x 34
const STEP_BUTTON_WIDTH: f32 = 33.0;

/// The line at the start of a number field's step button.
// `input.step_button` stroke: gnome.md E22; gnome-rows.md GN-39 (measured): 1 px
const STEP_BUTTON_LINE_WIDTH: f32 = 1.0;

/// The text field's outline width, in every state: 0.7.2 has one line width
/// for its border.
// `input.border.line_width`: platform-facts.md §2.4 border.line_width: 0 at rest, a $button_color
// fill with no border; the inset 1px line only under prefers-contrast: more (_entries.scss:9-15)
const INPUT_BORDER_WIDTH: f32 = 0.0;

/// The text area's padding left and right.
// `text_area.border.padding.left`, `text_area.border.padding.right`: platform-facts.md (§2.29):
// textview sets no padding, GtkTextView's margins default to 0
const TEXT_AREA_PADDING_HORIZONTAL: f32 = 0.0;

/// The text area's padding above and below.
// `text_area.border.padding.top`, `text_area.border.padding.bottom`: gnome.md 2.24
const TEXT_AREA_PADDING_VERTICAL: f32 = 0.0;

/// The link's decoration.
// `link.underline_enabled`: gnome.md 2.25
const LINK_DECORATION: DecorationKind = DecorationKind::Underline;

/// The slider's groove thickness.
// `slider.track` size: gnome.md E1; gnome-rows.md GN-43 (measured): 4 high, radius 2
const SLIDER_TRACK_HEIGHT: f32 = 4.0;

/// The slider's handle diameter.
// `slider.thumb_diameter`: gnome.md 2.26
const SLIDER_THUMB_DIAMETER: f32 = 20.0;

/// A tick mark's length.
// `slider.tick_mark_length`: gnome.md 1.30: $_marks_length 6px (_scale.scss:21, :119-121 at
// libadwaita 1.10.0); gnome-rows.md GN-83.12 (measured): 6 on either side alike, 6 from the
// groove, the same at text scale 2
const SLIDER_TICK_LENGTH: f32 = 6.0;

/// A tick mark's width.
// gnome-rows.md GN-43, GN-83.12 (measured): 1 x 6
const SLIDER_TICK_WIDTH: f32 = 1.0;

/// The progress bar's groove thickness.
// `progress_bar.track_height`: gnome.md 2.27
const PROGRESS_BAR_TRACK_HEIGHT: f32 = 8.0;

/// The progress bar's least length.
// `progress_bar.min_width`: gnome.md 1.32
const PROGRESS_BAR_MIN_WIDTH: f32 = 150.0;

/// The progress bar's corner radius, its groove's and its fill's.
// `progress_bar.track`, `progress_bar.fill` corners: gnome.md 1.31: 99px (_progress-bar.scss at
// libadwaita 1.10.0); gnome-rows.md GN-44 (measured): half the height, 4
const PROGRESS_BAR_CORNER_RADIUS: f32 = 99.0;

/// What the UI font's size is divided by for a progress bar's text.
// `progress_bar.label` size: gnome-rows.md GN-44 (measured): 9.167 pt where the font is 11, 11 /
// 1.2
const PROGRESS_LABEL_DIVISOR: f32 = 1.2;

/// The room between a progress bar and its text.
// `progress_bar.label_gap`: gnome-rows.md GN-91.10 (measured): the text's foot on the groove's top
const PROGRESS_LABEL_GAP: f32 = 0.0;

/// How far a separator's ends stay inside its container.
// `separator.inset`: gnome-rows.md GN-58 (measured): its full length, none
const SEPARATOR_INSET: f32 = 0.0;

/// The room beside a separator's line.
// `separator.margin`: gnome-rows.md GN-58 (measured): none
const SEPARATOR_MARGIN: f32 = 0.0;

/// The time of a busy bar's block there and back.
// `progress_bar.indeterminate_period_ms`: gnome.md E62; gnome-rows.md GN-84.17 (measured): about
// 130 px a second, 3.1 s (3100 ms) at a bar 240 wide
const PROGRESS_BAR_BUSY_PERIOD_MS: u32 = 3100;

/// The length of a busy bar's block, as a part of the groove's.
// `progress_bar.indeterminate_motion`: gnome.md E62; gnome-rows.md GN-44 (measured): 48 in 240
const PROGRESS_BAR_BUSY_LENGTH: f32 = 0.2;

/// The progress bar's outline width.
// `progress_bar.border.line_width`: platform-facts.md (§2.10): no border (an inset 1px shadow
// only under prefers-contrast: more)
const PROGRESS_BAR_BORDER_WIDTH: f32 = 0.0;

/// The progress bar's padding left and right.
// `progress_bar.border.padding.left`, `progress_bar.border.padding.right`: platform-facts.md
// (§2.10): Adwaita CSS 0; 0, the progress fills the trough (_scale.scss:12-17,
// _progress-bar.scss:6, :27-31)
const PROGRESS_BAR_PADDING_HORIZONTAL: f32 = 0.0;

/// The progress bar's padding above and below.
// `progress_bar.border.padding.top`, `progress_bar.border.padding.bottom`: gnome.md 2.27
const PROGRESS_BAR_PADDING_VERTICAL: f32 = 0.0;

/// The splitter's divider width.
// `splitter.divider_width`: gnome.md 2.28
const SPLITTER_DIVIDER_WIDTH: f32 = 1.0;

/// The width over which a press drags the splitter's divider.
// `splitter.grab_width`: gnome.md E35; gnome-rows.md GN-83.23 (measured): a press 5 before to 7
// after the 1 px divider drags it
const SPLITTER_GRAB_WIDTH: f32 = 13.0;

/// The spinner's diameter.
// `spinner.diameter`: gnome.md 2.29
const SPINNER_DIAMETER: f32 = 16.0;

/// The spinner's least diameter.
// `spinner.min_diameter`: gnome.md 1.34
const SPINNER_MIN_DIAMETER: f32 = 16.0;

/// The spinner's greatest diameter.
// `spinner.max_diameter`: gnome-rows.md GN-83.8 (measured): 64 centred in a box of 128
const SPINNER_MAX_DIAMETER: f32 = 64.0;

/// The spinner's stroke width.
// `spinner.stroke_width`: gnome.md E36; gnome-rows.md GN-83.8 (measured): 2 at 16
const SPINNER_STROKE_WIDTH: f32 = 2.0;

/// The time of one turn of the spinner's arc's trailing end.
// `spinner.period_ms`: gnome.md E61; gnome-rows.md GN-84.15 (measured): 306.8 degrees a second
const SPINNER_PERIOD_MS: f32 = 1170.0;

/// The spinner's arc's least and greatest length, in degrees.
// `spinner.arc_motion`: gnome.md E61; gnome-rows.md GN-84.15 (measured)
const SPINNER_ARC: [f32; 2] = [2.4, 103.5];

/// The times in which the spinner's arc grows, shrinks and rests.
// `spinner.arc_motion`: gnome.md E61; gnome-rows.md GN-84.15 (measured): about 400, 550 and 600 ms
const SPINNER_ARC_TIMES_MS: [u32; 3] = [400, 550, 600];

/// The menu panel's padding, on every side.
// `menu.panel` padding: gnome.md 3.4: _menus.scss:61-65 at libadwaita 1.10.0; gnome-rows.md GN-47
// (measured): 6
const MENU_PANEL_PADDING: f32 = 6.0;

/// The room above and below a menu's separator.
// `menu.separator` margin: gnome.md 3.4: _menus.scss:68-70 at libadwaita 1.10.0; gnome-rows.md
// GN-47 (measured): 6 px above and below
const MENU_SEPARATOR_MARGIN: f32 = 6.0;

/// A menu row's least height.
// `menu.row_height`: gnome.md 2.30, E39; gnome-rows.md GN-47 (measured): items 32 high, more where
// the text is larger
const MENU_ROW_HEIGHT: f32 = 32.0;

/// A menu item's corner radius.
// `menu.item` corners: gnome.md 1.26: $menu_radius 9px (_menus.scss:138, _common.scss:10 at
// libadwaita 1.10.0); gnome-rows.md GN-47 (measured)
const MENU_ITEM_CORNER_RADIUS: f32 = 9.0;

/// The gap between a menu item's icon and its text.
// `menu.icon_text_gap`: gnome.md 2.31, choice (a): border-spacing 6px (_menus.scss:225-227 at
// libadwaita 1.10.0)
const MENU_ICON_TEXT_GAP: f32 = 6.0;

/// The least gap between a menu item's label and its shortcut.
// `menu.shortcut_gap`: gnome-rows.md GN-83.2 (measured): 12 at every text scale
const MENU_SHORTCUT_GAP: f32 = 12.0;

/// The thickness of a menu's separator.
// `menu.separator` least size: gnome-rows.md GN-47 (measured): 1 px
const MENU_SEPARATOR_WIDTH: f32 = 1.0;

/// The alpha of the window text in a submenu's arrow.
// `menu.submenu_arrow` colour: gnome-rows.md GN-47 (measured): the text's colour at 0.3
const MENU_SUBMENU_ARROW_ALPHA: f32 = 0.3;

/// A menu item's padding left and right.
// `menu.border.padding.left`, `menu.border.padding.right`: platform-facts.md (§2.6): Adwaita CSS
// 12 ($menu_padding); 0
const MENU_ITEM_PADDING_HORIZONTAL: f32 = 12.0;

/// Where a check mark's square stands in a menu item, and the room a menu with
/// one adds before every label.
// `menu.check_column`: gnome-rows.md GN-47 (measured): the mark's path at 12.9 from the item's edge,
// 3.9 inside its square of 20 (GN-17), so the square at 9, and labels at 34 in place of 12
// (gnome.md E59), so 22 more
const MENU_CHECK_COLUMN: [f32; 2] = [9.0, 22.0];

/// A menu item's padding above and below.
// `menu.border.padding.top`, `menu.border.padding.bottom`: gnome.md 2.32
const MENU_ITEM_PADDING_VERTICAL: f32 = 0.0;

/// A tab's least width.
// `tab.min_width`: gnome.md 2.33: 30 + 12 + 12 (_notebook.scss:122-123 at libadwaita 1.10.0);
// gnome-rows.md GN-83.5 (measured): 54 for a tab labelled "i", at every text scale
const TAB_MIN_WIDTH: f32 = 54.0;

/// A tab's close button's diameter.
// `tab.close_button` size: gnome.md E19; gnome-rows.md GN-83.14 (measured): 24 x 24
const TAB_CLOSE_BUTTON_SIZE: f32 = 24.0;

/// A tab's close icon's size.
// `tab.close_icon` size: the sheet's `tabbar__rest` (gnome-rows.md GN-46, GN-83.14, measured):
// `window-close-symbolic` at 16, its drawing 8 x 8 in the middle
const TAB_CLOSE_ICON_SIZE: f32 = 16.0;

/// A tab's least height.
// `tab.min_height`: gnome-black-box.md GN-46 (the GNOME black-box row) and the section "Read again
// from the dumps" (a GtkNotebook's boxes, light, dark, high contrast and right to left at text
// scale 1, and at text scale 1.5): every tab 37 high, its label's box 30 high at both text scales,
// the text line centred in it; GN-79: at text scale 2 the label's line 36 and the tab 43, 3 + 36 +
// 4, so 37 is a floor, 3 + 30 + 4, the padding 3 / 4 at both
const TAB_MIN_HEIGHT: f32 = 37.0;

/// The room from the tab bar's ends to its first and last tab.
// `tab.bar` padding left and right: gnome-black-box.md GN-80: the first tab's box 8 from the bar's
// leading edge and, the tabs expanded, the last one's 8 from its trailing edge, both directions,
// light and dark: 4 of the bar's own and 4 of the tab's margin, which the model states as the
// bar's room (its `item_gap` is the space between the tabs' boxes, two margins). The 8 gives the
// pixels of 4 + 4 in every case GN-46, GN-77 and GN-80 read: the first tab's box 8 from the
// leading edge, the last one's end 8 from the trailing edge, the tabs 8 apart; nothing is drawn in
// a tab's margin (GN-46: the hover fill, the selected line and the hovered line each the tab's
// box's width); and with the scroll buttons no padding is laid at an end (GN-77's dumps: the first
// and the last tab shown 1 under the buttons, `TabLayout::GtkNotebook`)
const TAB_BAR_PADDING_HORIZONTAL: f32 = 8.0;

/// The hovered or pressed unselected tab's line along its bottom, as a part of the window text.
// `tab.indicator` HOVER, PRESSED: gnome-black-box.md GN-46 and GN-78: a 4 px line in the window
// text at 15 % (#0000061f / #ffffff26, translucent), over the hover fill; the pixels need the
// translucency (GN-78: #cfcfd1 over the hover fill where the same line is #dcdcdd over the window)
const TAB_HOVER_LINE_ALPHA: f32 = 0.15;

/// The tab bar's line under its tabs, as a part of the window text.
// `tab.bar` stroke, bottom side: gnome-black-box.md GN-46 and GN-78: the notebook's header draws a
// 1 px bottom border, #0000061f light, #ffffff26 dark (the window text at 15 %, translucent), on
// its last row, before the tabs
const TAB_BAR_LINE_ALPHA: f32 = 0.15;

/// The tab bar's line under its tabs and a hovered or pressed unselected
/// tab's line, as a part of the window text, under `Contrast::High`.
// `tab.bar` stroke, bottom side, and `tab.indicator` HOVER, PRESSED under high contrast:
// gnome-black-box.md GN-46's high-contrast dumps (`out/sheet/run{1,2}/{light,dark}_hc_t1/`,
// `notebook__rest.nodes.txt` and `notebook__tab2_hover.nodes.txt`, both runs alike): the header's
// 1 px bottom border and the hovered tab's 4 px line rgba(0,0,6,0.4) light, rgba(255,255,255,0.5)
// dark, the window text (rgba(0,0,6,0.8), #ffffff) at 50 %, where at normal contrast both are
// rgba(0,0,6,0.12) / rgba(255,255,255,0.15), the text at 15 %
const TAB_LINE_ALPHA_HIGH: f32 = 0.5;

/// The tab bar's line's width.
// `tab.bar` stroke, bottom side width: gnome-black-box.md GN-46 and GN-78: a 1 px border
const TAB_BAR_LINE_WIDTH: f32 = 1.0;

/// A scroll button's width at an end of an overflowing tab bar.
// `tab.scroll_button` width: gnome-black-box.md GN-77: one 32 x 37 arrow at each end, the bar's
// full height
const TAB_SCROLL_BUTTON_WIDTH: f32 = 32.0;

/// The scroll arrow's size.
// `tab.scroll_arrow` size: gnome-black-box.md GN-77: `pan-start-symbolic` and `pan-end-symbolic`
// in an image 16 high; inferred from that image's height and GN-51's 16 px symbolic icons, GN-77
// itself giving no icon size, only the arrow's ink of about 6 x 10
const TAB_SCROLL_ARROW_SIZE: f32 = 16.0;

/// The opacity of the arrow at the end of the strip.
// `tab.scroll_arrow` DISABLED: gnome-black-box.md GN-77: the arrow at the strip's end insensitive,
// its icon under an opacity 0.3, its button no fill
const TAB_SCROLL_ARROW_DISABLED_OPACITY: f32 = 0.3;

/// The gap between tabs.
// `tab.item_gap`: gnome-black-box.md, "Read again from the dumps" (GN-46): the tabs' boxes 8 apart
// (55 wide at 49, 77 at 112, 60 at 197), each tab's hover fill and selected line its own box's
// width, every case alike; platform-facts.md (§2.11)
const TAB_ITEM_GAP: f32 = 8.0;

/// A tab's padding left and right.
// `tab.border.padding.left`, `tab.border.padding.right`: platform-facts.md (§2.11): Adwaita CSS
// 12; 3; gnome-black-box.md, "Read again from the dumps" (GN-46): each label 12 from its tab's
// sides
const TAB_PADDING_HORIZONTAL: f32 = 12.0;

/// A tab's padding above its label.
// `tab.border.padding.top`: gnome-black-box.md, "Read again from the dumps" (GN-46): the label's
// box 3 below its tab's top
const TAB_PADDING_TOP: f32 = 3.0;

/// A tab's padding below its label.
// `tab.border.padding.bottom`: gnome-black-box.md, "Read again from the dumps" (GN-46): the label's
// box 4 above its tab's bottom, the selected tab's line (4 rows) under it
const TAB_PADDING_BOTTOM: f32 = 4.0;

/// The selected tab's indicator thickness.
// `tab.active_indicator_width`: gnome-black-box.md GN-46: a 4 px accent line at the bottom of the
// selected tab, its box's last 4 rows across its width
const TAB_INDICATOR_WIDTH: f32 = 4.0;

/// The side of the tab the indicator lies along.
// `tab.active_indicator_side`: gnome.md 2.37
const TAB_INDICATOR_SIDE: TabIndicatorSide = TabIndicatorSide::Bottom;

/// The gap between toolbar items.
// `toolbar.item_gap`: platform-facts.md (§2.13): Adwaita CSS .toolbar border-spacing 6
const TOOLBAR_ITEM_GAP: f32 = 6.0;

/// The toolbar's outline width.
// `toolbar.border.line_width`: platform-facts.md §2.13 border.line_width, border.shadow_enabled:
// .toolbar sets no border and casts no shadow (_toolbars.scss:1-110)
const TOOLBAR_BORDER_WIDTH: f32 = 0.0;

/// The toolbar's padding left and right.
// `toolbar.border.padding.left`, `toolbar.border.padding.right`: platform-facts.md (§2.13):
// Adwaita CSS .toolbar { padding: 6px }
const TOOLBAR_PADDING_HORIZONTAL: f32 = 6.0;

/// The toolbar's padding above and below.
// `toolbar.border.padding.top`, `toolbar.border.padding.bottom`: gnome-black-box.md GN-51 (the
// GNOME black-box row): a toolbar 46 high round its 34 high buttons, the first at 6 from its top
const TOOLBAR_PADDING_VERTICAL: f32 = 6.0;

/// The room round a toolbar button's content, on every side.
// `toolbar.button` padding: gnome-black-box.md GN-51, GN-13 and the section "Read again from the
// dumps": a toolbar's image button 34 x 34, flat, its content box 24 x 24 at 5 from each side, the
// 16 px icon centred in it, the first button at the toolbar's padding and the next 6 after it, no
// room outside the button
const TOOLBAR_BUTTON_PADDING: f32 = 5.0;

/// A toolbar button's least width and height.
// `toolbar.button` least size: gnome-black-box.md GN-51, GN-13: an image button 34 x 34, its
// content box 24 x 24 with a 16 px icon; a text button in a toolbar is not this part but a push
// button (`toolbar.text_button_as_push_button`)
const TOOLBAR_BUTTON_MIN_SIZE: f32 = 34.0;

/// A toolbar button's corner radius.
// `toolbar.button` corners: gnome-rows.md GN-91.4 (measured)
const TOOLBAR_BUTTON_CORNER_RADIUS: f32 = 9.0;

/// A toolbar separator's width and height.
// `toolbar.separator` size: gnome.md E18; gnome-rows.md GN-51 (measured): 1 x 34
const TOOLBAR_SEPARATOR_SIZE: [f32; 2] = [1.0, 34.0];

/// The menu bar's line under its titles.
// `menu_bar.bar` stroke: gnome-black-box.md GN-48 (the GNOME black-box row): 1 px
const MENU_BAR_LINE_WIDTH: f32 = 1.0;

/// A menu bar title's padding above and below its label.
// `menu_bar.item` padding: GN-48: the label's 18 px line at 4 from the title's top, the title 26
// high
const MENU_BAR_ITEM_PADDING_VERTICAL: f32 = 4.0;

/// A menu bar title's padding left and right of its label.
// `menu_bar.item` padding: GN-48: "File" at 8 from its title's left, the title 8 wider than it
// (41 for a label 25 wide)
const MENU_BAR_ITEM_PADDING_HORIZONTAL: f32 = 8.0;

/// The corner radius of a menu bar's title.
// `menu_bar.item` corners: gnome-rows.md GN-91.6 (measured)
const MENU_BAR_ITEM_CORNER_RADIUS: f32 = 9.0;

/// The gap between menu bar titles.
// `menu_bar.item_gap`: GN-48: each title starts where the one before it ends (40 + 41 = 81)
const MENU_BAR_ITEM_GAP: f32 = 0.0;

/// The status bar's padding left and right.
// `status_bar.border.padding.left`, `status_bar.border.padding.right`: platform-facts.md (§2.14):
// Adwaita CSS statusbar { padding: 6px 10px }
const STATUS_BAR_PADDING_HORIZONTAL: f32 = 10.0;

/// The status bar's padding above and below.
// `status_bar.border.padding.top`, `status_bar.border.padding.bottom`: gnome-black-box.md GN-52 (the
// GNOME black-box row) and the section "Read again from the dumps": a status bar 30 high, its
// 18 px text line at 6 from its top and 10 from its left
const STATUS_BAR_PADDING_VERTICAL: f32 = 6.0;

/// The space between a status bar's items.
// `status_bar.item_gap`: gnome-black-box.md GN-76: the status bar's inner box's spacing 4, the
// gap between its items, light and dark, both directions (spacing 0 gives 0 and 20 gives 20: the
// stylesheet adds none)
const STATUS_BAR_ITEM_GAP: f32 = 4.0;

/// The sidebar's padding above.
// `sidebar.border.padding.top`: platform-facts.md (§2.12): 6 top / 4 bottom, `padding-top:
// $menu_margin; padding-bottom: $menu_margin - 2px`, the last row's 2px bottom margin making up
// the difference (_sidebars.scss:149-150, :193)
const SIDEBAR_PADDING_TOP: f32 = 6.0;

/// The sidebar's padding left and right.
// `sidebar.border.padding.left`, `sidebar.border.padding.right`: platform-facts.md (§2.12): 6,
// `.navigation-sidebar > row { margin: 0 $menu_margin 2px }`, $menu_margin = 6; the list itself
// has no side padding (libadwaita 1.10.0 _sidebars.scss:189-193, _common.scss:11)
const SIDEBAR_PADDING_HORIZONTAL: f32 = 6.0;

/// The sidebar's padding below.
// `sidebar.border.padding.bottom`: gnome.md 2.40
const SIDEBAR_PADDING_BOTTOM: f32 = 4.0;

/// The line at the sidebar's edge to the content.
// `sidebar.border.line_width`: gnome.md 3.22: `box-shadow: inset -1px 0` (_sidebars.scss:21-39 at
// libadwaita 1.10.0)
const SIDEBAR_BORDER_WIDTH: f32 = 1.0;

/// A sidebar item's least height.
// `sidebar.item` least size: gnome.md E20; gnome-rows.md GN-50 (measured): AdwSidebar's 42. Its
// items are the rows of a list of the class `.navigation-sidebar` (the widgets' classes in the
// sheet's `adw_sidebar__rest`), so the class's fills, corners, inset and gap are AdwSidebar's own;
// that case draws them so: 9 round, 6 from the sides, 2 apart, the selected one at fg 10 %. Only
// the height differs from a plain list's of the class, 36 (gnome.md 3.6).
const SIDEBAR_ITEM_MIN_HEIGHT: f32 = 42.0;

/// A sidebar item's corner radius.
// `sidebar.item` corners: gnome-rows.md GN-50 (measured): 9
const SIDEBAR_ITEM_CORNER_RADIUS: f32 = 9.0;

/// The space between two items of the sidebar.
// `sidebar.item_gap`: gnome.md E20; gnome-rows.md GN-50 (measured): 2
const SIDEBAR_ITEM_GAP: f32 = 2.0;

/// A sidebar item's icon from the item's edge, and the item's side padding.
// `sidebar.icon_inset`: gnome.md E20; gnome-rows.md GN-83.11 (measured): 14, no larger at text
// scale 2
const SIDEBAR_ICON_INSET: f32 = 14.0;

/// The space between a sidebar item's icon and its label.
// `sidebar.icon_text_gap`: gnome.md E20; gnome-rows.md GN-83.11 (measured): 12, no larger at text
// scale 2
const SIDEBAR_ICON_TEXT_GAP: f32 = 12.0;

/// The sidebar's width as a part of the window's.
// `sidebar.width`: measured/gnome.md R10; gnome-rows.md GN-83.10 (measured):
// `sidebar-width-fraction` 0.25 of `AdwNavigationSplitView` and `AdwOverlaySplitView`
const SIDEBAR_WIDTH_FRACTION: f32 = 0.25;

/// The sidebar's least and greatest width, each larger with the text.
// `sidebar.width`: measured/gnome.md R10; gnome-rows.md GN-83.10 (measured): 180 and 280 sp
const SIDEBAR_WIDTH_LIMITS: [f32; 2] = [180.0, 280.0];

/// The popover's arrow's width at the panel and its height.
// `popover.arrow` size: gnome.md E54; GN-85's test `popover` (measured): a right-angled triangle
// 24 wide at the panel, 12 high
const POPOVER_ARROW_SIZE: [f32; 2] = [24.0, 12.0];

/// The popover's padding left and right.
// `popover.border.padding.left`, `popover.border.padding.right`: platform-facts.md (§2.16):
// Adwaita CSS popover > contents { padding: 8px }
const POPOVER_PADDING_HORIZONTAL: f32 = 8.0;

/// The popover's padding above and below.
// `popover.border.padding.top`, `popover.border.padding.bottom`: gnome.md 2.41
const POPOVER_PADDING_VERTICAL: f32 = 8.0;

/// The switch's track width.
// `switch.track_width`: gnome.md 2.42
const SWITCH_TRACK_WIDTH: f32 = 46.0;

/// The switch's track height.
// `switch.track_height`: gnome.md 2.42
const SWITCH_TRACK_HEIGHT: f32 = 26.0;

/// The switch's track corner radius.
// `switch.track_radius`: gnome.md 2.42
const SWITCH_TRACK_RADIUS: f32 = 14.0;

/// The switch's thumb diameter, on and off (0.7.2:
/// `switch.unchecked_thumb_diameter` is `thumb_diameter` where unstated).
// `switch.thumb_diameter`: gnome.md 2.42
const SWITCH_THUMB_DIAMETER: f32 = 20.0;

/// The least gap between a switch row's title and its switch, which the
/// title's expanding box widens to the row's free width.
// `switch.label_gap`: the header box's `border-spacing: 6px` (_lists.scss:132), between the
// title box, `hexpand` True (adw-action-row.ui:40-43), and the suffixes box, the switch's
// (adw-action-row.ui:91-94; adw-switch-row.c:161), at libadwaita 1.10.0
const SWITCH_LABEL_GAP: f32 = 6.0;

/// The dialog's least width.
// `dialog.min_width`: gnome.md 2.43 (adw-alert-dialog.c:175-178 at libadwaita 1.10.0);
// gnome-rows.md GN-56 (measured)
const DIALOG_MIN_WIDTH: f32 = 300.0;

/// The dialog's greatest width at text scale 1, with which it grows up to
/// [`DIALOG_MAX_WIDTH_LIMIT`].
// `dialog.max_width`: gnome.md 2.43, E40: 372 sp; gnome-rows.md GN-83.4 (measured): 372, 558 at
// text scale 1.5
const DIALOG_MAX_WIDTH: f32 = 372.0;

/// The width no text scale takes the dialog's greatest width over.
// gnome-rows.md GN-83.4 (measured): 600 at text scale 2, not 744
const DIALOG_MAX_WIDTH_LIMIT: f32 = 600.0;

/// The space between a dialog's title and the button beside it.
// `dialog.title_close_gap`: gnome-rows.md GN-83.13 (measured): the title stays 6 clear of the end
// widgets
const DIALOG_TITLE_CLOSE_GAP: f32 = 6.0;

/// The width of the line above a dialog's buttons.
// `dialog.area_line`: gnome-rows.md GN-92.11 (measured): 1
const DIALOG_AREA_LINE_WIDTH: f32 = 1.0;

/// How far above that line its shade runs out.
// `dialog.area_line_shade`: gnome-rows.md GN-92.11 (measured): 4
const DIALOG_AREA_LINE_SHADE: f32 = 4.0;

/// The part of its size a dialog enters from and leaves to.
// `dialog.entrance_scale`: fits.md T1, T2 (fitted to gnome-rows.md GN-84.4's frames): 0.8
const DIALOG_ENTRANCE_SCALE: f32 = 0.8;

/// The spring a dialog enters on.
// `dialog.entrance_transition`: fits.md T2 (fitted to gnome-rows.md GN-84.4's frames, within 0.0011
// of the scale): mass 1, stiffness 505, damping 28, over after 333 ms; no delay, 0: its start is
// the first frame after the call
const DIALOG_ENTRANCE_TRANSITION: Transition = Transition {
    duration_ms: 333,
    delay_ms: 0,
    timing: Timing::Spring {
        mass: 1.0,
        stiffness: 505.0,
        damping: 28.0,
    },
};

/// How a dialog leaves: on [`DIALOG_ENTRANCE_TRANSITION`]'s spring, gone as
/// it first reaches its end.
// `dialog.exit_transition`: gnome-rows.md GN-84.4 (measured): gone at 133.1 ms, its opacity at 16.5
// to 116.5 ms (0.9373, 0.7922, 0.6235, 0.4392, 0.2745, 0.149, 0.0471) one less the entrance's at the
// same place of its run to 0.012
const DIALOG_EXIT_TRANSITION: Transition = Transition {
    duration_ms: 133,
    ..DIALOG_ENTRANCE_TRANSITION
};

/// A response's height in a dialog.
// `dialog.button` least height: gnome.md E17; gnome-rows.md GN-56 (measured): 44
const DIALOG_RESPONSE_HEIGHT: f32 = 44.0;

/// A response's corner radius in a dialog.
// `dialog.button` corners: gnome.md E17; gnome-rows.md GN-56 (measured): 12
const DIALOG_RESPONSE_CORNER_RADIUS: f32 = 12.0;

/// The gap between the dialog's buttons.
// `dialog.button_gap`: gnome.md 2.45
const DIALOG_BUTTON_GAP: f32 = 12.0;

/// The order of the dialog's buttons.
// `dialog.button_order`: gnome.md 2.47
const DIALOG_BUTTON_ORDER: DialogButtonOrder = DialogButtonOrder::PrimaryRight;

/// The dialog's entrance.
// `dialog.entrance`: platform-facts.md (§2.22): the floating AdwDialog fades in while scaling 0.8
// → 1 (adw-floating-sheet.c:22, :34-35, :220-226)
const DIALOG_ENTRANCE: DialogEntranceStyle = DialogEntranceStyle::ScaleFade;

/// The dialog's padding above its title.
// `dialog.border.padding.top`: gnome.md 2.48; gnome-rows.md GN-92.18 (measured): 32
const DIALOG_PADDING_TOP: f32 = 32.0;

/// The space between the dialog's title and its text.
// `dialog.header_padding` below: gnome-rows.md GN-92.18 (measured): 10
const DIALOG_TITLE_BODY_GAP: f32 = 10.0;

/// The dialog's padding between its text and the buttons' area.
// `dialog.panel` padding below: gnome-rows.md GN-92.18 (measured): 9
const DIALOG_BODY_PADDING_BOTTOM: f32 = 9.0;

/// The padding of the buttons' area above them.
// `dialog.footer_padding` above: gnome-rows.md GN-92.18 (measured); platform-facts.md (§2.22): 12
const DIALOG_FOOTER_PADDING_TOP: f32 = 12.0;

/// The dialog's padding left and right.
// `dialog.border.padding.left`, `dialog.border.padding.right`: platform-facts.md (§2.22): 24; 32
// top / 24 bottom
const DIALOG_PADDING_HORIZONTAL: f32 = 24.0;

/// The dialog's padding below its buttons.
// `dialog.border.padding.bottom`: gnome.md 2.48; gnome-rows.md GN-92.18 (measured): 24
const DIALOG_PADDING_BOTTOM: f32 = 24.0;

/// The dialog's corner radius.
// `dialog.border.corner_radius`: gnome.md 2.48
const DIALOG_CORNER_RADIUS: f32 = 18.0;

/// The dialog title's weight.
// `dialog.title_font.weight`: the alert dialog's heading is .title-2 (libadwaita 1.10.0
// adw-alert-dialog.ui:46), { font-weight: 800 } (_labels.scss:40-43)
const DIALOG_TITLE_WEIGHT: u16 = 800;

/// How far a dialog moves as it opens.
// `dialog.entrance_distance`: measured/gnome.md O3; gnome-rows.md GN-84.4 (measured): it grows
// about its centre
const DIALOG_ENTRANCE_DISTANCE: f32 = 0.0;

/// The line height of a dialog's body, a multiple of its size.
// `dialog.body` line height: gnome-rows.md GN-91.2 (measured): 20.533 at 11 pt, 30.8 and 41.067 at
// text scale 1.5 and 2
const DIALOG_BODY_LINE_HEIGHT: f32 = 1.4;

/// The window title's weight.
// `window.title_bar_font.weight`: gnome.md 2.49
const WINDOW_TITLE_WEIGHT: u16 = 700;

/// The title bar's least height.
// `window.title_bar` least size: gnome-rows.md GN-20 (measured): the header bar 46 high, its
// buttons 34 at 6 from its edges
const HEADER_BAR_HEIGHT: f32 = 46.0;

/// A caption button's diameter.
// `window.caption_button` size: gnome.md E15; gnome-rows.md GN-19, GN-65 (measured): a 24 px circle
const CAPTION_BUTTON_SIZE: f32 = 24.0;

/// The room round a caption button, on every side.
// gnome.md E15: the circle of 24 in a 34 x 34 box: (34 - 24) / 2 = 5
const CAPTION_BUTTON_MARGIN: f32 = 5.0;

/// A caption button's icon's size.
// `window.caption_icon` size: the sheet's `header_window__rest` (gnome-rows.md GN-19, GN-84.9,
// measured): `window-close-symbolic` at 16, its drawing 8 x 8 in the middle
const CAPTION_ICON_SIZE: f32 = 16.0;

/// The combo box's least width.
// `combo_box.min_width`: gnome.md 2.50
const COMBO_BOX_MIN_WIDTH: f32 = 36.0;

/// The combo box's least height.
// `combo_box.min_height`: gnome.md 2.51
const COMBO_BOX_MIN_HEIGHT: f32 = 34.0;

/// The combo box's arrow size.
// `combo_box.arrow_icon_size`: gnome.md 2.51
const COMBO_BOX_ARROW_SIZE: f32 = 16.0;

/// The width of an editable combo box's arrow, a button beside its entry.
// `combo_box.edit_arrow_button` size: gnome-rows.md GN-92.28 (measured): 36 of the box's 203
const COMBO_BOX_EDIT_ARROW_WIDTH: f32 = 36.0;

/// The combo box's outline width.
// `combo_box.border.line_width`: platform-facts.md §2.24 border.line_width: 0 at rest, the
// button's (§2.3); the inset 1px line only under prefers-contrast: more (_buttons.scss:28-33)
const COMBO_BOX_BORDER_WIDTH: f32 = 0.0;

/// The combo box's padding left and right.
// `combo_box.border.padding.left`, `combo_box.border.padding.right`: platform-facts.md (§2.24):
// Adwaita CSS base button rule, as the dropdown's button has a box child: 10; 5
const COMBO_BOX_PADDING_HORIZONTAL: f32 = 10.0;

/// The combo box's padding above and below.
// `combo_box.border.padding.top`, `combo_box.border.padding.bottom`: gnome.md 2.51
const COMBO_BOX_PADDING_VERTICAL: f32 = 5.0;

/// The greatest height of the combo box's list, its padding counted.
// `combo_box.list` greatest height: gnome-rows.md GN-83.6 (measured): 400 at text scale 1, 1.5 and
// 2, of which 10.8, 8.6 and 7.2 rows of 36, 45 and 54 show: 388, and the padding of 12
const COMBO_BOX_LIST_MAX_HEIGHT: f32 = 400.0;

/// A row of the combo box's list's least height.
// `combo_box.item` least size: gnome-rows.md GN-28, GN-83.6 (measured): 36
const COMBO_BOX_ROW_HEIGHT: f32 = 36.0;

/// A row of the combo box's list's corner radius.
// `combo_box.item` corners: gnome-rows.md GN-83.6 (measured): 9
const COMBO_BOX_ROW_CORNER_RADIUS: f32 = 9.0;

/// The room round the text of a row of the combo box's list.
// `combo_box.row_padding`: gnome-rows.md GN-83.6 (measured): the text at 12 and 9 in the row at text
// scale 1 and 1.5, the rows 36 and 45 high round lines of 18 and 27
const COMBO_BOX_ROW_PADDING: Edges = Edges::symmetric(9.0, 12.0);

/// A segment's height.
// `segmented_control.segment_height`: platform-facts.md (§2.25): AdwToggleGroup's
// `toggle { min-height: calc(34px - var(---group-padding) * 2) }`, `---group-padding: 3px`, 28
// (_toggle-group.scss:10, :32 at libadwaita a5030fc)
const SEGMENT_HEIGHT: f32 = 28.0;

/// The padding of the segmented control's track around its segments.
// `segmented_control.track(NONE).padding`: platform-facts.md (§2.25): AdwToggleGroup's
// `---group-padding: 3px`, `padding: var(---group-padding)`, its toggles 34 − 2 × 3 = 28 tall
// (_toggle-group.scss:10, :14, :32)
const SEGMENT_GROUP_PADDING: f32 = 3.0;

/// The separator between segments.
// `segmented_control.separator_width`: AdwToggleGroup's `> separator` (_toggle-group.scss:141-159
// at libadwaita 1.10.0) is a GtkSeparator, `min-width: 1px; min-height: 1px` (_misc.scss:21-24)
const SEGMENT_SEPARATOR_WIDTH: f32 = 1.0;

/// The height of the separator between segments.
// `segmented_control.separator` size: gnome.md E7; gnome-rows.md GN-83.7 (measured): 1 x 22, 3
// inside the toggles' 28
const SEGMENT_SEPARATOR_HEIGHT: f32 = 22.0;

/// The space between two segments, which the separator stands in.
// `segmented_control.segment_gap`: gnome.md E7; gnome-rows.md GN-83.7 (measured): 3, the separator 1
// px from each toggle
const SEGMENT_GAP: f32 = 3.0;

/// A segment's padding left and right.
// `segmented_control.border.padding.left`, `segmented_control.border.padding.right`:
// platform-facts.md (§2.25): AdwToggleGroup text toggle, Adwaita CSS 11 − 3 = 8; 0 (no rule pads a
// toggle vertically)
const SEGMENT_PADDING_HORIZONTAL: f32 = 8.0;

/// A segment's padding above and below.
// `segmented_control.border.padding.top`, `segmented_control.border.padding.bottom`: gnome.md 2.52
const SEGMENT_PADDING_VERTICAL: f32 = 0.0;

/// The card's corner radius.
// `card.border.corner_radius`: gnome.md 2.53
const CARD_CORNER_RADIUS: f32 = 12.0;

/// The expander header's least height.
// `expander.header_height`: gnome.md 2.54: min-height 50px and the row's padding 2 + 2
// (_lists.scss:133, :16-17 at libadwaita 1.10.0)
const EXPANDER_HEADER_HEIGHT: f32 = 54.0;

/// The expander's arrow size.
// `expander.arrow_icon_size`: gnome.md 2.55
const EXPANDER_ARROW_SIZE: f32 = 16.0;

/// The group box's line.
// `group_box.container` stroke: gnome-rows.md GN-60 (measured): GtkFrame, 1 px fg 15 %
const GROUP_BOX_BORDER_WIDTH: f32 = 1.0;

/// The group box's corner radius.
// `group_box.container` corners: gnome-rows.md GN-60 (measured): 12
const GROUP_BOX_CORNER_RADIUS: f32 = 12.0;

/// The group box's title, and a label in it, from the line's inner edge.
// gnome-rows.md GN-60, GN-91.18, GN-92.13 (measured): the label at 5, the line 1 of them: 4 inside
// it, a label's foot too, and its top where no title stands over it
const GROUP_BOX_TITLE_INSET: f32 = 4.0;

/// The room round the group box's title, below it to the content.
// `group_box.title_padding`: gnome-rows.md GN-60, GN-91.18 (measured): the title 4 and 4 inside the
// line, a label in the frame 8 below it
const GROUP_BOX_TITLE_PADDING: Edges = Edges::new(
    GROUP_BOX_TITLE_INSET,
    GROUP_BOX_TITLE_INSET,
    8.0,
    GROUP_BOX_TITLE_INSET,
);

/// A message's least height.
// `message.container` least size: gnome.md E67; gnome-rows.md GN-60 (measured): AdwBanner 46
const MESSAGE_MIN_HEIGHT: f32 = 46.0;

/// A message's padding, on every side.
// `message.container` padding: gnome-rows.md GN-91.14 (measured): 6 round the banner's content
const MESSAGE_PADDING: f32 = 6.0;

/// A badge's least height.
// `badge.container` least size, corners: gnome.md E67; gnome-rows.md GN-60 (measured): 14 x 13,
// radius 6.5
const BADGE_MIN_HEIGHT: f32 = 13.0;

/// A badge's padding left and right.
// `badge.container` padding: the sheet's `view_switcher_badge__rest` (gnome-rows.md GN-60,
// measured): one digit, 5.7 wide, at 4 in a badge 14 wide
const BADGE_PADDING_HORIZONTAL: f32 = 4.0;

/// A badge's font size, as a part of the UI font's.
// `badge.label` size: gnome.md E67; gnome-rows.md GN-60 (measured): 6.6 pt of 11
const BADGE_FONT_FACTOR: f32 = 0.6;

/// The width of a calendar's frame.
// `calendar.container` stroke: gnome.md E31; gnome-rows.md GN-61 (measured): 1
const CALENDAR_FRAME_WIDTH: f32 = 1.0;

/// The least box of a calendar's day, read at text scale 1.
// `calendar.day` size: gnome.md E31; gnome-rows.md GN-61 (measured): the chosen day's fill 37 x 24;
// GN-83.15: today's line 37 wide
const CALENDAR_DAY_SIZE: [Option<f32>; 2] = [Some(37.0), Some(24.0)];

/// A calendar's day's corner radius.
// `calendar.day` corners: gnome.md E31; gnome-rows.md GN-61 (measured): 9
const CALENDAR_DAY_CORNER_RADIUS: f32 = 9.0;

/// The width of the line under today.
// `calendar.day` of today, stroke: gnome-rows.md GN-83.15 (measured): 2 at the cell's bottom
const CALENDAR_TODAY_LINE_WIDTH: f32 = 2.0;

/// The opacity of another month's days.
// `calendar.day_label` of another month: gnome.md E31; gnome-rows.md GN-61 (measured): fg 30 %,
// #0000063d
const CALENDAR_OTHER_MONTH_OPACITY: f32 = 0.3;

/// The check's line, in its square of one by one.
// `marks.check`: fits.md M1, with round corners (fitted to gnome-rows.md GN-17's and GN-41's
// pictures): square 20, the box
const CHECK_MARK_LINE: [[f32; 2]; 3] = [[0.25, 0.501], [0.451, 0.699], [0.75, 0.301]];

/// The bar of a half-checked box, in its square of one by one.
// `marks.mixed`: fits.md M2 (fitted): square 20, the box
const MIXED_MARK_BOX: [[f32; 4]; 1] = [[0.201, 0.4, 0.597, 0.2]];

/// The corners of a half-checked box's bar.
// `marks.mixed` corner radius: fits.md M2: half the bar's height
const MIXED_MARK_CORNER_RADIUS: f32 = 0.1;

/// The arrow's line, pointing down, in its square of one by one.
// `marks.arrow`: fits.md M3, with round corners (fitted to the arrow of an AdwExpanderRow,
// gnome-rows.md GN-18): square 16
const ARROW_MARK_LINE: [[f32; 2]; 3] = [[0.188, 0.376], [0.5, 0.687], [0.811, 0.376]];

/// The line of a drop-down's arrow, narrower than [`ARROW_MARK_LINE`].
// `combo_box.chevron_shape`: fits.md M4, with round corners, fitted to GtkExpander's arrow; the
// sheet's `dropdown__rest` and `gtk_expander__expanded` (gnome-rows.md GN-18, measured) draw the
// one path, 10.2 x 6.2 in 16 x 16
const BUTTON_ARROW_MARK_LINE: [[f32; 2]; 3] = [[0.251, 0.376], [0.5, 0.625], [0.749, 0.376]];

/// The stroke of an arrow.
// fits.md M3, M4: 2 in a square of 16
const ARROW_STROKE_WIDTH: f32 = 2.0;

/// The side of the header the expander's arrow is on.
// `expander.arrow_side`: platform-facts.md (§2.27): AdwExpanderRow, the arrow at the row's end, 3 +
// 6 from the content before it, the nested list unindented, the whole a boxed-list card
const EXPANDER_ARROW_SIDE: ArrowSide = ArrowSide::Trailing;

/// The gap between the expander's arrow and its title.
// `expander.arrow_gap`: gnome.md 2.55
const EXPANDER_ARROW_GAP: f32 = 9.0;

/// The indent of the expander's content.
// `expander.content_indent`: gnome.md 2.55
const EXPANDER_CONTENT_INDENT: f32 = 0.0;

/// Whether an expander draws its frame.
// `expander.frame_enabled`: gnome.md 2.55
const EXPANDER_FRAME_ENABLED: bool = true;

/// How much further in each level of a tree stands, the width of the arrow's
/// box and the gap after it, the same at every text scale.
// `tree.indent`, `tree.arrow_button` width, `tree.arrow_gap`: gnome-rows.md GN-95.1 (measured)
const TREE_INDENT: f32 = 20.0;
const TREE_ARROW_WIDTH: f32 = 16.0;
const TREE_ARROW_GAP: f32 = 4.0;

/// A tree's arrow in its square of 16, pointing down: the drop-down's line
/// ([`BUTTON_ARROW_MARK_LINE`]), 1 lower.
// `tree.arrow`, `tree.arrow_shape`: gnome-rows.md GN-95.3 (measured): open 10.2 x 6.2, 2.9 from
// the left of the box of 16 x 18 and 6.9 from its top, closed 6.2 x 10.1 at 5.9 and 3.9, each 1
// off the square's middle to where it points; the path of fits.md M4, (0.251, 0.376), (0.5, 0.625),
// (0.749, 0.376), as large, 1 / 16 lower: 0.4385 = 0.376 + 1 / 16, 0.6875 = 0.625 + 1 / 16
const TREE_ARROW_SIZE: f32 = 16.0;
const TREE_ARROW_MARK_LINE: [[f32; 2]; 3] = [[0.251, 0.4385], [0.5, 0.6875], [0.749, 0.4385]];

/// The expander's corner radius.
// `expander.border.corner_radius`: platform-facts.md §2.27 border.corner_radius: $card_radius 12 at
// the boxed list's outer corners, 0 between rows (_lists.scss:533-553, _common.scss:9); one radius
// carries a lone collapsed row, which is first and last
const EXPANDER_CORNER_RADIUS: f32 = 12.0;

/// The expander header's padding left and right.
// `expander.border.padding.left`, `expander.border.padding.right`: platform-facts.md (§2.27):
// AdwExpanderRow header, Adwaita CSS row 2 + header margin 12 = 14; row 2 + title margin 6 = 8
const EXPANDER_PADDING_HORIZONTAL: f32 = 14.0;

/// The expander header's padding above and below.
// `expander.border.padding.top`, `expander.border.padding.bottom`: gnome.md 2.55
const EXPANDER_PADDING_VERTICAL: f32 = 8.0;

/// The state precedence of a part with rules for pressed and hover but none
/// for disabled: pressed over hover.
const PRESSED_HOVER: &[&[WidgetState]] = &[&[WidgetState::PRESSED, WidgetState::HOVER]];

/// The font DPI a point size converts at: 0.7.2's on every desktop but
/// macOS (`ResolutionContext::from_system`, `src/resolve/context.rs`; spec
/// §4, `Typography::font_dpi`).
// `typography.font_dpi`: gnome-rows.md GN-7 (measured): body 14.667 px, 11 pt at 96 dpi
const FONT_DPI: f32 = 96.0;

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

/// An outer shadow `down` below its part, `blur` and `spread` wide, of
/// `rgba` ([`srgb8`]).
const fn shadow(down: f32, blur: f32, spread: f32, rgba: u32) -> ShadowLayer {
    ShadowLayer {
        offset_x: 0.0,
        offset_y: down,
        blur,
        spread,
        color: srgb8(rgba),
        inset: false,
    }
}

/// `c` at `alpha`, held in 8 bits, as 0.7.2 holds every colour
/// (`Rgba::from_f32`: each channel clamped, times 255, rounded).
fn translucent(c: Color, alpha: f32) -> Color {
    let [r, g, b, a] = c.with_alpha(alpha).to_srgb8();
    Color::from_srgb8(r, g, b, a)
}

/// `c` with its alpha multiplied by `alpha`, held in 8 bits as
/// [`translucent`] holds it: libadwaita's `color-mix(in srgb, currentColor
/// <alpha>, transparent)` of the text `c`, a toolbar button's layer
/// (platform-facts.md (§2.13): #0000060e, #00000621, #00000614 light,
/// #ffffff12, #ffffff29, #ffffff1a dark).
fn layer_of(c: Color, alpha: f32) -> Color {
    let [r, g, b, a] = c.mul_alpha(alpha).to_srgb8();
    Color::from_srgb8(r, g, b, a)
}

/// libadwaita's `.caption`: 82 % of the base font, platform-facts.md
/// (§1.4.1), the size of `typography.caption`.
// gnome.md 1.12: 9.02 pt of 11 (libadwaita 1.10.0 _labels.scss:71)
const CAPTION_FACTOR: f32 = 0.82;

/// libadwaita's `.title-2`: 136 % of the base font, platform-facts.md
/// (§1.4.1), the size of `typography.title1` and of the dialog's title.
// gnome.md 1.12: 14.96 pt of 11, `136%`: 1.36 (libadwaita 1.10.0 _labels.scss:42; adw-alert-dialog.ui:46)
const TITLE_2_FACTOR: f32 = 1.36;

/// libadwaita's `.title-1`: 181 % of the base font, platform-facts.md
/// (§1.4.1), the size of `typography.display`.
// gnome.md 1.12: 19.91 pt of 11, `181%`: 1.81 (libadwaita 1.10.0 _labels.scss:37)
const TITLE_1_FACTOR: f32 = 1.81;

/// `size` times `factor`, in `size`'s unit.
fn scaled(size: FontSize, factor: f32) -> FontSize {
    match size {
        FontSize::Pt(v) => FontSize::Pt(v * factor),
        FontSize::Px(v) => FontSize::Px(v * factor),
    }
}

/// Lays the system's accent `accent` over the scheme's colours `c` for
/// `scheme` (spec §8, "The GNOME part", *Derived by the `adwaita`
/// builder*; 0.7.2's `gnome::apply_gnome_accent`): it is the accent's fill,
/// the tint of the selected rows and of the selected text ([`roles`]), the
/// tab's active indicator and the info status's fill, and its standalone
/// colour for `scheme` ([`standalone`]) is an expanded row's arrow's, a
/// link's ([`lay_link_over`]) and, at [`FOCUS_RING_ALPHA`] or
/// [`FOCUS_RING_ALPHA_HIGH`] ([`roles`]), the focus ring's, which the focused
/// text field's outline takes too.
fn lay_accent_over(c: &mut SchemeColors, accent: Color, scheme: Scheme) {
    c.accent = accent;
    c.accent_standalone = standalone(accent, scheme);
    lay_link_over(c, standalone_unclamped(accent, scheme));
}

/// Lays the link colour `link`, whose channels may lie outside `0..=1`, over
/// the scheme's colours `c`, with the hovered link's ([`link_hovered`]) and
/// the visited one's, `link` under [`LINK_VISITED_TEXT_SHARE`] of the text,
/// each derived before the channels are clamped and held in 8 bits.
fn lay_link_over(c: &mut SchemeColors, link: Color) {
    let visited = link.mix_srgb(c.window_foreground, LINK_VISITED_TEXT_SHARE);
    c.link = layer_of(link, 1.0);
    c.link_hover = layer_of(link_hovered(link), 1.0);
    c.link_visited = layer_of(visited, 1.0);
}

/// `link` with its HSL saturation and lightness each times
/// [`LINK_HOVER_FACTOR`], the lightness at most white's. The channels of
/// `link` may lie outside `0..=1` and its saturation above 1: GNOME's blue
/// gives the measured #006adb and #ccedff only so, from its rounded
/// standalone colour neither.
fn link_hovered(link: Color) -> Color {
    let greatest = link.r.max(link.g).max(link.b);
    let least = link.r.min(link.g).min(link.b);
    let lightness = (greatest + least) / 2.0;
    let hovered = (lightness * LINK_HOVER_FACTOR).min(1.0);
    // HSL's chroma at a lightness for a saturation of 1.
    let reach = |lightness: f32| 1.0 - (2.0 * lightness - 1.0).abs();
    let scale = if reach(lightness) == 0.0 {
        0.0
    } else {
        LINK_HOVER_FACTOR * reach(hovered) / reach(lightness)
    };
    let channel = |x: f32| hovered + (x - lightness) * scale;
    Color::new(channel(link.r), channel(link.g), channel(link.b), link.a)
}

/// libadwaita's standalone colour of `c` for `scheme` ([`adw_standalone`]),
/// opaque, clamped and held in 8 bits as 0.7.2 holds it.
fn standalone(c: Color, scheme: Scheme) -> Color {
    layer_of(standalone_unclamped(c, scheme), 1.0)
}

/// [`standalone`] as the kernel gives it: its channels neither clamped nor
/// held in 8 bits.
fn standalone_unclamped(c: Color, scheme: Scheme) -> Color {
    let [r, g, b, _] = adw_standalone([c.r, c.g, c.b, c.a], scheme);
    Color::new(r, g, b, 1.0)
}

/// Derives the colours of `c` that are its window text or a layer of it: the
/// pressed rows', the hovered tab's and side bar row's, the unchecked box's
/// and the separator's line (`frame`), the menu's separator, the splitter's
/// and the segmented control's line (`splitter_line`) at the contrast's
/// border opacity, and the selected segment's text. The tables state what it
/// gives for their own text at normal contrast.
fn lay_text_layers_over(c: &mut SchemeColors) {
    let text = c.window_foreground;
    let line = layer_of(text, c.contrast.border);
    c.view_active = layer_of(text, CARD_PRESSED_ALPHA);
    c.active_layer = layer_of(text, TOOLBAR_BUTTON_PRESSED_ALPHA);
    c.hover_layer = layer_of(text, TOOLBAR_BUTTON_HOVER_ALPHA);
    c.frame = line;
    c.menu_separator = line;
    c.splitter_line = line;
    c.segment_selected_foreground = text;
}

/// Lays the palette `p` over the scheme's colours `c` for `scheme`: each
/// slot whose libadwaita colour has its name replaces that colour, the
/// layers of the text are derived again from the palette's
/// ([`lay_text_layers_over`]) where no slot states them, the accent is laid
/// as the system's is ([`lay_accent_over`]), so the focus ring is derived
/// again from it, each status keeps its text where that is readable on
/// its fill ([`Palette::text_on`]), and a hovered and a visited link its
/// shade where that is readable on the window and the view
/// ([`Palette::link_shade`]), as the module documentation lists; the
/// slots that state only their roles are read by [`roles`].
fn lay_palette_over(c: &mut SchemeColors, p: &Palette, scheme: Scheme) {
    c.window_background = p.window_bg;
    c.view_background = p.view_bg;
    c.title_bar_background = Some(p.header_bg);
    c.sidebar_background = p.sidebar_bg;
    c.card_background = Some(p.surface_bg);
    c.dialog_background = p.surface_bg;
    c.popover_background = p.surface_bg;
    // no row says what libadwaita derives a banner's fill from
    c.banner_background = None;
    c.tooltip_background = p.tooltip_bg;
    c.window_foreground = p.foreground;
    lay_text_layers_over(c);
    c.tooltip_foreground = p.foreground;
    c.window_foreground_muted = p.foreground_muted;
    c.window_border = p.border;
    c.menu_separator = p.border;
    c.sidebar_border = p.border;
    c.dialog_area_line = p.border;
    c.error = p.error;
    c.error_standalone = standalone(p.error, scheme);
    c.warning = p.warning;
    c.success = p.success;
    c.error_foreground = p.text_on(p.error, c.error_foreground);
    c.warning_foreground = p.text_on(p.warning, c.warning_foreground);
    c.success_foreground = p.text_on(p.success, c.success_foreground);
    lay_accent_over(c, p.accent, scheme);
    lay_link_over(c, p.link);
    c.link_hover = p.link_shade(c.link_hover);
    c.link_visited = p.link_shade(c.link_visited);
    // libadwaita's is white: in dark a layer at 0.2, its text's colour; in light a ground, the
    // view's colour.
    c.segment_selected = match scheme {
        Scheme::Light => p.view_bg,
        Scheme::Dark => p.foreground.mul_alpha(c.segment_selected.a),
    };
}

// ---------------------------------------------------------------------------
// The builder
// ---------------------------------------------------------------------------

/// The contrast levels the preset defines (spec §1, "Axis values without
/// data"): `Normal`, and `High` with libadwaita's values under high contrast,
/// as the module documentation says.
pub(crate) const CONTRAST_LEVELS: &[Contrast] = &[Contrast::Normal, Contrast::High];

/// The theme of `adwaita` for `ctx.scheme` and `ctx.contrast`, from the
/// preset's constants, under `Contrast::High` with its lines and alphas
/// ([`lay_high_contrast_over`]), with the system's settings
/// `inputs.system` laid over them (spec §8, "The GNOME part"): the accent ([`lay_accent_over`]), the
/// fonts ([`typography`]; the title bar's, [`window`]), the overlay scroll
/// bars, the icon theme and the caret's blink; then the active palette
/// ([`lay_palette_over`]) and the explicit accent, each over the layer below
/// it (spec §6, resolution step 2).
pub(crate) fn resolve(ctx: &ThemeContext, inputs: &ResolveInputs<'_>) -> ResolvedTheme {
    let system = inputs.system;
    let mut scheme_colors = match ctx.scheme {
        Scheme::Light => LIGHT,
        Scheme::Dark => DARK,
    };
    match ctx.contrast {
        Contrast::High => lay_high_contrast_over(&mut scheme_colors),
        Contrast::Normal | Contrast::Increased => {}
    }
    if let Some(accent) = system.and_then(|s| s.accent) {
        lay_accent_over(&mut scheme_colors, accent, ctx.scheme);
    }
    if let Some(p) = inputs.palette {
        lay_palette_over(&mut scheme_colors, p, ctx.scheme);
    }
    if let Some(accent) = inputs.accent {
        lay_accent_over(&mut scheme_colors, accent, ctx.scheme);
    }
    let c = &scheme_colors;
    let colors = roles(
        c,
        ctx.scheme,
        ctx.contrast,
        inputs.palette,
        inputs.accent.is_some(),
    );
    let typography = typography(c, system, ctx.text_scale);
    let units = FontUnits {
        dpi: typography.font_dpi,
        text_scale: ctx.text_scale,
    };
    let ui_size = system.and_then(|s| s.ui_font.as_ref()?.size);
    // The system's icon theme, in the scheme it was not read in too: `icon-theme` is one setting for
    // both. Where the preset is pinned on a system that names another one for that scheme, KDE with
    // its automatic switch (kde-more.md K103), that one. The sizes stay the preset's.
    let icon_theme = system
        .filter(|s| s.scheme.is_some_and(|scheme| scheme != ctx.scheme))
        .and_then(|s| s.other_scheme_icon_theme.clone())
        .or_else(|| system.and_then(|s| s.icon_theme.clone()))
        .unwrap_or_else(|| Arc::from(ICON_THEME));
    // No source the builder reads states a policy of GNOME's for reduced motion: `Reduced`
    // runs as `Full`.
    let motion = motion(ctx.motion, None);
    let layout = LayoutMetrics {
        widget_gap: Some(WIDGET_GAP),
        container_margin: Some(CONTAINER_MARGIN),
        window_margin: Some(WINDOW_MARGIN),
        section_gap: Some(SECTION_GAP),
        corner_radius: CORNER_RADIUS,
        corner_radius_lg: CORNER_RADIUS_LG,
        border_width: BORDER_WIDTH,
        border_opacity: match ctx.contrast {
            Contrast::High => BORDER_OPACITY_HIGH,
            Contrast::Normal | Contrast::Increased => BORDER_OPACITY,
        },
        shadow_enabled: SHADOW_ENABLED,
        // gnome.md E69; gnome-rows.md GN-83.9 (measured): none unless the application asks
        scroll_edge_fade: Some(false),
        // gnome.md E68; gnome-rows.md GN-25 (measured): the first notch past the inner end
        scroll_chaining: Some(true),
        // gnome.md E66; gnome-rows.md GN-84.18 (measured): the value stops at the end
        overscroll: Some(false),
        cursor_size_px: system.and_then(|s| s.cursor_size_px).or(Some(CURSOR_SIZE)),
        cursor_theme: system
            .and_then(|s| s.cursor_theme.clone())
            .or_else(|| Some(Arc::from(CURSOR_THEME))),
        popup_placement: None,
        // gnome.md E34; gnome-rows.md GN-84.8 (measured)
        context_menu_dismissal: Some(ContextMenuDismissal::OutsidePressConsumed),
        overlay_dialog_placement: None,
        raster_rule: None,
    };
    let mut unstated = Unstated::default();
    unstated.insert(RequiredValue::ShadowColor);
    ResolvedTheme {
        name: Arc::from(Preset::Adwaita.display_name()),
        preset: Preset::Adwaita,
        context: ctx.clone(),
        icons: IconThemeSpec {
            set: ICON_SET,
            theme: Some(icon_theme),
            // 0.7.2's `Resolved::icon_theme_explicit`: the TOML states the theme
            // (`src/model/resolved.rs`).
            theme_explicit: true,
            sizes: IconSizes::new(
                Some(ICON_TOOLBAR),
                Some(ICON_SMALL),
                Some(ICON_LARGE),
                // `defaults.icon_sizes.dialog`, `panel`: gnome.md 1.13: GTK has the sizes normal
                // and large alone (GTK 4.24.1 gtk/gtkenums.h:216-238)
                None,
                None,
            ),
            follows_scheme: None,
        },
        timings: UiTimings {
            tooltip_show_ms: Some(TOOLTIP_SHOW_MS),
            tooltip_hide_ms: None,
            tooltip_hide_per_char: None,
            tooltip_reshow_ms: Some(TOOLTIP_RESHOW_MS),
            tooltip_reshow_from: Some(TooltipReshowFrom::Closed),
            tooltip_reshow_delay_ms: Some(TOOLTIP_RESHOW_DELAY_MS),
            tooltip_linger_ms: Some(TOOLTIP_LINGER_MS),
            menu_linger_ms: None,
            double_click_ms: system
                .and_then(|s| s.double_click_ms)
                .or(Some(DOUBLE_CLICK_MS)),
            drag_threshold_px: system
                .and_then(|s| s.drag_threshold_px)
                .or(Some(DRAG_THRESHOLD)),
            // gnome.md E57; gnome-rows.md GN-85 (measured): more than the distance along x or y
            drag_rule: Some(DragRule::PerAxis),
            double_click_distance_px: None,
            scrollbar_auto_hide_ms: Some(SCROLLBAR_AUTO_HIDE_MS),
            menu_hover_open_ms: Some(MENU_HOVER_OPEN_MS),
            menu_hover_close_ms: Some(MENU_HOVER_CLOSE_MS),
            key_repeat_delay_ms: Some(KEY_REPEAT_DELAY_MS),
            key_repeat_interval_ms: Some(KEY_REPEAT_INTERVAL_MS),
            spin_repeat_delay_ms: Some(SPIN_REPEAT_DELAY_MS),
            spin_repeat_interval_ms: Some(SPIN_REPEAT_INTERVAL_MS),
            row_reveal_extra_ms: None,
            // gnome.md E25; gnome-rows.md GN-24 (measured)
            long_press_clicks: Some(true),
            tab_slide: None,
        },
        motion_tokens: motion_tokens(
            MotionTokens {
                fast: None,
                standard: None,
                emphasized: None,
                spring_spatial: None,
                spring_effects: None,
                // gnome.md E34; gnome-rows.md GN-84.10 (measured): a change of scheme is instant
                theme_change: Some(ThemeChangePolicy::Instant),
            },
            motion,
        ),
        focus_ring: keyboard_ring(&colors, FOCUS_RING_OFFSET, motion),
        caret: CaretSpec {
            width: Some(caret_width(typography.body.line_height)),
            blink_on_ms: system
                .and_then(|s| s.caret_blink_on_ms)
                .or(Some(CARET_BLINK_ON_MS)),
            blink_off_ms: system
                .and_then(|s| s.caret_blink_off_ms)
                .or(Some(CARET_BLINK_OFF_MS)),
            blink_timeout_ms: system
                .and_then(|s| s.caret_blink_timeout_ms)
                .or(Some(CARET_BLINK_TIMEOUT_MS)),
            fade_ms: Some(CARET_FADE_MS),
            // `caret.shape`: gnome-rows.md GN-34 (measured): a bar
            shape: Some(CaretShape::Bar),
            // `caret.shown_in_read_only`: gnome-rows.md GN-34 (measured); measured/gnome.md R12
            shown_in_read_only: Some(true),
            direction_mark: None,
        },
        elevations: Arc::from([]),
        marks: marks(),
        unstated,
        button: button(c, &colors, &typography, &layout, motion),
        checkbox: checkbox(c, &colors, &typography, motion),
        radio: radio(c, &colors, &typography, motion),
        scrollbar: scrollbar(
            c,
            system
                .and_then(|s| s.overlay_scrollbars)
                .unwrap_or(SCROLLBAR_OVERLAY),
            motion,
            ctx.direction,
        ),
        list: list(
            c,
            &colors,
            &typography,
            inputs.palette.is_none() || inputs.accent.is_some(),
            motion,
        ),
        tree: tree(c, &colors, &typography),
        tab: tab(c, &colors, &typography, ctx.contrast, motion),
        menu: menu(c, &colors, &typography, &layout, ctx.direction),
        menu_bar: menu_bar(c, &colors, &typography),
        sidebar: sidebar(
            c,
            &colors,
            &typography,
            ctx.direction,
            ctx.text_scale,
            motion,
        ),
        toolbar: toolbar(c, &colors, &typography, motion),
        status_bar: status_bar(&colors, &typography, ctx.direction),
        tooltip: tooltip(c, &colors, &typography, &layout),
        window: window(
            c,
            &colors,
            window_title(
                &typography,
                system.and_then(|s| s.title_bar_font.as_ref()),
                units,
            ),
            &layout,
            // `window.caption_layout`: gnome-rows.md GN-1, GN-19 (measured): the schema's default
            // 'appmenu:close', one close button at the end
            system
                .and_then(|s| s.caption_layout.clone())
                .unwrap_or_else(|| {
                    CaptionLayout::new(Arc::from([]), Arc::from([CaptionButtonKind::Close]))
                }),
            ctx.window_active,
            motion,
        ),
        input: text_field(c, &colors, &typography, &layout, motion),
        text_area: InputWidget {
            // `text_area.caret_typing`: gnome-rows.md GN-86.7 (measured)
            caret_typing: Some(CaretTyping::RestartsAtKey),
            ..input(c, &colors, &typography, text_area_field(c), 0.0)
        },
        link: link(c, &colors, &typography),
        slider: slider(c, &colors, motion),
        progress_bar: progress_bar(c, &colors, &typography),
        splitter: splitter(c),
        separator: separator(c, &layout),
        spinner: spinner(c),
        popover: popover(c, &typography, &layout),
        switch: switch(
            c,
            &colors,
            &typography,
            // gnome.md E30, E71; gnome-rows.md GN-83.24 (measured): none unless the setting is on
            system.and_then(|s| s.switch_state_glyphs).or(Some(false)),
            motion,
        ),
        dialog: dialog(
            c,
            &typography,
            dialog_title(
                &typography,
                scaled(
                    ui_size.unwrap_or(FontSize::Pt(FONT_SIZE_PT)),
                    TITLE_2_FACTOR,
                ),
                units,
            ),
            &layout,
            ctx.direction,
            motion,
            ctx.text_scale,
        ),
        combo_box: combo_box(c, &colors, &typography, &layout, ctx.direction, motion),
        segmented_control: segmented_control(
            c,
            &colors,
            &typography,
            &layout,
            ctx.direction,
            motion,
        ),
        card: card(c, &colors, motion),
        expander: expander(c, &colors, &typography, ctx.direction, motion),
        group_box: group_box(c, &typography),
        message: message(c, &typography),
        // `tag`, `breadcrumb` unstated: gnome.md E67: neither GTK nor libadwaita has such a widget
        tag: TagWidget::unstated(WidgetOrigin::Native),
        badge: badge(&colors, &typography),
        breadcrumb: BreadcrumbWidget::unstated(WidgetOrigin::Native),
        calendar: calendar(c, &colors, &typography, &layout),
        rich_text: rich_text(),
        custom_colors: BTreeMap::new(),
        custom_metrics: BTreeMap::new(),
        colors,
        typography,
        layout,
    }
}

/// The colour roles of one scheme from its colours `c`, at `contrast`. The
/// window's surface is libadwaita's window colours, the view's its view
/// background, the tooltip's the tooltip's own colours; a selected row is
/// tinted with the accent, focused or not, and the selected text with more of
/// it, without the focus with the window's text, each keeping the text's
/// colour; the caret and
/// the disabled text are the window's text (`input.caret_color`,
/// `defaults.disabled_text_color`); the info status is the accent. Under
/// `Contrast::High` the focus ring is its colour at [`FOCUS_RING_ALPHA_HIGH`]
/// and the disabled opacity [`DISABLED_OPACITY_HIGH`].
///
/// The active palette `palette`, whose colours `c` holds already, states
/// the roles its slots name (spec §7, "The roles a palette states"): the
/// view's, the header's, the sidebar's, the card's, the dialog's and the
/// popover's surfaces with its one text colour, the window's divider, the
/// caret, the four status colours' origin, and, unless an explicit accent
/// (`explicit_accent`) replaces them, the accent's text, the selection's
/// pair, which the unfocused and the text selection take too, and the info
/// status's fill.
fn roles(
    c: &SchemeColors,
    scheme: Scheme,
    contrast: Contrast,
    palette: Option<&Palette>,
    explicit_accent: bool,
) -> ColorRoles {
    let origin = if palette.is_some() {
        RoleOrigin::Custom
    } else {
        RoleOrigin::Native
    };
    // `colors.{error,warning,success,info}.standalone`: gnome.md E116: each status's colour through
    // libadwaita's standalone rule, the accent's for the information colour
    let status = |fill, foreground| StatusColors {
        fill,
        foreground,
        standalone: Some(standalone(fill, scheme)),
        origin,
    };
    let unstated = SurfaceColors::default();
    let surface = |background: fn(&Palette) -> Color| {
        palette.map_or(unstated, |p| {
            SurfaceColors::new(Some(background(p)), Some(p.foreground), None, None, None)
        })
    };
    let accent_slots = palette.filter(|_| !explicit_accent);
    // A selected row and the selected text keep the text's colour: gnome.md 1.6, 1.7.
    let (selection, text_selection) = accent_slots.map_or_else(
        || {
            let text = c.window_foreground;
            let row = translucent(c.accent, SELECTION_ALPHA);
            (
                SelectionColors::new(row, text, Some(row), Some(text)),
                SelectionColors::new(
                    translucent(c.accent, TEXT_SELECTION_ALPHA),
                    text,
                    Some(layer_of(text, TEXT_SELECTION_UNFOCUSED_ALPHA)),
                    Some(text),
                ),
            )
        },
        |p| {
            let (background, text) = (p.selection_bg, p.selection_fg);
            (
                SelectionColors::new(background, text, Some(background), Some(text)),
                SelectionColors::new(background, text, None, None),
            )
        },
    );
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
            // `colors.view.foreground`, `colors.view.foreground_muted`: gnome.md 1.1: the view's
            // text is the window's; 1.2: dimmed at 55 %
            Some(c.window_foreground),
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
            Some(c.tooltip_background),
            Some(c.tooltip_foreground),
            None,
            None,
            None,
        ),
        osd: unstated,
        selection,
        text_selection,
        find_highlight: None,
        scrim: Some(c.scrim),
        spelling_error: Some(SPELLING_ERROR),
        accent: AccentColors {
            fill: c.accent,
            foreground: accent_slots.map_or(c.accent_foreground, |p| p.accent_fg),
            standalone: None,
        },
        focus_ring: translucent(
            c.accent_standalone,
            match contrast {
                Contrast::High => FOCUS_RING_ALPHA_HIGH,
                Contrast::Normal | Contrast::Increased => FOCUS_RING_ALPHA,
            },
        ),
        caret: palette.map_or(c.window_foreground, |p| p.caret),
        link: c.link,
        link_visited: Some(c.link_visited),
        disabled_text: c.window_foreground,
        // `defaults.shadow_color`: gnome.md 1.9: libadwaita has no single shadow colour, each part
        // states its own shadows; the crate's default, left unstated by `resolve`.
        shadow: RequiredValue::DEFAULT_SHADOW,
        disabled_opacity: match contrast {
            Contrast::High => DISABLED_OPACITY_HIGH,
            Contrast::Normal | Contrast::Increased => DISABLED_OPACITY,
        },
        error: status(c.error, c.error_foreground),
        warning: status(c.warning, c.warning_foreground),
        success: status(c.success, c.success_foreground),
        // An explicit accent is the informational fill; over a palette its text is chosen as on
        // the palette's own ([`Palette::text_on`]).
        info: {
            let fill = accent_slots.map_or(c.accent, |p| p.info);
            let own = c.accent_foreground;
            status(fill, palette.map_or(own, |p| p.text_on(fill, own)))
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

/// A font size in logical pixels: converted at the font DPI, times the text
/// scale, linear on GNOME (spec §6, resolution step 2), not rounded (0.7.2
/// rounds only where `font_whole_pixels` is stated, `src/resolve/validate.rs`).
fn font_px(size: FontSize, units: FontUnits) -> f32 {
    linear_font_px(size, units.dpi, units.text_scale, None)
}

/// The line height of a style of `size`, in logical pixels: `multiplier`
/// times the size, in its unit, converted at the font DPI (0.7.2's
/// `resolve_text_scale_entry`, `src/resolve/inheritance.rs`, then its
/// conversion in `validate`; spec §4, `Typography`), times the text scale.
fn line_height_px(size: FontSize, multiplier: f32, units: FontUnits) -> f32 {
    font_px(scaled(size, multiplier), units)
}

/// A font as 0.7.2 resolves it: its family, size, weight and normal style
/// stated (`src/resolve/validate_helpers.rs`, `require_font`), in `color`.
fn font(family: &str, size: FontSize, weight: u16, color: Color, units: FontUnits) -> TextStyle {
    TextStyle {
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
    }
}

/// A text-scale entry as 0.7.2 resolves it: its size, weight and line height
/// (`line_height` times the size) stated, nothing else (0.7.2's
/// `TextScaleEntry`), and where its line stands in the font `family`.
fn text_scale_entry(
    family: &str,
    size: FontSize,
    weight: u16,
    line_height: f32,
    units: FontUnits,
) -> TextStyle {
    let size_px = font_px(size, units);
    let line_height = line_height_px(size, line_height, units);
    TextStyle {
        size_px,
        defined_size: Some(size),
        weight,
        line_height,
        centre_baseline: centre_baseline(family, size_px, Some(line_height), 0.0),
        line_gap: Some(LINE_GAP),
        stated: TextStated::SIZE_PX | TextStated::WEIGHT | TextStated::LINE_HEIGHT,
        ..TextStyle::default()
    }
}

/// How far below the centre of a box GTK puts the baseline of a line of
/// `family` at `px`, in logical pixels: the line `line` high, else as high as
/// the font's ascent and descent together, its box in whole pixels, which
/// stands on a whole pixel in the box, `height` high or as high as it.
/// `None` in another font than the preset's two, whose metrics no source
/// gives.
// gnome-rows.md GN-91.1, GN-91.3 (measured)
fn centre_baseline(family: &str, px: f32, line: Option<f32>, height: f32) -> Option<f32> {
    let [ascent, descent, em] = match family {
        FONT_FAMILY => FONT_BOX,
        MONO_FAMILY => MONO_BOX,
        _ => return None,
    };
    let own = (ascent + descent) * px / em;
    let line = line.unwrap_or(own);
    let text_box = line.ceil();
    let height = height.max(text_box);
    let top = ((height - text_box) / 2.0).floor();
    Some(top + ascent * px / em + (line - own) / 2.0 - height / 2.0)
}

/// `text` with the place of its line in a part that gives it `height`
/// ([`centre_baseline`]; 0 where the part is as high as the text) and with
/// what lies between two of its lines. Called last, as it reads the font's
/// family, size and line height.
fn placed(mut text: TextStyle, height: f32) -> TextStyle {
    let line = text
        .stated
        .contains(TextStated::LINE_HEIGHT)
        .then_some(text.line_height);
    text.centre_baseline = centre_baseline(&text.family, text.size_px, line, height);
    text.line_gap = Some(LINE_GAP);
    text
}

/// The text styles. The fonts' colour is the window's foreground (0.7.2:
/// `defaults.font.color` is `defaults.text_color`, and
/// `defaults.mono_font`'s is `defaults.font`'s, where unstated:
/// `resolve_defaults_internal`). Each text-scale entry takes the UI font's
/// size or weight where the TOML states none (0.7.2's
/// `resolve_text_scale_entry`): the caption its weight, the section heading
/// (`headline`) its size; the dialog title is `title1` and the display style
/// `display` (spec §4). The body's line height follows the text-scale rule
/// (spec §4). Sizes convert at the system's font DPI where given, else at
/// [`FONT_DPI`], and scale by `text_scale` (spec §6, resolution step 2); each
/// keeps its unscaled size as its `defined_size`.
///
/// The system's fonts in `system` are laid over the preset's (spec §8, "The
/// GNOME part"; 0.7.2's `gnome::build_gnome_variant_pure`, merged over the
/// preset): the UI font over the body, and with it what takes the body's
/// size or weight; the monospace font over the monospace style. The caption,
/// `title1` and `display` are the UI font's size times [`CAPTION_FACTOR`],
/// [`TITLE_2_FACTOR`] and [`TITLE_1_FACTOR`], in its unit, their weights the
/// preset's.
fn typography(c: &SchemeColors, system: Option<&SystemOverrides>, text_scale: f32) -> Typography {
    let dpi = system.and_then(|s| s.font_dpi).unwrap_or(FONT_DPI);
    let units = FontUnits { dpi, text_scale };
    let text = c.window_foreground;
    let ui = system.and_then(|s| s.ui_font.as_ref());
    let ui_size = ui.and_then(|f| f.size);
    let body_size = ui_size.unwrap_or(FontSize::Pt(FONT_SIZE_PT));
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
    body.line_height = line_height_px(body_size, LINE_HEIGHT, units);
    body.stated |= TextStated::LINE_HEIGHT;
    let body = placed(body, 0.0);
    let mono = system.and_then(|s| s.monospace_font.as_ref());
    let mono_size = mono
        .and_then(|f| f.size)
        .unwrap_or(FontSize::Pt(MONO_SIZE_PT));
    let mut monospace = laid_over(
        font(
            MONO_FAMILY,
            FontSize::Pt(MONO_SIZE_PT),
            MONO_WEIGHT,
            text,
            units,
        ),
        mono,
        units,
    );
    monospace.line_height = line_height_px(mono_size, MONO_LINE_HEIGHT, units);
    monospace.stated |= TextStated::LINE_HEIGHT;
    let monospace = placed(monospace, 0.0);
    // measured/gnome.md R1; gnome-rows.md GN-6, GN-71: grey with slight hinting, whatever the
    // settings say but 'manual' rendering's hinting, which the reader reads
    let mut rendering = system.and_then(|s| s.text_rendering).unwrap_or_else(|| {
        TextRendering::new(
            Some(Antialiasing::Grayscale),
            Some(FontHinting::Slight),
            None,
            None,
            None,
        )
    });
    // gnome-rows.md GN-90 (measured): the coverage is the alpha, in both schemes
    rendering.coverage = rendering.coverage.or(Some(TextCoverage::Linear));
    Typography {
        display: Some(text_scale_entry(
            &body.family,
            scaled(body_size, TITLE_1_FACTOR),
            DISPLAY_WEIGHT,
            LINE_HEIGHT,
            units,
        )),
        title1: Some(text_scale_entry(
            &body.family,
            scaled(body_size, TITLE_2_FACTOR),
            TITLE1_WEIGHT,
            LINE_HEIGHT,
            units,
        )),
        title2: None,
        title3: None,
        title4: None,
        headline: Some(text_scale_entry(
            &body.family,
            body_size,
            HEADLINE_WEIGHT,
            LINE_HEIGHT,
            units,
        )),
        caption: Some(text_scale_entry(
            &body.family,
            scaled(body_size, CAPTION_FACTOR),
            body.weight,
            CAPTION_LINE_HEIGHT,
            units,
        )),
        body,
        callout: None,
        subheadline: None,
        monospace,
        line_height_multiplier: LINE_HEIGHT,
        fallbacks: Arc::from([]),
        emoji_family: None,
        rendering,
        // gnome.md E70; gnome-rows.md GN-75 (measured): the session's input method draws its text
        // plain
        composition_underline: Some(TextDecoration {
            kind: DecorationKind::None,
            color: None,
            thickness: None,
        }),
        // gnome.md E26; gnome-rows.md GN-35 (measured): shown while Alt is held, a tap shows none
        mnemonic_underline: Some(MnemonicUnderline::WhileAltHeld),
        font_dpi: dpi,
        // gnome.md E27; gnome-rows.md GN-7 (measured)
        font_whole_pixels: Some(false),
        text_metrics: None,
        mnemonic_line: None,
        mnemonic_delay_ms: Some(MNEMONIC_DELAY_MS),
    }
}

/// `base` with the system's font `os` laid over it, where given: each of
/// its family, size, weight and style that `os` states replaces `base`'s,
/// as 0.7.2 merges a reader's font over the preset's (`Theme::merge`).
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
    font
}

// ---------------------------------------------------------------------------
// The widgets
// ---------------------------------------------------------------------------

/// A part's fill of one colour.
fn fill(color: Color) -> PartProp {
    PartProp::Fill(Paint::Solid(color))
}

/// A part's outline in `color`, inside its edge, `width` wide.
fn stroke(width: f32, color: Color) -> PartProp {
    PartProp::Stroke(Stroke::uniform(width, color))
}

/// A part's outline in the default border colour at `width` (0.7.2: a
/// widget's `border.color` is `defaults.border.color` where unstated,
/// `resolve_border_inheritance`).
fn border(roles: &ColorRoles, width: f32) -> Option<PartProp> {
    // `defaults.border.color`: platform-facts.md (§2.1.3)
    roles.window.border.map(|color| stroke(width, color))
}

/// A control's outline: the line inside its edge where the contrast draws
/// one ([`SchemeColors::control_line`]), else [`border`] at `width`.
fn control_outline(c: &SchemeColors, roles: &ColorRoles, width: f32) -> Option<PartProp> {
    contrast_line(c).or_else(|| border(roles, width))
}

/// The line inside a control's edge, where the contrast draws one.
fn contrast_line(c: &SchemeColors) -> Option<PartProp> {
    c.control_line()
        .map(|color| stroke(CONTROL_LINE_WIDTH, color))
}

/// The clear line of a state in which a control has none though another of its
/// states does, where the contrast draws one: it keeps the line's room, so
/// that nothing grows or moves between the two.
fn clear_line(c: &SchemeColors) -> Option<PartProp> {
    c.control_line()
        .map(|_| stroke(CONTROL_LINE_WIDTH, Color::TRANSPARENT))
}

/// `states` while the contrast draws the line inside a control's edge, none
/// otherwise: the selectors of a rule for that line alone.
fn where_lined<S, const N: usize>(c: &SchemeColors, states: [S; N]) -> impl Iterator<Item = S> {
    c.control_line().map(|_| states).into_iter().flatten()
}

/// A part's outer shadows, `layers`.
fn shadows(layers: &[ShadowLayer]) -> PartProp {
    PartProp::Shadows(Some(Arc::from(layers)))
}

/// A part's corners at `radius`.
fn corners(radius: f32) -> PartProp {
    PartProp::Corners(Corners::uniform(radius))
}

/// A line `width` wide in `color` along a part's left edge alone, inside it.
fn left_line(width: f32, color: Color) -> PartProp {
    PartProp::Stroke(Stroke::sides(
        StrokeSide::default(),
        StrokeSide::default(),
        StrokeSide::default(),
        StrokeSide {
            width,
            paint: Paint::Solid(color),
        },
        StrokeAlign::Inside,
    ))
}

/// A line `width` wide in `color` along a part's right edge alone, inside it.
fn right_line(width: f32, color: Color) -> PartProp {
    PartProp::Stroke(Stroke::sides(
        StrokeSide::default(),
        StrokeSide {
            width,
            paint: Paint::Solid(color),
        },
        StrokeSide::default(),
        StrokeSide::default(),
        StrokeAlign::Inside,
    ))
}

/// The width of the caret on a line `line_height` high, which GTK rounds up
/// to whole pixels before it takes its part.
// gnome-rows.md GN-34 (measured): the lines of Adwaita Sans 11 pt are 18 at text scale 1 and 27 at
// 1.5, where LINE_HEIGHT gives 17.75 and 26.6
fn caret_width(line_height: f32) -> f32 {
    (line_height.ceil() * CARET_ASPECT_RATIO + 1.0).floor()
}

/// The focus ring at `offset`, in the ring's colour (`colors.focus_ring`),
/// which the keyboard alone brings and which goes [`FOCUS_RING_TIMEOUT_MS`]
/// after the last key, each along [`STATE_TRANSITION`].
fn keyboard_ring(roles: &ColorRoles, offset: f32, motion: Motion) -> FocusIndicator {
    // `defaults.focus_ring_color`: platform-facts.md (§2.1.5)
    let mut ring = FocusIndicator::new(
        FocusKind::Ring,
        Stroke::uniform(FOCUS_RING_WIDTH, roles.focus_ring),
        Stroke::None,
        offset,
        None,
        // `focus_ring.trigger`: gnome-rows.md GN-32 (measured): a click on a button shows no ring
        Some(FocusTrigger::KeyboardOnly),
    );
    ring.timeout_ms = Some(FOCUS_RING_TIMEOUT_MS);
    // `focus_ring.transition`: gnome.md E28; gnome-rows.md GN-84.13 (measured); measured/gnome.md R2
    ring.transition = Some(transition(STATE_TRANSITION, motion));
    // `focus_ring.exit_transition`: gnome-rows.md GN-84.13, GN-92.16 (measured): the reverse
    ring.exit_transition = ring.transition;
    ring.travel = Some(FOCUS_RING_TRAVEL);
    ring
}

/// An entry's focus ring, which the pointer brings too.
fn entry_ring(roles: &ColorRoles, motion: Motion) -> FocusIndicator {
    // `input.field` focus: gnome-rows.md GN-32 (measured): a click into an entry shows its ring,
    // which stays 4 s and more; how long it stays after the last key was not read.
    let mut ring = keyboard_ring(roles, FOCUS_RING_OFFSET, motion);
    ring.trigger = Some(FocusTrigger::Always);
    ring.timeout_ms = None;
    ring
}

/// `ring`, which a press on its control leaves.
fn kept_at_press(mut ring: FocusIndicator) -> FocusIndicator {
    ring.kept_at_press = Some(true);
    ring
}

/// A part's own focus ring, [`keyboard_ring`] at the part's `offset`, where
/// libadwaita includes `focus-ring` with an `$offset` of its own (the global
/// ring is the mixin's default, `-$width`, _drawing.scss:12 at libadwaita
/// 1.10.0).
fn focus_ring(roles: &ColorRoles, offset: f32, motion: Motion) -> PartProp {
    PartProp::Focus(Some(Arc::new(keyboard_ring(roles, offset, motion))))
}

/// A widget's label: the UI font (0.7.2: a widget's font is `defaults.font`
/// where unstated, `resolve_font_inheritance`) without its line height, which
/// no 0.7.2 widget font has, in `color` where given, else in the UI font's;
/// in a part as high as it.
fn label(body: &TextStyle, color: Option<Color>) -> TextStyle {
    let mut label = body.clone();
    label.line_height = TextStyle::default().line_height;
    label.stated = label.stated.difference(TextStated::LINE_HEIGHT);
    if let Some(color) = color {
        label.color = color;
        label.stated |= TextStated::COLOR;
    }
    placed(label, 0.0)
}

/// A button's label, a drop-down's and a toggle's too: [`label`] in `color`
/// at [`BUTTON_LABEL_WEIGHT`].
fn button_label(typography: &Typography, color: Color) -> TextStyle {
    let mut label = label(&typography.body, Some(color));
    label.weight = BUTTON_LABEL_WEIGHT;
    label.stated |= TextStated::WEIGHT;
    label
}

/// `text` of a part libadwaita draws at [`STRONG_DISABLED_OPACITY`] when
/// disabled: the colour it is drawn in, which a widget's `disabled_opacity`
/// does not fade again.
fn strongly_disabled(text: Color) -> Color {
    layer_of(text, STRONG_DISABLED_OPACITY)
}

/// The push button: `$button_color` with no outline (`button.border.line_width`
/// 0, in the default border colour, 0.7.2's `button.border.color`), the
/// default corners, its hovered, pressed and checked fills; the primary
/// variant filled with the accent and lettered in its text (0.7.2:
/// `primary_background` and `primary_text_color` are `defaults.accent_color`
/// and `defaults.accent_text_color` where unstated), hovered and pressed
/// under [`checked_layers`]; the destructive one lettered in the error's
/// standalone colour and filled with it, translucent. Its label, bold, is the
/// window's text in every state, the disabled one the disabled text's colour
/// (0.7.2: `button.disabled_text_color` is `defaults.disabled_text_color`
/// where unstated), which is the window's text; the primary button's is the
/// accent's text and the destructive one's its own in every state, the
/// disabled one too: GNOME's disabled widget keeps its colours, at the
/// disabled opacity. A flat button that is disabled and not checked is
/// fainter, its label [`strongly_disabled`], its icon at that opacity. Of every variant, the
/// pill is higher and wider, the square and the circle an icon's. Under high
/// contrast a line inside its edge, the destructive one's in its own colour,
/// the flat one's but at rest, the primary one's never.
fn button(
    c: &SchemeColors,
    roles: &ColorRoles,
    typography: &Typography,
    layout: &LayoutMetrics,
    motion: Motion,
) -> ButtonWidget {
    let shape = |shape: ButtonShape| {
        RuleSelector::on(WidgetState::NONE).matcher(ButtonMatcher {
            variant: None,
            shape: Some(shape),
        })
    };
    let icon_button = |corners: Corners| {
        [
            PartProp::Corners(corners),
            PartProp::Padding(c.beside_control_line(Edges::all(ICON_BUTTON_PADDING))),
            PartProp::MinSize([Some(ICON_BUTTON_SIZE); 2]),
        ]
    };
    let primary = |state: WidgetState| {
        RuleSelector::on(state).matcher(ButtonMatcher {
            variant: Some(ButtonVariant::Primary),
            shape: None,
        })
    };
    let destructive = |state: WidgetState| {
        RuleSelector::on(state).matcher(ButtonMatcher {
            variant: Some(ButtonVariant::Destructive),
            shape: None,
        })
    };
    let flat = |state: WidgetState| {
        RuleSelector::on(state).matcher(ButtonMatcher {
            variant: Some(ButtonVariant::Flat),
            shape: None,
        })
    };
    let [accent_hover, accent_pressed] = checked_layers(roles);
    // The fills of `%button_basic_raised`, libadwaita's one table of them (_buttons.scss:1-6,
    // :28-55 at libadwaita 1.10.0): the window text at BUTTON_ALPHA, BUTTON_HOVER_ALPHA,
    // BUTTON_PRESSED_ALPHA and BUTTON_CHECKED_ALPHA, translucent over what lies behind as
    // libadwaita's `background-color` is, where 0.7.2 stated the rest fill laid over the window
    // and uncited solids hovered, pressed and checked.
    let layer = |alpha: f32| fill(c.window_foreground.mul_alpha(alpha));
    let outline = || control_outline(c, roles, BUTTON_BORDER_WIDTH);
    let body = RuleBuilder::with_exclusive(PartStyle::default(), PRESSED_HOVER)
        .base([layer(BUTTON_ALPHA)])
        .base(outline())
        .base([
            // `button.border.corner_radius`: platform-facts.md (§2.3, §2.1.6), gnome.md 2.12
            corners(layout.corner_radius),
            PartProp::Padding(c.beside_control_line(Edges::symmetric(
                BUTTON_PADDING_VERTICAL,
                BUTTON_PADDING_HORIZONTAL,
            ))),
            PartProp::MinSize([Some(BUTTON_MIN_WIDTH), Some(BUTTON_MIN_HEIGHT)]),
            // `button.body` margin, shadows: gnome-rows.md GN-38, GN-91.17 (measured): the fill is
            // the whole button, and nothing else is drawn
            PartProp::Margin(Edges::ZERO),
            PartProp::Shadows(None),
            PartProp::Transition(Some(transition(STATE_TRANSITION, motion))),
        ])
        // `.pill`, `.circular` and an image button (gnome.md E73; gnome-rows.md GN-38): the pill
        // keeps a button's padding above and below, its least height the rest.
        .rule(
            shape(ButtonShape::Pill),
            [
                corners(PILL_BUTTON_HEIGHT / 2.0),
                PartProp::Padding(c.beside_control_line(Edges::symmetric(
                    BUTTON_PADDING_VERTICAL,
                    PILL_BUTTON_PADDING_HORIZONTAL,
                ))),
                PartProp::MinSize([None, Some(PILL_BUTTON_HEIGHT)]),
            ],
        )
        .rule(
            shape(ButtonShape::Square),
            // `button.border.corner_radius`: platform-facts.md (§2.3, §2.1.6), gnome.md 2.12
            icon_button(Corners::uniform(layout.corner_radius)),
        )
        .rule(shape(ButtonShape::Circle), icon_button(Corners::pill()))
        .rule(
            RuleSelector::on(WidgetState::CHECKED),
            [layer(BUTTON_CHECKED_ALPHA)],
        )
        .rule(
            RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
            [layer(BUTTON_HOVER_ALPHA)],
        )
        .rule(
            RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
            [layer(BUTTON_PRESSED_ALPHA)],
        )
        // Hovered and pressed, the outline as at rest: a raised button's :hover and :active set
        // only its background (_buttons.scss:28-42 at libadwaita 1.10.0), stated for each state
        // (spec §2, `from_state`).
        .rules(
            outline().into_iter().flat_map(|_| {
                [
                    RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
                    RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
                ]
            }),
            outline(),
        )
        // Checked and hovered or pressed, `&:checked`'s own `:hover` and `:active`, the window
        // text at BUTTON_CHECKED_HOVER_ALPHA and BUTTON_CHECKED_PRESSED_ALPHA (_buttons.scss:44-55
        // at libadwaita 1.10.0), after the HOVER and PRESSED rules so that they win.
        .rule(
            RuleSelector::on(WidgetState::CHECKED | WidgetState::HOVER)
                .except(WidgetState::DISABLED),
            [layer(BUTTON_CHECKED_HOVER_ALPHA)],
        )
        .rule(
            RuleSelector::on(WidgetState::CHECKED | WidgetState::PRESSED)
                .except(WidgetState::DISABLED),
            [layer(BUTTON_CHECKED_PRESSED_ALPHA)],
        )
        .rule(
            primary(WidgetState::NONE),
            [
                // `button.primary_background`: platform-facts.md (§2.3)
                fill(roles.accent.fill),
                focus_ring(roles, PRIMARY_BUTTON_FOCUS_RING_OFFSET, motion),
            ],
        )
        // Under high contrast a suggested button and a flat one at rest have no line (gnome.md E29;
        // gnome-rows.md GN-4, GN-88.4, measured).
        .rules(where_lined(c, [primary(WidgetState::NONE)]), clear_line(c))
        // The suggested action hovered and pressed: the accent under white at 10 % and under
        // #00000633, the checked check's layers (gnome.md E2; gnome-rows.md GN-38, measured).
        .rule(
            primary(WidgetState::HOVER).except(WidgetState::DISABLED),
            [fill(accent_hover)],
        )
        .rule(
            primary(WidgetState::PRESSED).except(WidgetState::DISABLED),
            [fill(accent_pressed)],
        )
        // The destructive action: its text at DESTRUCTIVE_ALPHA, DESTRUCTIVE_HOVER_ALPHA and
        // DESTRUCTIVE_PRESSED_ALPHA (gnome.md E11; gnome-rows.md GN-38, measured).
        .rule(
            destructive(WidgetState::NONE),
            [fill(layer_of(c.error_standalone, DESTRUCTIVE_ALPHA))],
        )
        // Its line under high contrast is its text at 50 %: #c3000080 / #ff938c80 (gnome.md E29;
        // gnome-rows.md GN-4, measured).
        .rules(
            where_lined(c, [destructive(WidgetState::NONE)]),
            [stroke(
                CONTROL_LINE_WIDTH,
                layer_of(c.error_standalone, c.contrast.border),
            )],
        )
        .rule(
            destructive(WidgetState::HOVER).except(WidgetState::DISABLED),
            [fill(layer_of(c.error_standalone, DESTRUCTIVE_HOVER_ALPHA))],
        )
        .rule(
            destructive(WidgetState::PRESSED).except(WidgetState::DISABLED),
            [fill(layer_of(
                c.error_standalone,
                DESTRUCTIVE_PRESSED_ALPHA,
            ))],
        )
        // The flat button (`.flat`, `%button_basic_flat`), after the push button's rules so that
        // its own win (_buttons.scss:234-273 at libadwaita 1.10.0; `docs/facts/gnome/button.toml`
        // on `v0.8.0-rc1` at `78ee0efd`): at rest `background: transparent` and `box-shadow:
        // none` (:236, :239); hovered, pressed and checked the toolbar button's layers of the
        // window text, $hover_color, $active_color and $selected_color (:250-260); checked and
        // hovered or pressed the window text at FLAT_CHECKED_HOVER_ALPHA and
        // FLAT_CHECKED_PRESSED_ALPHA (:262-268).
        .rule(
            flat(WidgetState::NONE),
            [PartProp::Fill(Paint::None), PartProp::Shadows(None)],
        )
        .rules(where_lined(c, [flat(WidgetState::NONE)]), clear_line(c))
        .rules(
            where_lined(
                c,
                [
                    flat(WidgetState::HOVER).except(WidgetState::DISABLED),
                    flat(WidgetState::PRESSED).except(WidgetState::DISABLED),
                    flat(WidgetState::CHECKED),
                ],
            ),
            contrast_line(c),
        )
        .rule(
            flat(WidgetState::HOVER).except(WidgetState::DISABLED),
            [fill(layer_of(
                c.window_foreground,
                TOOLBAR_BUTTON_HOVER_ALPHA,
            ))],
        )
        .rule(
            flat(WidgetState::PRESSED).except(WidgetState::DISABLED),
            [fill(layer_of(
                c.window_foreground,
                TOOLBAR_BUTTON_PRESSED_ALPHA,
            ))],
        )
        .rule(
            flat(WidgetState::CHECKED),
            [fill(layer_of(
                c.window_foreground,
                TOOLBAR_BUTTON_CHECKED_ALPHA,
            ))],
        )
        .rule(
            flat(WidgetState::CHECKED | WidgetState::HOVER).except(WidgetState::DISABLED),
            [fill(
                c.window_foreground.mul_alpha(FLAT_CHECKED_HOVER_ALPHA),
            )],
        )
        .rule(
            flat(WidgetState::CHECKED | WidgetState::PRESSED).except(WidgetState::DISABLED),
            [fill(
                c.window_foreground.mul_alpha(FLAT_CHECKED_PRESSED_ALPHA),
            )],
        )
        .build();
    // `button.hover_text_color`, `active_text_color`: gnome.md 1.1: no hover or pressed rule sets
    // a text colour (_buttons.scss:35-55 at libadwaita 1.10.0); `checked_text_color`:
    // platform-facts.md (§2.3), "no :checked rule sets a label colour"; each stated for its state
    // (spec §2, `from_state`).
    // A flat button that is disabled and not checked is at 0.3 of its opacity (gnome.md 3.23).
    let flat_disabled = strongly_disabled(c.window_foreground);
    let rest_label = placed(
        button_label(typography, c.window_foreground),
        BUTTON_MIN_HEIGHT - 2.0 * BUTTON_PADDING_VERTICAL,
    );
    let label = RuleBuilder::new(rest_label)
        .rules(
            [
                RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
                RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
                RuleSelector::on(WidgetState::CHECKED),
            ],
            [TextProp::Color(c.window_foreground)],
        )
        .rule(
            primary(WidgetState::NONE),
            // `button.primary_text_color`: platform-facts.md (§2.3)
            [TextProp::Color(roles.accent.foreground)],
        )
        // Hovered, pressed and checked, the white text as at rest (gnome-rows.md GN-38, measured;
        // platform-facts.md (§2.3), `checked_text_color`: no `:checked` rule sets a colour), stated
        // after the rule at rest (spec §2, `from_state`).
        .rules(
            [
                primary(WidgetState::HOVER).except(WidgetState::DISABLED),
                primary(WidgetState::PRESSED).except(WidgetState::DISABLED),
                primary(WidgetState::CHECKED),
            ],
            // `button.primary_text_color`: platform-facts.md (§2.3)
            [TextProp::Color(roles.accent.foreground)],
        )
        // The destructive action's text, the error's standalone colour (gnome.md E11;
        // gnome-rows.md GN-38, measured: #c30000 light, #ff938c dark), hovered and pressed as at
        // rest, where only the fill changes.
        .rules(
            [
                destructive(WidgetState::NONE),
                destructive(WidgetState::HOVER).except(WidgetState::DISABLED),
                destructive(WidgetState::PRESSED).except(WidgetState::DISABLED),
            ],
            [TextProp::Color(c.error_standalone)],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            // `button.disabled_text_color`: platform-facts.md (§2.3, §2.1.3)
            [TextProp::Color(roles.disabled_text)],
        )
        // Disabled, the primary button's and the destructive one's label as at rest, stated for
        // DISABLED (spec §2, `from_state`): platform-facts.md (§2.1.6), `disabled_opacity`: "a
        // disabled widget keeps its normal colours"; §2.3, `disabled_text_color`: the font's
        // colour by the same opacity rule; gnome-black-box.md GN-51, "disabled: the button at
        // opacity 0.5".
        .rule(
            primary(WidgetState::DISABLED),
            // `button.disabled_text_color` of a primary button: platform-facts.md (§2.3)
            [TextProp::Color(roles.accent.foreground)],
        )
        .rule(
            destructive(WidgetState::DISABLED),
            [TextProp::Color(c.error_standalone)],
        )
        .rule(
            flat(WidgetState::DISABLED).except(WidgetState::CHECKED),
            [TextProp::Color(flat_disabled)],
        )
        .build();
    // The icon's 0.3 is its opacity, so that an icon in its own colours is as faint as one in the
    // text's: the button's whole look fades (gnome.md 3.23). An opacity stated for `DISABLED` is
    // the icon's own disabled look, which `button.disabled_opacity` does not fade again.
    let icon = RuleBuilder::new(IconStyle::default())
        // `button.icon` size: gnome-rows.md GN-38, GN-91.13 (measured): 16, alone and with a text
        .base([IconProp::Size(ICON_SMALL)])
        .rule(
            flat(WidgetState::DISABLED).except(WidgetState::CHECKED),
            [
                IconProp::Color(c.window_foreground),
                IconProp::Opacity(STRONG_DISABLED_OPACITY),
            ],
        )
        .build();
    let mut button = ButtonWidget::new(
        WidgetOrigin::Native,
        body,
        label,
        icon,
        BUTTON_ICON_TEXT_GAP,
        // `button.disabled_opacity`: platform-facts.md (§2.3, §2.1.6)
        Some(roles.disabled_opacity),
    );
    // `button.interaction`: gnome-rows.md GN-89.25, GN-89.26 (measured): GTK's buttons, check
    // boxes, switches and toggles
    button.interaction = Some(ButtonInteraction::GtkButton);
    // `button.takes_tab`: gnome-rows.md GN-84.13, GN-92.6 (measured): Tab gives the focus to a button
    // and to a slider
    button.takes_tab = Some(true);
    button
}

/// The box of a check box or the circle of a radio button, which 0.7.2's
/// `checkbox.*` serves both: unchecked its outline alone, with no fill, no
/// shadow, padded; unchecked under the pointer, the hover outline; checked,
/// the accent (0.7.2: `checkbox.checked_background` is
/// `defaults.accent_color` where unstated) with no outline (`box-shadow:
/// none`, _checks.scss:52-56 at libadwaita 1.10.0; the outline is the inset
/// box-shadow, :27), hovered and pressed libadwaita's layers over it
/// ([`checked_layers`]). Disabled, as at rest: a disabled check is its
/// enabled self at the disabled opacity (`check:disabled, radio:disabled`
/// change no colour, _checks.scss:62-64). Its colours change along
/// [`STATE_TRANSITION`]; the focus ring is the container's ([`check_container`]).
fn indicator(
    c: &SchemeColors,
    roles: &ColorRoles,
    motion: Motion,
) -> RuleBuilder<PartStyle, PartProp> {
    let [checked_hover, checked_pressed] = checked_layers(roles);
    RuleBuilder::new(PartStyle::default())
        .base([
            // `checkbox.unchecked_background`: gnome.md 1.16: an unchecked indicator sets only
            // its box-shadow (_checks.scss:20-40 at libadwaita 1.10.0); gnome-rows.md GN-41
            // (measured)
            PartProp::Fill(Paint::None),
            stroke(CHECKBOX_OUTLINE_WIDTH, c.frame),
            // `checkbox.border.shadow_enabled`: platform-facts.md §2.5 border.shadow_enabled: no
            // shadow
            PartProp::Shadows(None),
            PartProp::Padding(Edges::symmetric(
                CHECKBOX_PADDING_VERTICAL,
                CHECKBOX_PADDING_HORIZONTAL,
            )),
            PartProp::MinSize([Some(CHECKBOX_INDICATOR_SIZE); 2]),
            PartProp::MaxSize([Some(CHECKBOX_INDICATOR_SIZE); 2]),
            // `checkbox.indicator`, `radio.indicator` focus: gnome-rows.md GN-15 (measured): the
            // ring is round the box and its label, none round the box
            PartProp::Focus(None),
            // `checkbox.indicator`, `radio.indicator` transition: gnome-rows.md GN-92.8, GN-92.9
            // (measured); gnome.md E118
            PartProp::Transition(Some(transition(STATE_TRANSITION, motion))),
        ])
        // An unchecked check or radio under the pointer: its outline $trough_hover_color, no fill,
        // as at rest, `&:not(:checked):not(:indeterminate) { &:hover { box-shadow: inset 0 0 0
        // 2px $trough_hover_color; } }` (_checks.scss:33-40 at libadwaita 1.10.0), where 0.7.2
        // filled it with an uncited `button_hover`; the rest fill stated for HOVER (spec §2,
        // `from_state`); a checked one keeps its checked look.
        .rule(
            RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
            [PartProp::Fill(Paint::None)],
        )
        .rule(
            RuleSelector::on(WidgetState::HOVER)
                .except(WidgetState::DISABLED)
                .except(WidgetState::CHECKED),
            [stroke(
                CHECKBOX_OUTLINE_WIDTH,
                layer_of(c.window_foreground, c.contrast.check_outline_hover),
            )],
        )
        .rule(
            RuleSelector::on(WidgetState::CHECKED),
            // `checkbox.checked_background`: platform-facts.md (§2.5)
            [fill(roles.accent.fill), PartProp::Stroke(Stroke::None)],
        )
        .rule(
            RuleSelector::on(WidgetState::HOVER | WidgetState::CHECKED)
                .except(WidgetState::DISABLED),
            [fill(checked_hover)],
        )
        .rule(
            RuleSelector::on(WidgetState::PRESSED | WidgetState::CHECKED)
                .except(WidgetState::DISABLED),
            [fill(checked_pressed)],
        )
        // Disabled, the fill as at rest, stated for DISABLED (spec §2, `from_state`): `check,
        // radio { &:disabled { filter: Opacity(var(--disabled-opacity)); } }` fades the control and
        // changes no colour (_checks.scss:20, :62-64 at libadwaita 1.10.0); a checked one keeps
        // its checked fill.
        .rule(
            RuleSelector::on(WidgetState::DISABLED).except(WidgetState::CHECKED),
            [PartProp::Fill(Paint::None)],
        )
        // An unchecked check or radio pressed: $trough_active_color and no outline, one rule for
        // both (_checks.scss:42-44 at libadwaita 1.10.0; gnome.md 3.16). A checked one keeps its
        // checked look.
        .rule(
            RuleSelector::on(WidgetState::PRESSED)
                .except(WidgetState::DISABLED)
                .except(WidgetState::CHECKED),
            [
                fill(layer_of(c.window_foreground, c.contrast.check_pressed)),
                PartProp::Stroke(Stroke::None),
            ],
        )
}

/// libadwaita's layers over a checked or mixed check, radio or switch,
/// laid over the accent's fill as the state's whole fill (spec §6, step 2):
/// hovered, `currentColor`, the accent's text (`color:
/// var(--accent-fg-color)`), at [`CHECKED_HOVER_LAYER_ALPHA`]; pressed,
/// [`CHECKED_PRESSED_LAYER`] (`&:checked, &:indeterminate { &:hover {
/// background-image: … } &:active { … } }`, _checks.scss:52-59;
/// `&:checked`, _switch.scss:41-46 at libadwaita 1.10.0).
fn checked_layers(roles: &ColorRoles) -> [Color; 2] {
    // `checkbox.checked_background`, `switch.checked_background` under the layer:
    // platform-facts.md (§2.5, §2.21)
    [
        roles
            .accent
            .foreground
            .mul_alpha(CHECKED_HOVER_LAYER_ALPHA)
            // `checkbox.checked_background`: platform-facts.md (§2.5)
            .composite_over(roles.accent.fill),
        CHECKED_PRESSED_LAYER.composite_over(roles.accent.fill),
    ]
}

/// The label of a check box or a radio button: the UI font in its colour;
/// disabled, the disabled text's colour (0.7.2: `checkbox.disabled_text_color`
/// is `defaults.disabled_text_color` where unstated).
fn check_label(roles: &ColorRoles, typography: &Typography) -> RuleSet<TextStyle, TextProp> {
    let content = CHECK_CONTAINER_MIN_HEIGHT - 2.0 * CHECK_CONTAINER_PADDING;
    RuleBuilder::new(placed(label(&typography.body, None), content))
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            // `checkbox.disabled_text_color`: platform-facts.md (§2.5, §2.1.3)
            [TextProp::Color(roles.disabled_text)],
        )
        .build()
}

/// The box of a whole check box or radio button, its indicator and its label
/// together: no fill, corners of `radius`, padded, of a least height, the
/// focus ring inside its edge.
fn check_container(
    roles: &ColorRoles,
    radius: f32,
    motion: Motion,
) -> RuleSet<PartStyle, PartProp> {
    RuleBuilder::new(PartStyle::default())
        .base([
            corners(radius),
            PartProp::Padding(Edges::all(CHECK_CONTAINER_PADDING)),
            PartProp::MinSize([None, Some(CHECK_CONTAINER_MIN_HEIGHT)]),
            focus_ring(roles, FOCUS_RING_OFFSET, motion),
        ])
        .build()
}

/// The check box: [`indicator`] with its corners, a check mark in the
/// accent's text colour (0.7.2: `checkbox.indicator_color` is
/// `defaults.accent_text_color` where unstated), [`check_label`], both in
/// [`check_container`].
fn checkbox(
    c: &SchemeColors,
    roles: &ColorRoles,
    typography: &Typography,
    motion: Motion,
) -> CheckboxWidget {
    // Hovered, pressed and disabled, the mark as at rest: a checked or mixed check's `color:
    // var(--accent-fg-color)` holds in every state, :hover and :active lay a layer over the box,
    // not the mark, and :disabled changes no colour, only the control's opacity
    // (_checks.scss:52-64, :70, :80 at libadwaita 1.10.0).
    let checkmark = RuleBuilder::new(IconStyle::default())
        .base([
            // The mark's square is the box (fits.md M1, M2).
            IconProp::Size(CHECKBOX_INDICATOR_SIZE),
            // `checkbox.indicator_color`: platform-facts.md (§2.5)
            IconProp::Color(roles.accent.foreground),
            IconProp::StrokeWidth(Some(CHECK_MARK_STROKE_WIDTH)),
        ])
        .rules(
            [
                RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
                RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
                RuleSelector::on(WidgetState::DISABLED),
            ],
            // `checkbox.indicator_color`: platform-facts.md (§2.5)
            [IconProp::Color(roles.accent.foreground)],
        )
        .build();
    // A mixed box is drawn as a checked one, the accent with no outline, hovered and pressed under
    // the checked one's layers, in every state (`&:checked, &:indeterminate`, _checks.scss:52-59).
    let [checked_hover, checked_pressed] = checked_layers(roles);
    let indicator = indicator(c, roles, motion)
        .base([corners(CHECKBOX_CORNER_RADIUS)])
        .rule(
            RuleSelector::on(WidgetState::INDETERMINATE),
            // `checkbox.checked_background`: platform-facts.md (§2.5), a mixed box as a checked one
            // (_checks.scss:52-54 at libadwaita 1.10.0)
            [fill(roles.accent.fill), PartProp::Stroke(Stroke::None)],
        )
        .rule(
            RuleSelector::on(WidgetState::HOVER | WidgetState::INDETERMINATE)
                .except(WidgetState::DISABLED),
            [fill(checked_hover)],
        )
        .rule(
            RuleSelector::on(WidgetState::PRESSED | WidgetState::INDETERMINATE)
                .except(WidgetState::DISABLED),
            [fill(checked_pressed)],
        )
        .build();
    CheckboxWidget::new(
        WidgetOrigin::Native,
        indicator,
        checkmark,
        check_label(roles, typography),
        check_container(roles, CHECKBOX_CONTAINER_RADIUS, motion),
        CHECKBOX_LABEL_GAP,
        // `checkbox.disabled_opacity`: platform-facts.md (§2.5, §2.1.6)
        Some(roles.disabled_opacity),
    )
}

/// The radio button: [`indicator`] (0.7.2 states no corners for it), a dot
/// in the accent's text colour (`checkbox.indicator_color`), [`check_label`],
/// both in [`check_container`].
fn radio(
    c: &SchemeColors,
    roles: &ColorRoles,
    typography: &Typography,
    motion: Motion,
) -> RadioWidget {
    // Hovered, pressed and disabled, the dot as at rest, as the check box's mark: a checked
    // radio's `color: var(--accent-fg-color)` holds in every state, :hover and :active lay a layer
    // over the circle, not the dot, and :disabled changes no colour, only the control's opacity
    // (_checks.scss:52-64, :76 at libadwaita 1.10.0).
    let dot = RuleBuilder::new(PartStyle::default())
        .base([
            // `checkbox.indicator_color`: platform-facts.md (§2.5), a radio button's dot
            fill(roles.accent.foreground),
            PartProp::MinSize([Some(RADIO_DOT_SIZE); 2]),
            PartProp::MaxSize([Some(RADIO_DOT_SIZE); 2]),
            // `radio.dot` transition: gnome-rows.md GN-92.8 (measured): whole in the first frame,
            // gone in the first frame, while the circle behind it changes over 200 ms; so no
            // `radio.dot_reveal`
            PartProp::Transition(Some(NO_TRANSITION)),
        ])
        .rules(
            [
                RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
                RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
                RuleSelector::on(WidgetState::DISABLED),
            ],
            // `checkbox.indicator_color`: platform-facts.md (§2.5), a radio button's dot
            [fill(roles.accent.foreground)],
        )
        .build();
    RadioWidget::new(
        WidgetOrigin::Native,
        indicator(c, roles, motion).build(),
        dot,
        check_label(roles, typography),
        check_container(roles, RADIO_CONTAINER_RADIUS, motion),
        CHECKBOX_LABEL_GAP,
        // `checkbox.disabled_opacity` of a radio button: platform-facts.md (§2.5, §2.1.6)
        Some(roles.disabled_opacity),
    )
}

/// The list or table view: the view's background, square, with no outline
/// and no shadow (gnome.md 1.24); rows padded
/// (spec §5, `L4`), a table's more above and below, an alternate row with no fill of its own (GN-49); the highlight's hovered and
/// selected fills (0.7.2: `list.selection_background` and
/// `selection_text_color` are the selection's where unstated); the window's
/// text, which a hovered row keeps (`list.hover_text_color`), the selection's
/// text on a selected row, disabled or not, and the disabled text's colour on
/// another disabled one (0.7.2: `list.disabled_text_color` is
/// `defaults.disabled_text_color` where unstated); headers in the view's background, hovered and
/// pressed under a button's layers, of a stated
/// height, their label small, bold and faint, stronger hovered and pressed; the grid
/// in the default border colour (0.7.2: `list.grid_color` is
/// `defaults.border.color` where unstated), not shown as made (GN-49). 0.7.2 states no row height
/// ("sizes to content") and no header separator.
/// Where the selection is the accent's tint (`tinted`, no palette's own
/// colour), a selected row's grows stronger hovered and pressed.
fn list(
    c: &SchemeColors,
    roles: &ColorRoles,
    typography: &Typography,
    tinted: bool,
    motion: Motion,
) -> ListWidget {
    let container = RuleBuilder::new(PartStyle::default())
        // `list.border`: gnome.md 1.24: `border-color` alone, no width, style, radius or shadow
        // (_lists.scss:5-38 at libadwaita 1.10.0)
        .base([
            fill(c.view_background),
            PartProp::Stroke(Stroke::None),
            PartProp::Corners(Corners::NONE),
            PartProp::Shadows(None),
            // `list.container` padding, focus: gnome-rows.md GN-91.7, GN-15 (measured): the rows
            // reach the list's edges, the ring is on a row
            PartProp::Padding(Edges::ZERO),
            PartProp::Focus(None),
        ])
        .build();
    let table = RuleSelector::on(WidgetState::NONE).matcher(ListMatcher {
        variant: Some(ListVariant::Table),
        alternate: None,
    });
    let alternate = RuleSelector::on(WidgetState::NONE).matcher(ListMatcher {
        variant: None,
        alternate: Some(true),
    });
    let row = RuleBuilder::new(PartStyle::default())
        .base([
            PartProp::Padding(Edges::symmetric(
                LIST_ROW_PADDING_VERTICAL,
                LIST_ROW_PADDING_HORIZONTAL,
            )),
            // `list.row` focus: gnome-rows.md GN-15, GN-91.7 (measured): inside the row, square
            PartProp::Corners(Corners::NONE),
            focus_ring(roles, FOCUS_RING_OFFSET, motion),
        ])
        // `list.alternate_row_background`: gnome-black-box.md GN-49, read again from its dumps
        // (`columnview__rest` and `listbox_plain__rest`, light and dark, both runs): no row of a
        // `GtkColumnView` or a `GtkListBox` has a fill but the selected one's, the accent at 25 %
        // over the view; no stripe (0.7.2's #f5f5f5 / #2a2a2e had no source)
        .rule(alternate, [PartProp::Fill(Paint::None)])
        .rule(
            table,
            [PartProp::Padding(Edges::symmetric(
                TABLE_ROW_PADDING_VERTICAL,
                TABLE_ROW_PADDING_HORIZONTAL,
            ))],
        )
        .build();
    let highlight = RuleBuilder::new(PartStyle::default())
        .base([
            // `list.highlight` stroke, corners, margin: gnome-rows.md GN-91.7 (measured): the row's
            // whole box, square, with no line, under high contrast too
            PartProp::Stroke(Stroke::None),
            PartProp::Corners(Corners::NONE),
            PartProp::Margin(Edges::ZERO),
            // `list.highlight` transition: gnome-rows.md GN-30, GN-73 (measured): in one frame
            PartProp::Transition(Some(NO_TRANSITION)),
        ])
        .rule(
            RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
            [fill(layer_of(c.window_foreground, VIEW_HOVER_ALPHA))],
        )
        // `row.activatable:active`: $view_active_color (_lists.scss:75-78 at libadwaita 1.10.0).
        .rule(
            RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
            [fill(c.view_active)],
        )
        .rule(
            RuleSelector::on(WidgetState::SELECTED),
            // `list.selection_background`: platform-facts.md (§2.15), gnome.md 1.6
            [fill(roles.selection.background)],
        )
        // Selected and hovered or pressed: gnome.md 3.7; a palette's selection, which its slot
        // states whole, keeps its colour.
        .rules(
            tinted.then(|| {
                RuleSelector::on(WidgetState::SELECTED | WidgetState::HOVER)
                    .except(WidgetState::DISABLED)
            }),
            [fill(translucent(c.accent, SELECTION_HOVER_ALPHA))],
        )
        .rules(
            tinted.then(|| {
                RuleSelector::on(WidgetState::SELECTED | WidgetState::PRESSED)
                    .except(WidgetState::DISABLED)
            }),
            [fill(translucent(c.accent, SELECTION_PRESSED_ALPHA))],
        )
        .build();
    // `list.hover_text_color`: gnome.md 1.1: a row's :hover sets no text colour (_lists.scss:75-78
    // at libadwaita 1.10.0), stated for `HOVER` (spec §2, `from_state`), before the rules of the
    // states that replace it.
    let item_label = RuleBuilder::new(label(&typography.body, None))
        .rule(
            RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
            [TextProp::Color(typography.body.color)],
        )
        .rule(
            RuleSelector::on(WidgetState::SELECTED),
            // `list.selection_text_color`: platform-facts.md (§2.15), gnome.md 1.6
            [TextProp::Color(roles.selection.foreground)],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            // `list.disabled_text_color`: platform-facts.md (§2.15, §2.1.3)
            [TextProp::Color(roles.disabled_text)],
        )
        // Disabled, a selected row's label as enabled: platform-facts.md (§2.1.6),
        // `disabled_opacity`: "a disabled widget keeps its normal colours", at that opacity.
        .rule(
            RuleSelector::on(WidgetState::SELECTED | WidgetState::DISABLED),
            [TextProp::Color(roles.selection.foreground)],
        )
        .build();
    // `list.header` hovered and pressed: gnome-rows.md GN-92.5 (measured): the title's whole box,
    // square, filled with the text at 15 %, pressed 30 % (#0000061f, #0000063d / #ffffff26,
    // #ffffff4d), the button's layers; laid here over the view, the title's fill at rest
    let over_view =
        |alpha: f32| fill(layer_of(c.window_foreground, alpha).composite_over(c.view_background));
    let header = RuleBuilder::new(PartStyle::default())
        .base([
            fill(c.view_background),
            PartProp::MinSize([None, Some(LIST_HEADER_HEIGHT)]),
            // `list.header` padding, stroke: gnome-rows.md GN-91.3 (measured): no line round a title
            // or under the header
            PartProp::Padding(Edges::symmetric(
                LIST_HEADER_PADDING_VERTICAL,
                LIST_HEADER_PADDING_HORIZONTAL,
            )),
            PartProp::Stroke(Stroke::None),
            // `list.header` transition: gnome-rows.md GN-92.5 (measured); the title's text changes
            // in one frame
            PartProp::Transition(Some(transition(STATE_TRANSITION, motion))),
        ])
        .rule(
            RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
            [over_view(BUTTON_HOVER_ALPHA)],
        )
        .rule(
            RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
            [over_view(BUTTON_PRESSED_ALPHA)],
        )
        .build();
    // `list.header_font`: gnome.md 3.15: a column title is the text at 40 %, hovered 70 %, pressed
    // 100 %, at 82 % of the size, bold (_column-view.scss:27-48, _labels.scss:64-67 at libadwaita
    // 1.10.0); gnome-rows.md GN-49 (measured): Bold 9.02 pt, #00000652
    let mut header_text = label(
        &typography.body,
        Some(layer_of(c.window_foreground, c.contrast.list_header)),
    );
    header_text.size_px *= CAPTION_FACTOR;
    header_text.defined_size = header_text
        .defined_size
        .map(|size| scaled(size, CAPTION_FACTOR));
    header_text.weight = HEADLINE_WEIGHT;
    // `list.header_label` line height: gnome-rows.md GN-91.3 (measured): the body's size
    header_text.line_height = typography.body.size_px;
    header_text.stated |= TextStated::WEIGHT | TextStated::LINE_HEIGHT;
    let header_text = placed(
        header_text,
        LIST_HEADER_HEIGHT - 2.0 * LIST_HEADER_PADDING_VERTICAL,
    );
    let header_label = RuleBuilder::new(header_text)
        .rule(
            RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
            [TextProp::Color(layer_of(
                c.window_foreground,
                LIST_HEADER_HOVER_ALPHA,
            ))],
        )
        .rule(
            RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
            [TextProp::Color(c.window_foreground)],
        )
        .build();
    let mut list = ListWidget::new(
        WidgetOrigin::Native,
        container,
        row,
        highlight,
        item_label,
        header,
        header_label,
        // `list.header_separator`: gnome-rows.md GN-91.3 (measured): transparent
        RuleBuilder::new(PartStyle::default())
            .base([PartProp::Fill(Paint::None)])
            .build(),
        c.window_border,
    );
    // `list.grid_shown`: gnome-black-box.md GN-49 (measured; read again from its dumps in core
    // round 74): a `GtkColumnView` with `show-row-separators` and `show-column-separators` at their
    // defaults draws no line between its rows and none between its columns (the column's 1 px side
    // transparent), light and dark, both runs; the lines come only when the two are set
    list.grid_shown = Some(false);
    // `list.alternate_rows`: gnome-black-box.md GN-49, read again from its dumps (core round 75:
    // `columnview__rest` and `listbox_plain__rest`, light and dark, both runs): no row of either
    // view has a fill but the selected one's, so neither alternates its rows
    list.alternate_rows = Some(false);
    list.icon_size = Some(LIST_ICON_SIZE);
    list.icon_inset = Some(LIST_ICON_INSET);
    list.icon_text_gap = Some(LIST_ICON_TEXT_GAP);
    list.item_icon = RuleBuilder::new(IconStyle::default())
        .base([IconProp::Size(LIST_ICON_SIZE)])
        .build();
    list.sort_arrow = RuleBuilder::new(IconStyle::default())
        .base([
            IconProp::Size(LIST_ICON_SIZE),
            IconProp::Color(layer_of(c.window_foreground, c.contrast.sort_arrow)),
            IconProp::StrokeWidth(Some(ARROW_STROKE_WIDTH)),
        ])
        .build();
    // `list.rows_end_at_last_column`: gnome.md E58; GN-85's test `columnview` (measured): the rows,
    // the selection and the header end at the last column's far edge, in both directions
    list.rows_end_at_last_column = Some(true);
    // `list.ascending_arrow_up`: measured/gnome.md, the sheet's `columnview__sorted_asc`
    list.ascending_arrow_up = Some(true);
    // `list.interaction`: gnome.md E35; gnome-rows.md GN-29 (measured): GTK's list box, which the
    // variant says for lists alone: no row reads the keys of a table
    list.interaction = Some(ListInteraction::GtkListBox);
    list
}

/// The parts `builder` sizes across their orientation: `thickness` wide on a
/// vertical bar and tall on a horizontal one.
fn across(
    builder: RuleBuilder<PartStyle, PartProp>,
    thickness: f32,
) -> RuleBuilder<PartStyle, PartProp> {
    across_on(builder, RuleSelector::on(WidgetState::NONE), thickness)
}

/// [`across`] where `selector` holds.
fn across_on(
    builder: RuleBuilder<PartStyle, PartProp>,
    selector: RuleSelector,
    thickness: f32,
) -> RuleBuilder<PartStyle, PartProp> {
    builder
        .rule(
            selector.orientation(Orientation::Vertical),
            [
                PartProp::MinSize([Some(thickness), None]),
                PartProp::MaxSize([Some(thickness), None]),
            ],
        )
        .rule(
            selector.orientation(Orientation::Horizontal),
            [
                PartProp::MinSize([None, Some(thickness)]),
                PartProp::MaxSize([None, Some(thickness)]),
            ],
        )
}

/// The scroll bar: a groove with no fill and a handle in the window's text,
/// translucent, stronger hovered and pressed, each of an exact thickness
/// across the bar. It overlays the content where `overlay` (the system's
/// setting, else the preset's): it then is narrow until the pointer is on
/// it, its handle has a line round it and its groove a fill under the
/// pointer, as wide as the wide handle.
///
/// The handle stands in the middle of the groove's width, overlay or classic,
/// at rest and under the pointer, and runs to both ends of the groove, which
/// are as far from the view's in each.
fn scrollbar(
    c: &SchemeColors,
    overlay: bool,
    motion: Motion,
    direction: Direction,
) -> ScrollbarWidget {
    let layer = |alpha: f32| fill(layer_of(c.window_foreground, alpha));
    let hovered = || RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED);
    // `scrollbar.track_color`: gnome.md 3.11: no fill (_scrolling.scss:47-63 at libadwaita
    // 1.10.0); gnome-rows.md GN-45 (measured): a classic bar has none under the pointer either,
    // GN-84.19 (measured): an overlay bar's appears there.
    // An overlay bar is narrow until the pointer is on it, its handle too where the pointer is on
    // the groove alone (`HOVER_WITHIN`; GN-84.19), a classic one wide in every state.
    let on_the_bar = [
        WidgetState::HOVER_WITHIN,
        WidgetState::HOVER,
        WidgetState::PRESSED,
    ];
    let widened = |builder, narrow: f32, wide: f32| {
        if overlay {
            on_the_bar
                .into_iter()
                .fold(across(builder, narrow), |builder, state| {
                    let enabled = RuleSelector::on(state).except(WidgetState::DISABLED);
                    across_on(builder, enabled, wide)
                })
        } else {
            across(builder, wide)
        }
    };
    let track = widened(
        RuleBuilder::new(PartStyle::default()).base([
            PartProp::Fill(Paint::None),
            corners(SCROLLBAR_TROUGH_CORNER_RADIUS),
            // `scrollbar.track`, `scrollbar.thumb` stroke: gnome-rows.md GN-26, GN-84.19, GN-91.10
            // (measured): no line, an overlay bar's thumb's edge is the shadow below
            PartProp::Stroke(Stroke::None),
            PartProp::Transition(Some(transition(SCROLLBAR_TRANSITION, motion))),
        ]),
        SCROLLBAR_REST_GROOVE_WIDTH,
        SCROLLBAR_GROOVE_WIDTH,
    )
    .rules(
        [
            hovered(),
            RuleSelector::on(WidgetState::HOVER_WITHIN).except(WidgetState::DISABLED),
        ]
        .into_iter()
        .filter(|_| overlay),
        [layer(SCROLLBAR_TRACK_HOVER_ALPHA)],
    );
    let track = from_the_ends(track, SCROLLBAR_TROUGH_END_MARGIN).build();
    // The overlay handle's 1 px edge lies outside its fill, which alone is the thickness
    // gnome-rows.md GN-26 and GN-84.19 measured: a layer with a spread and no blur.
    let edge = overlay.then(|| {
        PartProp::Shadows(Some(Arc::from([ShadowLayer {
            offset_x: 0.0,
            offset_y: 0.0,
            blur: 0.0,
            spread: SCROLLBAR_THUMB_EDGE_WIDTH,
            color: c.scrollbar_thumb_edge,
            inset: false,
        }])))
    });
    let thumb = widened(
        RuleBuilder::with_exclusive(PartStyle::default(), PRESSED_HOVER)
            .base([
                layer(c.contrast.scroll_thumb),
                PartProp::Stroke(Stroke::None),
                corners(SCROLLBAR_THUMB_CORNER_RADIUS),
                PartProp::Transition(Some(transition(SCROLLBAR_TRANSITION, motion))),
            ])
            .base(edge),
        SCROLLBAR_REST_THUMB_WIDTH,
        SCROLLBAR_THUMB_WIDTH,
    );
    let any = RuleSelector::on(WidgetState::NONE);
    let thumb = if overlay {
        let rest = from_the_edge(thumb, any, SCROLLBAR_REST_THUMB_MARGIN, direction);
        on_the_bar.into_iter().fold(rest, |thumb, state| {
            let enabled = RuleSelector::on(state).except(WidgetState::DISABLED);
            from_the_edge(thumb, enabled, SCROLLBAR_THUMB_MARGIN, direction)
        })
    } else {
        from_the_edge(thumb, any, SCROLLBAR_THUMB_MARGIN, direction)
    };
    let thumb = thumb
        .rule(hovered(), [layer(c.contrast.scroll_thumb_hover)])
        .rule(
            RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
            [layer(c.contrast.scroll_thumb_pressed)],
        )
        .build();
    let mut scrollbar = ScrollbarWidget::new(
        WidgetOrigin::Native,
        track,
        thumb,
        SCROLLBAR_MIN_THUMB_LENGTH,
        overlay,
    );
    scrollbar.track_painted_width = Some(SCROLLBAR_TROUGH_WIDTH);
    // `scrollbar.reveal`: gnome-rows.md GN-84.19 (measured): a wheel notch and a motion into the
    // list each show the bar
    scrollbar.reveal = Some(ScrollbarReveal::ScrollOrPointer);
    let comes_and_goes = Some(transition(SCROLLBAR_COMES_AND_GOES, motion));
    scrollbar.reveal_transition = comes_and_goes;
    scrollbar.hide_transition = comes_and_goes;
    scrollbar
}

/// The greatest width of a tooltip whose text is in `body`: the width of
/// [`TOOLTIP_MAX_DIGITS`] of the font's digits and the padding. `None` in
/// another font than the preset's, whose digits no source gives.
fn tooltip_max_width(body: &TextStyle) -> Option<f32> {
    (*body.family == *FONT_FAMILY).then(|| {
        let digit = (FONT_DIGIT_WIDTH * body.size_px).round();
        TOOLTIP_MAX_DIGITS * digit + 2.0 * TOOLTIP_PADDING_HORIZONTAL
    })
}

/// The tooltip: the tooltip's colours and its own outline, the default
/// corners (`resolve_border_inheritance`), padded, of a greatest width, with
/// no shadow; one goes before the next appears in its own place.
fn tooltip(
    c: &SchemeColors,
    roles: &ColorRoles,
    typography: &Typography,
    layout: &LayoutMetrics,
) -> TooltipWidget {
    let mut panel = PartStyle::default();
    // `tooltip.background_color`: platform-facts.md (§2.7), gnome.md 2.9
    for prop in roles.tooltip.background.map(fill).into_iter().chain([
        // `tooltip.border.corner_radius`: platform-facts.md (§2.7, §2.1.6), gnome.md 2.12
        corners(layout.corner_radius),
        PartProp::Padding(Edges::symmetric(
            TOOLTIP_PADDING_VERTICAL,
            TOOLTIP_PADDING_HORIZONTAL,
        )),
        PartProp::MaxSize([tooltip_max_width(&typography.body), None]),
        // `tooltip.border.line_width`: platform-facts.md (§2.7, §2.1.6), gnome.md 2.12
        stroke(layout.border_width, c.tooltip_border),
        // `tooltip.border.shadow_enabled`: gnome.md 1.25: box-shadow: none (_tooltip.scss:15 at
        // libadwaita 1.10.0)
        PartProp::Shadows(None),
        // `tooltip.panel` transition: gnome-rows.md GN-84.2 (measured); measured/gnome.md R2: there
        // in its first frame
        PartProp::Transition(Some(NO_TRANSITION)),
    ]) {
        panel.apply(&prop);
    }
    let mut tooltip = TooltipWidget::new(
        WidgetOrigin::Native,
        panel,
        // `tooltip.font.color`: platform-facts.md (§2.7), gnome.md 2.10
        label(&typography.body, roles.tooltip.foreground),
    );
    // `tooltip.glides`: gnome.md E65; gnome-rows.md GN-84.3 (measured): one goes, the next appears
    // in its own place
    tooltip.glides = Some(false);
    // `tooltip.dismissal`: gnome.md E147; gnome-rows.md GN-92.19 to GN-92.21 (measured): a press,
    // any key and the wheel close it, the window's focus does not
    tooltip.dismissal = Some(TooltipDismissal::GtkTooltip);
    tooltip
}

/// The window's title: the UI font at its weight (gnome.md 4.1), with the
/// title bar font `title_font` laid over it where an application states one
/// ([`laid_over`]); GNOME's reader states none.
fn window_title(
    typography: &Typography,
    title_font: Option<&OsFont>,
    units: FontUnits,
) -> TextStyle {
    let mut title = label(&typography.body, None);
    title.weight = WINDOW_TITLE_WEIGHT;
    placed(laid_over(title, title_font, units), HEADER_BAR_HEIGHT)
}

/// The window: its frame in the window's background (0.7.2:
/// `window.background_color` is `defaults.background_color` where unstated)
/// with a faint line inside its edge, the large corners
/// (`resolve_border_inheritance`) and its shadows, an inactive window's its
/// own; maximized or full screen, square with neither line nor shadow, the
/// title bar kept, and tiled, square with no shadow; the title bar in the window's background with no
/// outline, the active one in a palette's own colour where it states one;
/// each caption button a circle in the window's text, translucent, its icon
/// smaller, the title bar's `buttons` of them; its `title`
/// ([`window_title`]), centred. An inactive window's
/// title and caption buttons are at [`BACKDROP_OPACITY`].
fn window(
    c: &SchemeColors,
    roles: &ColorRoles,
    mut title: TextStyle,
    layout: &LayoutMetrics,
    buttons: CaptionLayout,
    active: bool,
    motion: Motion,
) -> WindowChrome {
    let mut frame = PartStyle::default();
    let mut frame_maximized = PartStyle::default();
    // `window.background_color`: platform-facts.md (§2.2, §2.1.3)
    if let Some(prop) = roles.window.background.map(fill) {
        frame.apply(&prop);
        frame_maximized.apply(&prop);
    }
    let outline = c.contrast.window_outline;
    let shadows = if active {
        shadows(&outlined(WINDOW_SHADOWS, outline))
    } else {
        shadows(&outlined(WINDOW_INACTIVE_SHADOWS, outline))
    };
    // `window.border.line_width`, `window.border.corner_radius`: platform-facts.md (§2.2, §2.1.6),
    // gnome.md 2.12
    for prop in [
        stroke(layout.border_width, c.window_inner_line),
        corners(layout.corner_radius_lg),
        shadows,
    ] {
        frame.apply(&prop);
    }
    // gnome.md E3, E72; measured/gnome.md GN-67 (measured): maximized and full screen no shadow,
    // no line and square corners
    for prop in [
        PartProp::Stroke(Stroke::None),
        PartProp::Corners(Corners::NONE),
        PartProp::Shadows(None),
    ] {
        frame_maximized.apply(&prop);
    }
    let (title_bar_fill, header_opacity) = if active {
        (c.title_bar_background.unwrap_or(c.window_background), 1.0)
    } else {
        (c.window_background, BACKDROP_OPACITY)
    };
    let header_text = |alpha: f32| layer_of(c.window_foreground, alpha * header_opacity);
    let mut title_bar = PartStyle::default();
    for prop in [
        fill(title_bar_fill),
        PartProp::Stroke(Stroke::None),
        PartProp::MinSize([None, Some(HEADER_BAR_HEIGHT)]),
    ] {
        title_bar.apply(&prop);
    }
    // `window.title_bar_maximized` corners: gnome.md E3, E72; measured/gnome.md GN-67 (measured)
    let mut title_bar_maximized = title_bar.clone();
    title_bar_maximized.apply(&PartProp::Corners(Corners::NONE));
    title.color = header_text(1.0);
    title.stated |= TextStated::COLOR;
    // `window.caption_button`, `window.caption_icon`: gnome.md E15; gnome-rows.md GN-19, GN-65,
    // GN-84.9 (measured): every button alike, the circle 24 in its 34 x 34 box; under high contrast
    // the line inside it (GN-88.3, measured); the window's icon, which a header bar has none of,
    // states nothing
    let every_button = |state: WidgetState| {
        [
            CaptionButtonKind::Minimize,
            CaptionButtonKind::Maximize,
            CaptionButtonKind::Restore,
            CaptionButtonKind::Close,
        ]
        .map(|kind| RuleSelector::on(state).matcher(Some(kind)))
    };
    let caption_button = RuleBuilder::with_exclusive(PartStyle::default(), PRESSED_HOVER)
        .rules(
            every_button(WidgetState::NONE),
            [
                fill(header_text(BUTTON_ALPHA)),
                PartProp::Stroke(c.contrast.control_line.map_or(Stroke::None, |alpha| {
                    Stroke::uniform(CONTROL_LINE_WIDTH, header_text(alpha))
                })),
                PartProp::Corners(Corners::pill()),
                PartProp::MinSize([Some(CAPTION_BUTTON_SIZE); 2]),
                PartProp::MaxSize([Some(CAPTION_BUTTON_SIZE); 2]),
                PartProp::Margin(Edges::all(CAPTION_BUTTON_MARGIN)),
                PartProp::Transition(Some(transition(STATE_TRANSITION, motion))),
            ],
        )
        .rules(
            every_button(WidgetState::HOVER).map(|button| button.except(WidgetState::DISABLED)),
            [fill(header_text(BUTTON_HOVER_ALPHA))],
        )
        .rules(
            every_button(WidgetState::PRESSED).map(|button| button.except(WidgetState::DISABLED)),
            [fill(header_text(BUTTON_PRESSED_ALPHA))],
        )
        .build();
    let caption_icon = RuleBuilder::new(IconStyle::default())
        .rules(
            every_button(WidgetState::NONE),
            [
                IconProp::Size(CAPTION_ICON_SIZE),
                IconProp::Color(header_text(1.0)),
            ],
        )
        .build();
    let mut window = WindowChrome::new(
        WidgetOrigin::Native,
        Some(buttons),
        frame,
        frame_maximized,
        title_bar,
        title_bar_maximized,
        PartStyle::default(),
        title,
        caption_button,
        caption_icon,
    );
    // `window.tiled`, `window.fullscreen_title_bar`: gnome.md E16; measured/gnome.md GN-67
    // (measured): no shadow and square, one line of #0000061f 1 wide round the frame, outside it,
    // and none inside; the header bar stays in full screen
    let mut tiled = TiledFrame::new(false, true);
    tiled.line = Some(Stroke::uniform(TILED_LINE_WIDTH, TILED_LINE_COLOR));
    tiled.line_inset = Some(-0.5 * TILED_LINE_WIDTH);
    window.tiled = Some(tiled);
    // `window.inactive_content_opacity`: measured/gnome.md R13; gnome-rows.md GN-5, GN-66
    // (measured): the header bar's whole content at 0.5
    window.inactive_content_opacity = Some(BACKDROP_OPACITY);
    window.fullscreen_title_bar = Some(true);
    // `window.title_align`: gnome-rows.md GN-20 (measured): the title centred
    window.title_align = Some(TitleAlign::Center);
    window
}

/// The text field's box: `$button_color` with no outline at rest, in the
/// default border colour; the default corners; no shadow; padded, of a least
/// height; focused, the outline in the focus ring's colour
/// (`input.focus_border_color`); under high contrast, a line inside its edge
/// in every state.
fn input_field(
    c: &SchemeColors,
    roles: &ColorRoles,
    layout: &LayoutMetrics,
    motion: Motion,
) -> RuleSet<PartStyle, PartProp, Option<InputVariant>> {
    // `input.background_color`: platform-facts.md §2.4 background_color: an entry fills with
    // $button_color, `color-mix(in srgb, currentColor 10%, transparent)` (_entries.scss:9,
    // _buttons.scss:1 at libadwaita 1.10.0), the window text at BUTTON_ALPHA, translucent over
    // what lies behind as libadwaita's `background-color` is, where 0.7.2 stated it laid over the
    // window.
    let ring = entry_ring(roles, motion);
    let outline = || control_outline(c, roles, INPUT_BORDER_WIDTH);
    RuleBuilder::new(PartStyle::default())
        .base([
            fill(c.window_foreground.mul_alpha(BUTTON_ALPHA)),
            PartProp::Focus(Some(Arc::new(ring))),
        ])
        .base(outline())
        .base([
            // `input.border.corner_radius`: platform-facts.md (§2.4, §2.1.6), gnome.md 2.12
            corners(layout.corner_radius),
            // `input.border.shadow_enabled`: platform-facts.md §2.4 border.shadow_enabled: no shadow
            PartProp::Shadows(None),
            PartProp::Padding(c.beside_control_line(Edges::symmetric(
                INPUT_PADDING_VERTICAL,
                INPUT_PADDING_HORIZONTAL,
            ))),
            PartProp::MinSize([None, Some(INPUT_MIN_HEIGHT)]),
        ])
        // Hovered and pressed, the outline as at rest: an entry has no :hover or :active rule
        // (_entries.scss:1-60 at libadwaita 1.10.0); the click focuses it, and its focus ring is
        // FOCUSED's (:focus-within, _entries.scss:17; _drawing.scss:12-22).
        .rules(
            outline().into_iter().flat_map(|_| {
                [
                    RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
                    RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
                ]
            }),
            outline(),
        )
        // Under high contrast the line stays beside the ring (the sheet's `entry__focus`).
        .rule(
            RuleSelector::on(WidgetState::FOCUSED),
            // `input.focus_border_color`: platform-facts.md (§2.4, §2.1.5)
            [contrast_line(c).unwrap_or_else(|| stroke(INPUT_BORDER_WIDTH, roles.focus_ring))],
        )
        .build()
}

/// The text field ([`input`] in [`input_field`]'s box): its ring shown after
/// a click too; a number field's step buttons in a row, minus before plus,
/// which the wheel steps too; typing leaves the caret's blink alone.
fn text_field(
    c: &SchemeColors,
    roles: &ColorRoles,
    typography: &Typography,
    layout: &LayoutMetrics,
    motion: Motion,
) -> InputWidget {
    let mut field = input(
        c,
        roles,
        typography,
        input_field(c, roles, layout, motion),
        INPUT_MIN_HEIGHT - 2.0 * INPUT_PADDING_VERTICAL,
    );
    // `input.step_buttons`, `input.step_button`, `input.step_arrow`, `input.wheel_steps`: gnome.md
    // E22; gnome-rows.md GN-39, GN-23, GN-83.21, GN-89.31 (measured): two 33 x 34 buttons at the
    // field's end, a line of fg 10 % at the start of each, hovered a fill of fg 10 %, icons 16 in
    // the text's colour; a notch steps by 1. At a bound that one button is at 0.3, its line and its
    // icon; in a disabled field both are, and the field's own opacity comes over them.
    field.step_buttons = Some(StepButtons::Row {
        inset: 0.0,
        button_width: STEP_BUTTON_WIDTH,
        button_height: INPUT_MIN_HEIGHT,
    });
    // Under high contrast the lines at fg 50 % (gnome.md E29; the sheet's `spin__*`, measured).
    let line = layer_of(c.window_foreground, c.contrast.step_line);
    field.step_button = RuleBuilder::new(PartStyle::default())
        .base([
            PartProp::Fill(Paint::None),
            left_line(STEP_BUTTON_LINE_WIDTH, line),
        ])
        .rule(
            RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
            [fill(layer_of(c.window_foreground, BUTTON_ALPHA))],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [PartProp::Opacity(STRONG_DISABLED_OPACITY)],
        )
        .build();
    field.step_arrow = RuleBuilder::new(IconStyle::default())
        .base([
            IconProp::Size(ICON_SMALL),
            IconProp::Color(c.window_foreground),
        ])
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [IconProp::Opacity(STRONG_DISABLED_OPACITY)],
        )
        .build();
    field.wheel_steps = Some(true);
    // `input.interaction`: gnome-rows.md GN-23, GN-83.21 (measured): GTK's entry and spin button
    field.interaction = Some(InputInteraction::GtkEntry);
    // `input.caret_typing`: gnome-rows.md GN-34, GN-74, GN-86.7 (measured); measured/gnome.md R12
    field.caret_typing = Some(CaretTyping::Unaffected);
    field
}

/// The text area's box: the view's background, square, with no outline, no
/// shadow and no focus ring of its own, in every state.
fn text_area_field(c: &SchemeColors) -> RuleSet<PartStyle, PartProp, Option<InputVariant>> {
    RuleBuilder::new(PartStyle::default())
        // `text_area.background_color`, `text_area.border`: gnome.md 3.17: a text view is a
        // `.view` (gtktextview.c:1999 at GTK 4.24.1), which fills var(--view-bg-color) and draws
        // no frame (_views.scss:1-4, :20-45 at libadwaita 1.10.0); gnome-rows.md GN-40 (measured):
        // #ffffff / #1d1d20, no frame and no ring when focused
        .base([
            fill(c.view_background),
            PartProp::Stroke(Stroke::None),
            PartProp::Corners(Corners::NONE),
            PartProp::Shadows(None),
            PartProp::Padding(Edges::symmetric(
                TEXT_AREA_PADDING_VERTICAL,
                TEXT_AREA_PADDING_HORIZONTAL,
            )),
            PartProp::Focus(None),
        ])
        .build()
}

/// The text field, and the text area, in the box `field` ([`input_field`],
/// [`text_area_field`]), which gives a line `content_height`: the window's
/// text, the disabled text's colour when
/// disabled (0.7.2: `input.disabled_text_color` is
/// `defaults.disabled_text_color` where unstated); the placeholder the
/// window's text dimmed.
fn input(
    c: &SchemeColors,
    roles: &ColorRoles,
    typography: &Typography,
    field: RuleSet<PartStyle, PartProp, Option<InputVariant>>,
    content_height: f32,
) -> InputWidget {
    let line = placed(
        label(&typography.body, Some(c.window_foreground)),
        content_height,
    );
    let placeholder = RuleBuilder::new(TextStyle::default())
        .base([TextProp::Color(layer_of(
            c.window_foreground,
            c.contrast.dim,
        ))])
        .base(line.centre_baseline.map(TextProp::CentreBaseline))
        .base(line.line_gap.map(TextProp::LineGap))
        .build();
    // Hovered and pressed, the text as at rest: an entry has no :hover or :active rule of its
    // own, only its icons' opacity (_entries.scss:1-60 at libadwaita 1.10.0).
    let text = RuleBuilder::new(line)
        .rules(
            [
                RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
                RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
            ],
            [TextProp::Color(c.window_foreground)],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            // `input.disabled_text_color`: platform-facts.md (§2.4, §2.1.3)
            [TextProp::Color(roles.disabled_text)],
        )
        .build();
    InputWidget::new(
        WidgetOrigin::Native,
        field,
        text,
        placeholder,
        RuleBuilder::new(TextStyle::default()).build(),
        // `input.disabled_opacity`: platform-facts.md (§2.4, §2.1.6)
        Some(roles.disabled_opacity),
    )
}

/// The link: a transparent background, at rest and under the pointer; the
/// link colour (0.7.2: `link.font.color` is `defaults.link_color` where
/// unstated), visited and hovered its own, pressed as at rest, disabled the
/// window's text, faint; underlined.
fn link(c: &SchemeColors, roles: &ColorRoles, typography: &Typography) -> LinkWidget {
    let container = RuleBuilder::new(PartStyle::default())
        .base([fill(LINK_BACKGROUND)])
        .rule(
            RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
            [fill(LINK_BACKGROUND)],
        )
        .build();
    // `link.hover_text_color`: the constant's citation; `link.active_text_color`: gnome.md 1.3:
    // `:active` is the rest colour (_links.scss:15-17 at libadwaita 1.10.0), after the HOVER rule,
    // whose state a pressed link has too. `link.disabled_text_color`: measured/gnome.md R6:
    // a disabled link button's text is rgba(0,0,6,0.4) / rgba(255,255,255,0.5), the window's text
    // at the disabled opacity, under an opacity of 0.3; the model states a link no opacity, so its
    // colour is the two together. Each stated for its state (spec §2, `from_state`).
    let label = RuleBuilder::new(label(&typography.body, Some(roles.link)))
        .base([TextProp::Decoration(TextDecoration {
            kind: LINK_DECORATION,
            color: None,
            thickness: None,
        })])
        // `link.visited_text_color`: gnome.md 3.18; hovered and pressed a visited link's colour is
        // in no source, and takes the unvisited one's, as kde-breeze's does
        .rule(
            RuleSelector::on(WidgetState::VISITED),
            [TextProp::Color(c.link_visited)],
        )
        .rule(
            RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
            [TextProp::Color(c.link_hover)],
        )
        .rule(
            RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
            // `link.active_text_color`: platform-facts.md (§2.28), gnome.md 1.3
            [TextProp::Color(roles.link)],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [TextProp::Color(layer_of(
                c.window_foreground,
                // `link.disabled_text_color`: platform-facts.md (§2.28, §2.1.6)
                roles.disabled_opacity * STRONG_DISABLED_OPACITY,
            ))],
        )
        .build();
    LinkWidget::new(WidgetOrigin::Native, container, label)
}

/// The slider: a groove in the window's text, translucent, stronger hovered,
/// of an exact thickness, round at its ends, its filled part in the accent
/// (`slider.fill_color` is `defaults.accent_color` where unstated); the handle
/// round, in `$slider_color` and its hover colour, with no line, but a faint
/// edge and a shadow, disabled the edge alone; the tick marks in the window's
/// text, dimmed.
fn slider(c: &SchemeColors, roles: &ColorRoles, motion: Motion) -> SliderWidget {
    // `slider.track_color`: gnome.md 3.8: $trough_color, hovered $trough_hover_color
    // (_scale.scss:4, :62-64 at libadwaita 1.10.0); gnome-rows.md GN-43 (measured): fg 15 %,
    // hovered 20 %, pressed as hovered (the sheet's `scale__pressed`); under high contrast a line
    // inside its edge (gnome.md 1.37)
    let under_pointer = [WidgetState::HOVER, WidgetState::PRESSED]
        .map(|state| RuleSelector::on(state).except(WidgetState::DISABLED));
    let track = across(
        RuleBuilder::new(PartStyle::default())
            .base([
                fill(layer_of(c.window_foreground, c.contrast.trough)),
                // `slider.track`, `slider.active_track` stroke: gnome-rows.md GN-43, GN-91.10
                // (measured): none
                PartProp::Stroke(Stroke::None),
                corners(SLIDER_TRACK_HEIGHT / 2.0),
                // `slider.track`, `slider.active_track` transition: gnome-rows.md GN-92.6
                // (measured); gnome.md E118
                PartProp::Transition(Some(transition(STATE_TRANSITION, motion))),
            ])
            .base(contrast_line(c)),
        SLIDER_TRACK_HEIGHT,
    )
    .rules(
        under_pointer,
        [fill(layer_of(c.window_foreground, c.contrast.trough_hover))],
    )
    .build();
    // `slider.active_track` hovered and pressed: white at 10 % over the accent, the checked check's
    // hover layer, the sheet's `scale__hover` and `scale__pressed` (measured), light and dark
    let [accent_hover, _] = checked_layers(roles);
    let active_track = RuleBuilder::new(PartStyle::default())
        // `slider.fill_color`: platform-facts.md (§2.9)
        .base([
            fill(roles.accent.fill),
            PartProp::Stroke(Stroke::None),
            corners(SLIDER_TRACK_HEIGHT / 2.0),
            PartProp::Transition(Some(transition(STATE_TRANSITION, motion))),
        ])
        .rules(under_pointer, [fill(accent_hover)])
        .build();
    // `slider.thumb` line: gnome.md 3.9, gnome-rows.md GN-43 (measured): none, the edge is an outset
    // shadow; the sheet of gnome-black-box.md GN-46 has no border round it in any state, light and
    // dark, normal and high contrast (`scale__*`)
    let thumb = RuleBuilder::new(PartStyle::default())
        .base([
            fill(c.slider_thumb),
            PartProp::Stroke(Stroke::None),
            corners(SLIDER_THUMB_DIAMETER / 2.0),
            shadows(&outlined(SLIDER_THUMB_SHADOWS, c.contrast.slider_outline)),
            PartProp::MinSize([Some(SLIDER_THUMB_DIAMETER); 2]),
            PartProp::MaxSize([Some(SLIDER_THUMB_DIAMETER); 2]),
            // `slider.thumb`, `slider.tick` margin: gnome-rows.md GN-91.10 (measured): none
            PartProp::Margin(Edges::ZERO),
            // `slider.thumb` focus: gnome-rows.md GN-93.3 (measured): a press leaves the ring the
            // keyboard showed
            PartProp::Focus(Some(Arc::new(kept_at_press(keyboard_ring(
                roles,
                SLIDER_THUMB_FOCUS_RING_OFFSET,
                motion,
            ))))),
            // `slider.thumb` transition: gnome-rows.md GN-92.6 (measured): its fill in one frame
            PartProp::Transition(Some(NO_TRANSITION)),
        ])
        .rules(
            [
                RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
                RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
            ],
            [fill(c.slider_thumb_hover)],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [shadows(&outlined(
                [SLIDER_THUMB_EDGE],
                c.contrast.slider_outline,
            ))],
        )
        .build();
    // `slider.tick`: gnome.md 1.30: the text at 55 % (_scale.scss:115 at libadwaita 1.10.0);
    // gnome-rows.md GN-83.12 (measured): #00000670
    let tick = RuleBuilder::new(PartStyle::default())
        .base([
            fill(layer_of(c.window_foreground, c.contrast.dim)),
            PartProp::Margin(Edges::ZERO),
        ])
        .rule(
            RuleSelector::on(WidgetState::NONE).orientation(Orientation::Horizontal),
            [PartProp::MinSize([Some(SLIDER_TICK_WIDTH), None])],
        )
        .rule(
            RuleSelector::on(WidgetState::NONE).orientation(Orientation::Vertical),
            [PartProp::MinSize([None, Some(SLIDER_TICK_WIDTH)])],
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
    // `slider.tick_length_above_only`: gnome-rows.md GN-83.12 (measured): above as below
    slider.tick_length_above_only = Some(SLIDER_TICK_LENGTH);
    // `slider.interaction`: gnome-rows.md GN-92.6, GN-93.1 to GN-93.3 (measured): GTK's scale
    slider.interaction = Some(SliderInteraction::GtkScale);
    slider
}

/// The progress bar: a groove in the window's text, translucent, with no
/// outline, in the default border colour, and no shadow, round at its ends,
/// unpadded, of an exact height and a least length; the progress in the accent
/// (`progress_bar.fill_color` is `defaults.accent_color` where unstated),
/// round as the groove; its value's text above it, small and dimmed; busy, a
/// block that goes to and fro, without motion too.
fn progress_bar(
    c: &SchemeColors,
    roles: &ColorRoles,
    typography: &Typography,
) -> ProgressBarWidget {
    let track = RuleBuilder::new(PartStyle::default())
        // `progress_bar.track_color`: gnome.md 3.8: $trough_color (_progress-bar.scss:27-28 at
        // libadwaita 1.10.0); gnome-rows.md GN-44 (measured): fg 15 %
        .base([fill(layer_of(c.window_foreground, c.contrast.trough))])
        .base(control_outline(c, roles, PROGRESS_BAR_BORDER_WIDTH))
        .base([
            corners(PROGRESS_BAR_CORNER_RADIUS),
            // `progress_bar.border.shadow_enabled`: gnome.md 1.33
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
        .build();
    let progress = RuleBuilder::new(PartStyle::default())
        // `progress_bar.fill_color`: platform-facts.md (§2.10)
        .base([
            fill(roles.accent.fill),
            // `progress_bar.fill` stroke: gnome-rows.md GN-44, GN-91.10 (measured): none
            PartProp::Stroke(Stroke::None),
            corners(PROGRESS_BAR_CORNER_RADIUS),
            // `progress_bar.fill` transition: gnome-rows.md GN-92.7 (measured): a new value's
            // length in one frame; out of 0 its colour fades in over 200 ms, for which the model
            // has no field
            PartProp::Transition(Some(NO_TRANSITION)),
        ])
        .build();
    let mut bar = ProgressBarWidget::new(WidgetOrigin::Native, track, progress, None);
    bar.indeterminate_period_ms = Some(PROGRESS_BAR_BUSY_PERIOD_MS);
    bar.indeterminate_motion = Some(IndeterminateMotion::Slide {
        length: PROGRESS_BAR_BUSY_LENGTH,
    });
    // `progress_bar.indeterminate_ignores_motion`: gnome.md E74; gnome-rows.md GN-84.17 (measured)
    bar.indeterminate_ignores_motion = Some(true);
    // `progress_bar.label`, `progress_bar.label_layout`: gnome-rows.md GN-44 (measured): the text
    // 9.167 pt at 0.55 above the bar
    bar.label_layout = Some(ProgressLabelLayout::GtkProgressBar);
    bar.label_gap = Some(PROGRESS_LABEL_GAP);
    let mut text = label(
        &typography.body,
        Some(layer_of(c.window_foreground, c.contrast.dim)),
    );
    text.size_px /= PROGRESS_LABEL_DIVISOR;
    text.defined_size = text
        .defined_size
        .map(|size| scaled(size, 1.0 / PROGRESS_LABEL_DIVISOR));
    bar.label = RuleBuilder::new(placed(text, 0.0)).build();
    bar
}

/// The separator: its line colour, at the default border width (0.7.2:
/// `separator.line_width` is `defaults.border.line_width` where unstated).
fn separator(c: &SchemeColors, layout: &LayoutMetrics) -> SeparatorWidget {
    SeparatorWidget::new(
        WidgetOrigin::Native,
        c.frame,
        // `separator.line_width`: platform-facts.md (§2.18, §2.1.6), gnome.md 2.12
        layout.border_width,
        Some(SEPARATOR_INSET),
        Some(SEPARATOR_MARGIN),
    )
}

/// The splitter: its handle in the separator's translucent line in every
/// state, where 0.7.2 took the default border colour
/// (`splitter.divider_color` is `defaults.border.color` where unstated) and
/// an opaque hover colour.
fn splitter(c: &SchemeColors) -> SplitterWidget {
    let line = fill(c.splitter_line);
    let handle = RuleBuilder::new(PartStyle::default())
        .base([line.clone()])
        .rules(
            [
                RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
                RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
            ],
            [line],
        )
        .build();
    let mut splitter = SplitterWidget::new(WidgetOrigin::Native, handle, SPLITTER_DIVIDER_WIDTH);
    splitter.grab_width = Some(SPLITTER_GRAB_WIDTH);
    splitter
}

/// The spinner, `AdwSpinner`: an arc in the window's text over a full ring of
/// the same, translucent, growing and shrinking while its trailing end turns
/// evenly, with no room round it; it goes on without motion.
fn spinner(c: &SchemeColors) -> SpinnerWidget {
    // `spinner.color`, `spinner.ring_color`: gnome.md E61; gnome-rows.md GN-57, GN-84.15
    // (measured): the text colour, the ring at 15 % of it. One mask draws both there, so the arc's
    // pixels are the text's colour at its own alpha A; here the arc lies over the ring, at alpha R,
    // so its own alpha a is derived to give A over it: a + R (1 - a) = A, a = (A - R) / (1 - R).
    // Light: A 0.8, R 0.12: (0.8 - 0.12) / (1 - 0.12) = 0.773; dark: A 1, a 1. The ring is the same
    // under high contrast (the sheet's `_hc_` dumps, measured).
    let text = c.window_foreground;
    let ring = layer_of(text, TROUGH_ALPHA);
    let arc = Color::new(text.r, text.g, text.b, (text.a - ring.a) / (1.0 - ring.a));
    let mut spinner = SpinnerWidget::new(
        WidgetOrigin::Native,
        layer_of(arc, 1.0),
        SPINNER_DIAMETER,
        SPINNER_MIN_DIAMETER,
        SPINNER_STROKE_WIDTH,
        Some(SPINNER_PERIOD_MS),
    );
    spinner.kind = Some(SpinnerKind::Arc);
    spinner.max_diameter = Some(SPINNER_MAX_DIAMETER);
    // `spinner.stroke_scales`: gnome.md E36; gnome-rows.md GN-57 (measured): 2, 4 and 8 wide at
    // 16, 32 and 64
    spinner.stroke_scales = Some(true);
    spinner.ring_color = Some(ring);
    let [min_degrees, max_degrees] = SPINNER_ARC;
    let [grow_ms, shrink_ms, rest_ms] = SPINNER_ARC_TIMES_MS;
    spinner.arc_motion = Some(ArcMotion::new(
        min_degrees,
        max_degrees,
        grow_ms,
        shrink_ms,
        rest_ms,
        ArcTurns::TrailingEnd,
    ));
    // `spinner.ignores_motion`: gnome.md E74; gnome-rows.md GN-31, GN-84.15 (measured)
    spinner.ignores_motion = Some(true);
    spinner
}

/// The menu: its panel a popover's ([`popover_panel`]), padded; items of a
/// least height, round at their corners,
/// padded, their hovered and pressed fills; the window's text,
/// which a hovered item keeps (`menu.hover_text_color`), the disabled text's
/// colour when disabled (0.7.2: `menu.disabled_text_color` is
/// `defaults.disabled_text_color` where unstated); icons at the toolbar's size
/// (0.7.2: `menu.icon_size` is `defaults.icon_sizes.toolbar` where
/// unstated); separators a line in libadwaita's translucent border colour, a
/// room above and below; shortcuts and section headings dimmed, a submenu's
/// arrow fainter; a nested submenu over its menu's padding, at its item's top.
fn menu(
    c: &SchemeColors,
    roles: &ColorRoles,
    typography: &Typography,
    layout: &LayoutMetrics,
    direction: Direction,
) -> MenuWidget {
    let panel = RuleBuilder::new(popover_panel(c, layout))
        .base([PartProp::Padding(Edges::all(MENU_PANEL_PADDING))])
        .build();
    let item = RuleBuilder::new(PartStyle::default())
        .base([
            corners(MENU_ITEM_CORNER_RADIUS),
            // `menu.item` stroke, margin: gnome-rows.md GN-47 (measured): none, each item beside the
            // next; no fill at rest, where the pointer's is gone (GN-92.1)
            PartProp::Fill(Paint::None),
            PartProp::Stroke(Stroke::None),
            PartProp::Margin(Edges::ZERO),
            PartProp::MinSize([None, Some(MENU_ROW_HEIGHT)]),
            PartProp::Padding(c.beside_control_line(physical_edges(
                Edges::symmetric(MENU_ITEM_PADDING_VERTICAL, MENU_ITEM_PADDING_HORIZONTAL),
                direction,
            ))),
            // `menu.item` transition: gnome-rows.md GN-92.1 (measured): in one frame, by the
            // pointer and by the keys
            PartProp::Transition(Some(NO_TRANSITION)),
        ])
        .base(clear_line(c))
        .rule(
            RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
            [fill(layer_of(c.window_foreground, MENU_HOVER_ALPHA))],
        )
        .rule(
            RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
            [fill(layer_of(c.window_foreground, MENU_PRESSED_ALPHA))],
        )
        // Under high contrast the item under the pointer has a line (gnome.md E29; gnome-rows.md
        // GN-4, measured).
        .rules(
            where_lined(
                c,
                [
                    RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
                    RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
                ],
            ),
            contrast_line(c),
        )
        .build();
    // `menu.hover_text_color`: gnome.md 1.1: an item's :hover sets no text colour
    // (_menus.scss:141-148 at libadwaita 1.10.0), stated for `HOVER` (spec §2, `from_state`),
    // before the disabled rule.
    let line = |color: Color| {
        placed(
            label(&typography.body, Some(color)),
            MENU_ROW_HEIGHT - 2.0 * MENU_ITEM_PADDING_VERTICAL,
        )
    };
    let item_label = RuleBuilder::new(line(c.window_foreground))
        .rule(
            RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
            [TextProp::Color(c.window_foreground)],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            // `menu.disabled_text_color`: platform-facts.md (§2.6, §2.1.3)
            [TextProp::Color(roles.disabled_text)],
        )
        .build();
    let icon = RuleBuilder::new(IconStyle::default())
        .base([IconProp::Size(ICON_TOOLBAR)])
        .build();
    let separator = RuleBuilder::new(PartStyle::default())
        .base([
            fill(c.menu_separator),
            PartProp::MinSize([None, Some(MENU_SEPARATOR_WIDTH)]),
            PartProp::Margin(Edges::symmetric(MENU_SEPARATOR_MARGIN, 0.0)),
        ])
        .build();
    let dimmed = layer_of(c.window_foreground, c.contrast.dim);
    // `menu.shortcut`: gnome-rows.md GN-83.2 (measured): the item's own font at 55 % of its colour
    let shortcut = RuleBuilder::new(line(dimmed)).build();
    let submenu_arrow = RuleBuilder::new(IconStyle::default())
        .base([
            IconProp::Size(ICON_TOOLBAR),
            IconProp::Color(layer_of(c.window_foreground, c.contrast.submenu_arrow)),
            IconProp::StrokeWidth(Some(ARROW_STROKE_WIDTH)),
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
    // `menu.check_style`: gnome-rows.md GN-47 (measured): a check mark with no box, a radio item's
    // dot in its ring
    menu.check_style = Some(MenuCheckStyle::Mark);
    // `menu.check`: fits.md M1; gnome-rows.md GN-17 (measured): the check box's path, in fg, the
    // colour of the item's text, which a mark that states none takes
    menu.check = RuleBuilder::new(check_icon()).build();
    menu.check_column = Some(MENU_CHECK_COLUMN);
    menu.shortcut_gap = Some(MENU_SHORTCUT_GAP);
    // `menu.section_label`: gnome.md E59; gnome-rows.md GN-47 (measured): Bold 11 at 0.55
    menu.section_label = button_label(typography, dimmed);
    // `menu.submenu_offset`: gnome-rows.md GN-83.3 (measured): a nested submenu's corner at its
    // item's trailing top corner, which the panel's padding holds 6 inside the menu's edge
    menu.submenu_offset = Some([-MENU_PANEL_PADDING, 0.0]);
    // `menu.interaction`: gnome.md E35 (measured): GTK's popover menu
    menu.interaction = Some(MenuInteraction::GtkPopoverMenu);
    // `menu.page_scroll`: gnome-rows.md GN-89.15 (measured): Page Down scrolls a menu of 60 items by
    // 715, 0.9 of its view of 794
    menu.page_scroll = Some(0.9);
    menu
}

/// The menu bar: no fill of its own, a line under its titles in the border
/// colour, its titles padded and edge to edge (the GNOME black-box row
/// GN-48), hovered and open filled as a hovered menu item; their labels in
/// the UI font and the window's text.
fn menu_bar(c: &SchemeColors, roles: &ColorRoles, typography: &Typography) -> MenuBarWidget {
    let bar = RuleBuilder::new(PartStyle::default())
        // `menu_bar.bar` fill, padding and stroke: gnome-black-box.md GN-48 and the section "Read
        // again from the dumps" (a GtkPopoverMenuBar's boxes and render nodes, light and dark): no
        // fill of its own; the first title at the bar's left and top, the titles 26 high, the bar
        // 27 with a 1 px line of the window text at 15 % (rgba(0,0,6,0.12) over #fafafb,
        // `$border_color`) on its bottom row, below them, the line's room the stroke's own
        .base([PartProp::Fill(Paint::None), PartProp::Padding(Edges::ZERO)])
        .base(
            roles
                .window
                .border
                .map(|color| bottom_line(MENU_BAR_LINE_WIDTH, color)),
        )
        .build();
    // `menu_bar.item` padding: gnome-black-box.md GN-48: a title's label (18 high) at 8 from its
    // left and 4 from its top, the title 8 wider than it on the right and 26 high
    let item = RuleBuilder::new(PartStyle::default())
        .base([
            PartProp::Padding(Edges::symmetric(
                MENU_BAR_ITEM_PADDING_VERTICAL,
                MENU_BAR_ITEM_PADDING_HORIZONTAL,
            )),
            // `menu_bar.item` stroke, corners: gnome-rows.md GN-91.6 (measured)
            PartProp::Stroke(Stroke::None),
            corners(MENU_BAR_ITEM_CORNER_RADIUS),
            // `menu_bar.item` transition: gnome-rows.md GN-92.2 (measured): in one frame
            PartProp::Transition(Some(NO_TRANSITION)),
        ])
        // gnome.md E14; gnome-rows.md GN-83.14 (measured): #00000614 / #ffffff1a on the title's
        // box, with the pointer on it and with its menu open
        .rules(
            [
                RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
                RuleSelector::on(WidgetState::OPEN).except(WidgetState::DISABLED),
            ],
            [fill(layer_of(c.window_foreground, MENU_HOVER_ALPHA))],
        )
        .build();
    MenuBarWidget::new(
        WidgetOrigin::Native,
        bar,
        item,
        // `menu_bar.item_label`: gnome-rows.md GN-48 (measured): Adwaita Sans 11
        RuleBuilder::new(label(&typography.body, Some(c.window_foreground))).build(),
        Some(MENU_BAR_ITEM_GAP),
    )
}

/// The tab bar: the bar in the window's background (0.7.2:
/// `tab.bar_background` is `defaults.background_color` where unstated), its
/// line under the tabs, laid as GTK's notebook (GN-46, GN-77, GN-78), a tab
/// with no fill at rest, selected or not, a tab of a least width and height, padded, no
/// outline, selected or not, its hover fill, selected or not (GN-46); the window's text, which a hovered and a
/// selected tab keep (`tab.hover_text_color`, `tab.active_text_color`); the
/// selected tab's indicator in the accent along its bottom, a hovered or
/// pressed one's in the window text, translucent; the bar's room at its ends
/// (GN-80); the overflow's scroll buttons and arrows (GN-77); the notebook's
/// presses, keys and wheel (GN-81), its ring inside the tab (GN-92.10). Under
/// `Contrast::High` the line under the tabs and the hovered tab's line are
/// the window text at [`TAB_LINE_ALPHA_HIGH`] (GN-46).
fn tab(
    c: &SchemeColors,
    roles: &ColorRoles,
    typography: &Typography,
    contrast: Contrast,
    motion: Motion,
) -> TabWidget {
    let (bar_line_alpha, hover_line_alpha) = match contrast {
        Contrast::High => (TAB_LINE_ALPHA_HIGH, TAB_LINE_ALPHA_HIGH),
        Contrast::Normal | Contrast::Increased => (TAB_BAR_LINE_ALPHA, TAB_HOVER_LINE_ALPHA),
    };
    let bar = RuleBuilder::new(PartStyle::default())
        // `tab.bar_background`: platform-facts.md (§2.11, §2.1.3)
        .base(roles.window.background.map(fill))
        // `tab.bar` padding above and below: gnome-black-box.md, "Read again from the dumps"
        // (GN-46): the tabs from the bar's top to its bottom, 0 above and below them
        .base([
            PartProp::Padding(Edges::symmetric(0.0, TAB_BAR_PADDING_HORIZONTAL)),
            bottom_line(
                TAB_BAR_LINE_WIDTH,
                layer_of(c.window_foreground, bar_line_alpha),
            ),
        ])
        .build();
    let tab = RuleBuilder::new(PartStyle::default())
        .base([
            // `tab.background_color`: gnome-black-box.md GN-46 and GN-78: no fill node for a tab
            // at rest, the bar's line showing under it (#dcdcdd light on the tab's last row);
            // 0.7.2's `defaults.background_color` had no source
            PartProp::Fill(Paint::None),
            PartProp::MinSize([Some(TAB_MIN_WIDTH), Some(TAB_MIN_HEIGHT)]),
            PartProp::Padding(Edges::new(
                TAB_PADDING_TOP,
                TAB_PADDING_HORIZONTAL,
                TAB_PADDING_BOTTOM,
                TAB_PADDING_HORIZONTAL,
            )),
            // `tab.border.color`, `border.line_width`: platform-facts.md (§2.11): Notebook and
            // AdwTabBar draw no outline on a tab, line width 0
            PartProp::Stroke(Stroke::None),
            // `tab.tab`, `tab.indicator` corners, `tab.tab` shadows, margin: gnome-rows.md GN-91.9
            // (measured): square, its fill its whole box
            PartProp::Corners(Corners::NONE),
            PartProp::Shadows(None),
            PartProp::Margin(Edges::ZERO),
            // `tab.tab` focus: gnome-rows.md GN-92.10 (measured): 2 wide, its outer edge on the
            // tab's box, corners of 0 as the tab's own; an AdwTabBar's has corners of 9
            focus_ring(roles, FOCUS_RING_OFFSET, motion),
            // `tab.tab`, `tab.indicator` transition: gnome-rows.md GN-92.4 (measured): in one
            // frame. An AdwTabBar's tab fades its fill, and its close button's opacity, over
            // 150 ms on cubic-bezier(0.42, 0, 0.58, 1) (GN-92.3)
            PartProp::Transition(Some(NO_TRANSITION)),
        ])
        // Hovered and pressed, no outline, as at rest: `&:hover, &:active` sets only the
        // background (_notebook.scss:127-129 at libadwaita 1.10.0); the hovered tab's 4px
        // $border_color line on its page side (:17) is the indicator's place, not an outline
        // (`tab.indicator` below).
        .rules(
            [
                RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
                RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
            ],
            [fill(c.hover_layer)],
        )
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
        // A selected tab has no fill of its own: gnome-black-box.md GN-46 (`notebook__rest`, light
        // and dark, both runs) holds no fill node for it, only its 4 px accent line, and its
        // hovered look (`notebook__tab1_hover`) the hover fill and the line (0.7.2's
        // `tab.active_background`, the window's fill, had no source)
        .build();
    let indicator = RuleBuilder::new(PartStyle::default())
        .base([
            PartProp::Corners(Corners::NONE),
            PartProp::Transition(Some(NO_TRANSITION)),
        ])
        .rule(
            RuleSelector::on(WidgetState::SELECTED),
            [
                fill(c.accent),
                PartProp::MinSize([None, Some(TAB_INDICATOR_WIDTH)]),
                PartProp::MaxSize([None, Some(TAB_INDICATOR_WIDTH)]),
            ],
        )
        .rules(
            [
                RuleSelector::on(WidgetState::HOVER)
                    .except(WidgetState::DISABLED)
                    .except(WidgetState::SELECTED),
                RuleSelector::on(WidgetState::PRESSED)
                    .except(WidgetState::DISABLED)
                    .except(WidgetState::SELECTED),
            ],
            [
                fill(layer_of(c.window_foreground, hover_line_alpha)),
                PartProp::MinSize([None, Some(TAB_INDICATOR_WIDTH)]),
                PartProp::MaxSize([None, Some(TAB_INDICATOR_WIDTH)]),
            ],
        )
        .build();
    // `tab.active_text_color`, `hover_text_color`: gnome.md 1.1, each stated for its state (spec
    // §2, `from_state`); pressed the same: a notebook tab's :hover and :active set only
    // background-color (_notebook.scss:127-129 at libadwaita 1.10.0).
    let rest_label = placed(
        label(&typography.body, Some(c.window_foreground)),
        TAB_MIN_HEIGHT - TAB_PADDING_TOP - TAB_PADDING_BOTTOM,
    );
    let tab_label = RuleBuilder::new(rest_label)
        .rules(
            [
                RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
                RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
                RuleSelector::on(WidgetState::SELECTED),
            ],
            [TextProp::Color(c.window_foreground)],
        )
        .build();
    // `tab.close_button`, `tab.close_icon`: gnome.md E19; gnome-rows.md GN-46, GN-83.14 (measured on
    // AdwTabBar): a round box, no fill at rest, hovered fg 7 %, pressed fg 16 %, the icon in the
    // text's colour; a notebook's tab has none of its own
    let close_button = RuleBuilder::with_exclusive(PartStyle::default(), PRESSED_HOVER)
        .base([
            PartProp::Fill(Paint::None),
            PartProp::Corners(Corners::pill()),
            PartProp::MinSize([Some(TAB_CLOSE_BUTTON_SIZE); 2]),
            PartProp::MaxSize([Some(TAB_CLOSE_BUTTON_SIZE); 2]),
            // `tab.close_button` margin: gnome-rows.md GN-91.9 (measured): at the tab's padding
            PartProp::Margin(Edges::ZERO),
            // `tab.close_button` stroke, shadows, focus: gnome-rows.md GN-92.17 (measured): no line
            // and no shadow in any state, but the line of high contrast under the pointer; no ring,
            // since the focus passes over it to the next control
            PartProp::Stroke(Stroke::None),
            PartProp::Shadows(None),
            PartProp::Focus(None),
        ])
        .base(clear_line(c))
        .rules(
            where_lined(
                c,
                [
                    RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
                    RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
                ],
            ),
            contrast_line(c),
        )
        .rule(
            RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
            [fill(c.hover_layer)],
        )
        .rule(
            RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
            [fill(c.active_layer)],
        )
        .build();
    let close_icon = RuleBuilder::new(IconStyle::default())
        .base([
            IconProp::Size(TAB_CLOSE_ICON_SIZE),
            IconProp::Color(c.window_foreground),
        ])
        .build();
    let mut tabs = TabWidget::new(
        WidgetOrigin::Native,
        bar,
        tab,
        tab_label,
        indicator,
        close_button,
        close_icon,
        Some(TAB_ITEM_GAP),
        Some(TAB_INDICATOR_SIDE),
        None,
    );
    // `tab.layout`: gnome-black-box.md GN-46, GN-77 to GN-80: GTK's notebook, its line under the
    // tabs, one scroll button at each end, no menu button
    tabs.layout = Some(TabLayout::GtkNotebook);
    // `tab.interaction`: gnome-black-box.md GN-81 (a scrollable GtkNotebook of 12 tabs, both
    // directions, real input, both runs alike): a press on an arrow steps one tab at the press and
    // never goes round, the focus to the notebook; held, about 500 ms to the first repeat and
    // about 250 ms after; a middle press nothing, a right press to the first or last tab; the
    // wheel nothing; Left / Right and Ctrl+Page Up / Page Down go round, Home and End to the ends
    tabs.interaction = Some(TabInteraction::GtkNotebook);
    // `tab.scroll_button`: gnome-black-box.md GN-77 (a scrollable GtkNotebook of 12 tabs, light and
    // dark, both directions): 32 wide, the bar's full height; no fill at rest or at the strip's end
    // (insensitive); hovered a fill over its whole box, square, the window text at 7 %, pressed at
    // 16 %; one at each end (`layout`)
    let hovered = RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED);
    let pressed = RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED);
    tabs.scroll_button = RuleBuilder::new(PartStyle::default())
        .base([
            PartProp::Fill(Paint::None),
            PartProp::Corners(Corners::NONE),
            PartProp::MinSize([Some(TAB_SCROLL_BUTTON_WIDTH), None]),
            PartProp::MaxSize([Some(TAB_SCROLL_BUTTON_WIDTH), None]),
        ])
        .rule(hovered, [fill(c.hover_layer)])
        .rule(pressed, [fill(c.active_layer)])
        .build();
    // `tab.scroll_arrow`: gnome-black-box.md GN-77: the window text (#000006 at 0.8 / #ffffff),
    // unchanged hovered and pressed; at the strip's end under an opacity 0.3
    tabs.scroll_arrow = RuleBuilder::new(IconStyle::default())
        .base([
            IconProp::Color(c.window_foreground),
            IconProp::Size(TAB_SCROLL_ARROW_SIZE),
        ])
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [IconProp::Opacity(TAB_SCROLL_ARROW_DISABLED_OPACITY)],
        )
        .build();
    tabs
}

/// The toolbar: the window's background (0.7.2: `toolbar.background_color`
/// is `defaults.background_color` where unstated) with no outline, in the
/// default border colour, square, no shadow, padded; its buttons, round at
/// their corners, their hovered, pressed and checked layers, a disabled button's label
/// and icon faint; icons at the toolbar's size (0.7.2: `toolbar.icon_size` is
/// `defaults.icon_sizes.toolbar` where unstated).
fn toolbar(
    c: &SchemeColors,
    roles: &ColorRoles,
    typography: &Typography,
    motion: Motion,
) -> ToolbarWidget {
    let bar = RuleBuilder::new(PartStyle::default())
        // `toolbar.background_color`: platform-facts.md (§2.13, §2.1.3)
        .base(roles.window.background.map(fill))
        .base(border(roles, TOOLBAR_BORDER_WIDTH))
        // `toolbar.bar` corners: gnome-rows.md GN-91.4 (measured): none; 0.7.2's default radius, 9,
        // had no source
        .base([
            PartProp::Corners(Corners::NONE),
            // `toolbar.border.shadow_enabled`: gnome.md 2.38
            PartProp::Shadows(None),
            PartProp::Padding(Edges::symmetric(
                TOOLBAR_PADDING_VERTICAL,
                TOOLBAR_PADDING_HORIZONTAL,
            )),
        ])
        .build();
    // `toolbar.button_hover_background`, `button_active_background`, `button_checked_background`:
    // platform-facts.md (§2.13): the toolbar look of an image, image-text or arrow button
    // (_toolbars.scss:2-8 at libadwaita 1.10.0): :hover $hover_color, :active $active_color and
    // :checked $selected_color, layers of the window text at 7, 16 and 10 % (_colors.scss:268-270,
    // _buttons.scss:250-260).
    let button = RuleBuilder::new(PartStyle::default())
        .base([
            PartProp::Padding(c.beside_control_line(Edges::all(TOOLBAR_BUTTON_PADDING))),
            PartProp::MinSize([Some(TOOLBAR_BUTTON_MIN_SIZE), Some(TOOLBAR_BUTTON_MIN_SIZE)]),
            PartProp::Margin(Edges::ZERO),
            // `toolbar.button` fill, stroke, corners: gnome-rows.md GN-91.4, GN-91.17 (measured)
            PartProp::Fill(Paint::None),
            PartProp::Stroke(Stroke::None),
            corners(TOOLBAR_BUTTON_CORNER_RADIUS),
            PartProp::Transition(Some(transition(STATE_TRANSITION, motion))),
        ])
        .base(clear_line(c))
        .rule(
            RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
            [fill(layer_of(
                c.window_foreground,
                TOOLBAR_BUTTON_HOVER_ALPHA,
            ))],
        )
        .rule(
            RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
            [fill(layer_of(
                c.window_foreground,
                TOOLBAR_BUTTON_PRESSED_ALPHA,
            ))],
        )
        .rule(
            RuleSelector::on(WidgetState::CHECKED),
            [fill(layer_of(
                c.window_foreground,
                TOOLBAR_BUTTON_CHECKED_ALPHA,
            ))],
        )
        // Checked and hovered or pressed, the flat button's $selected_hover_color and
        // $selected_active_color: gnome.md 1.36 (_buttons.scss:262-269, _colors.scss:271-272 at
        // libadwaita 1.10.0); gnome-rows.md GN-51 (measured): 13 and 19 %.
        .rule(
            RuleSelector::on(WidgetState::CHECKED | WidgetState::HOVER)
                .except(WidgetState::DISABLED),
            [fill(layer_of(
                c.window_foreground,
                FLAT_CHECKED_HOVER_ALPHA,
            ))],
        )
        .rule(
            RuleSelector::on(WidgetState::CHECKED | WidgetState::PRESSED)
                .except(WidgetState::DISABLED),
            [fill(layer_of(
                c.window_foreground,
                FLAT_CHECKED_PRESSED_ALPHA,
            ))],
        )
        .rule(
            RuleSelector::on(WidgetState::CHECKED | WidgetState::DISABLED),
            [fill(layer_of(
                c.window_foreground,
                // `toolbar.button` checked and disabled: gnome.md 3.23; platform-facts.md (§2.1.6)
                // `disabled_opacity`
                TOOLBAR_BUTTON_CHECKED_ALPHA * roles.disabled_opacity,
            ))],
        )
        // Under high contrast a button with a fill has a line (gnome.md E29; gnome-rows.md GN-4,
        // measured), faded with the fill where disabled.
        .rules(
            where_lined(
                c,
                [
                    RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
                    RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
                    RuleSelector::on(WidgetState::CHECKED),
                ],
            ),
            contrast_line(c),
        )
        .rules(
            where_lined(
                c,
                [RuleSelector::on(
                    WidgetState::CHECKED | WidgetState::DISABLED,
                )],
            ),
            c.control_line().map(|line| {
                // `toolbar.button` checked and disabled: gnome.md 3.23; platform-facts.md (§2.1.6)
                // `disabled_opacity`
                let faded = layer_of(line, roles.disabled_opacity);
                stroke(CONTROL_LINE_WIDTH, faded)
            }),
        )
        .build();
    // Disabled, the button at 0.3 of its opacity, checked at the disabled opacity (gnome.md 3.23;
    // measured/gnome.md 4d, `toolbar__btn_disabled`, `toolbar__checked_disabled`). The model states
    // a tool bar no opacity of its own, so its label's colours are the faded ones and its icon
    // states the opacity, which dims an icon in its own colours too.
    let disabled = strongly_disabled(c.window_foreground);
    // `toolbar.button` checked and disabled: gnome.md 3.23; platform-facts.md (§2.1.6)
    // `disabled_opacity`
    let checked_disabled = layer_of(c.window_foreground, roles.disabled_opacity);
    let button_icon = RuleBuilder::new(IconStyle::default())
        .base([IconProp::Size(ICON_TOOLBAR)])
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [
                IconProp::Color(c.window_foreground),
                IconProp::Opacity(STRONG_DISABLED_OPACITY),
            ],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED | WidgetState::CHECKED),
            // `toolbar.button` checked and disabled: gnome.md 3.23; platform-facts.md (§2.1.6)
            // `disabled_opacity`
            [IconProp::Opacity(roles.disabled_opacity)],
        )
        .build();
    // Hovered and pressed, the label as at rest: a raised button's :hover and :active
    // (_buttons.scss:35-42 at libadwaita 1.10.0) and a flat one's (:250-257; a toolbar flattens
    // its arrow, image and image-text buttons, _toolbars.scss:1-8) set only the background.
    // `toolbar.button_label` weight: gnome.md 3.1; the sheet's `toolbar__rest` (measured): the
    // text button is in Adwaita Sans Bold 11.
    let button_label = placed(
        button_label(typography, c.window_foreground),
        TOOLBAR_BUTTON_MIN_SIZE - 2.0 * TOOLBAR_BUTTON_PADDING,
    );
    let (selectors, color) =
        rest_color_rules(&button_label, [WidgetState::HOVER, WidgetState::PRESSED]);
    let mut toolbar = ToolbarWidget::new(
        WidgetOrigin::Native,
        bar,
        button,
        RuleBuilder::new(button_label)
            .rules(selectors, color)
            .rule(
                RuleSelector::on(WidgetState::DISABLED),
                [TextProp::Color(disabled)],
            )
            .rule(
                RuleSelector::on(WidgetState::DISABLED | WidgetState::CHECKED),
                [TextProp::Color(checked_disabled)],
            )
            .build(),
        button_icon,
        // `toolbar.separator`: gnome.md E18; gnome-rows.md GN-51 (measured): fg 15 %, the splitter's
        // line
        RuleBuilder::new(PartStyle::default())
            .base([
                fill(c.splitter_line),
                PartProp::MinSize(TOOLBAR_SEPARATOR_SIZE.map(Some)),
                // `toolbar.separator` margin: gnome-rows.md GN-91.4 (measured): none but the gap
                PartProp::Margin(Edges::ZERO),
            ])
            .build(),
        Some(TOOLBAR_ITEM_GAP),
    );
    // `toolbar.text_button_as_push_button`: gnome-black-box.md GN-51 (light, dark, right to left):
    // a text button in a toolbar keeps its fill (fg 10 %), 66 x 34 round its label's box 32 x 24
    // at 17 from its sides and 5 from its top, the push button's padding 5 / 17 and least height
    // 34 (`button.body`); only the arrow, image and image-text buttons are flattened
    // (_toolbars.scss:1-8 at libadwaita 1.10.0)
    toolbar.text_button_as_push_button = Some(true);
    // `toolbar.button_focus`: measured/gnome.md 4c; gnome-rows.md GN-83.18 (measured): a header
    // bar's buttons are stops of Tab, and a click focuses them too
    toolbar.button_focus = Some(ToolbarButtonFocus::TabAndClick);
    toolbar
}

/// The status bar: the window's background (0.7.2:
/// `status_bar.background_color` is `defaults.background_color` where
/// unstated), stated to draw no line, padded, its items 4 apart (GN-76).
fn status_bar(
    roles: &ColorRoles,
    typography: &Typography,
    direction: Direction,
) -> StatusBarWidget {
    let mut bar = PartStyle::default();
    for prop in roles
        .window
        .background
        .map(fill)
        .into_iter()
        // `status_bar.bar` stroke: gnome-black-box.md GN-52 (the GNOME black-box row, libadwaita
        // 1.10.0): a status bar draws no line or separator, light and dark (the section "Read again
        // from the dumps"); 0.7.2's partial border inheritance drew 1 px all round
        .chain([
            PartProp::Stroke(Stroke::None),
            PartProp::Padding(physical_edges(
                Edges::symmetric(STATUS_BAR_PADDING_VERTICAL, STATUS_BAR_PADDING_HORIZONTAL),
                direction,
            )),
        ])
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

/// The sidebar: its own background, a line at its edge to the content alone,
/// padded; round items of a least height, a little apart, an item's hovered,
/// pressed and selected fills layers of the window's text, which its label
/// keeps in every state, a section's heading in it bold; a quarter of its
/// window wide within two bounds that grow with the text.
fn sidebar(
    c: &SchemeColors,
    roles: &ColorRoles,
    typography: &Typography,
    direction: Direction,
    text_scale: f32,
    motion: Motion,
) -> SidebarWidget {
    // `sidebar.border`: gnome.md 3.22: only the inner edge, the right one from left to right
    let edge = match direction {
        Direction::Ltr => right_line(SIDEBAR_BORDER_WIDTH, c.sidebar_border),
        Direction::Rtl => left_line(SIDEBAR_BORDER_WIDTH, c.sidebar_border),
    };
    let container = RuleBuilder::new(PartStyle::default())
        // `sidebar.container` focus: gnome-rows.md GN-15, GN-91.8 (measured): the ring is on a row
        .base([fill(c.sidebar_background), edge, PartProp::Focus(None)])
        .base([PartProp::Padding(physical_edges(
            Edges::new(
                SIDEBAR_PADDING_TOP,
                SIDEBAR_PADDING_HORIZONTAL,
                SIDEBAR_PADDING_BOTTOM,
                SIDEBAR_PADDING_HORIZONTAL,
            ),
            direction,
        ))])
        .build();
    let layer = |alpha: f32| fill(layer_of(c.window_foreground, alpha));
    // Pressed: `.navigation-sidebar row.activatable:active`, $active_color of the sidebar's text
    // (_sidebars.scss:126-129 at libadwaita 1.10.0).
    let sides = c.beside_control_line(Edges::symmetric(0.0, SIDEBAR_ICON_INSET));
    let item = RuleBuilder::new(PartStyle::default())
        .base([
            corners(SIDEBAR_ITEM_CORNER_RADIUS),
            PartProp::MinSize([None, Some(SIDEBAR_ITEM_MIN_HEIGHT)]),
            // `sidebar.item` padding above and below: gnome-rows.md GN-91.19 (measured): 0
            PartProp::Padding(sides),
            // `sidebar.item` stroke, margin: gnome-rows.md GN-91.8 (measured): none but the gap
            PartProp::Stroke(Stroke::None),
            PartProp::Margin(Edges::ZERO),
            // `sidebar.item` focus: gnome-rows.md GN-92.15 (measured): the ring is on the row, 2
            // wide, its outer edge on the row's box, with the row's own corners of 9
            focus_ring(roles, FOCUS_RING_OFFSET, motion),
            // `sidebar.item` transition: gnome-rows.md GN-30, GN-73 (measured): in one frame
            PartProp::Transition(Some(NO_TRANSITION)),
        ])
        .base(clear_line(c))
        .rule(
            RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
            [fill(c.hover_layer)],
        )
        .rule(
            RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
            [fill(c.active_layer)],
        )
        // Selected: gnome.md 3.6 (_sidebars.scss:134-147, :189-193 at libadwaita 1.10.0); gnome-rows.md
        // GN-50 (measured): a layer of the text, never the accent, stronger hovered and pressed.
        .rule(
            RuleSelector::on(WidgetState::SELECTED),
            [layer(TOOLBAR_BUTTON_CHECKED_ALPHA)],
        )
        .rule(
            RuleSelector::on(WidgetState::SELECTED | WidgetState::HOVER)
                .except(WidgetState::DISABLED),
            [layer(FLAT_CHECKED_HOVER_ALPHA)],
        )
        .rule(
            RuleSelector::on(WidgetState::SELECTED | WidgetState::PRESSED)
                .except(WidgetState::DISABLED),
            [layer(FLAT_CHECKED_PRESSED_ALPHA)],
        )
        // Under high contrast a row with a fill has a line (gnome.md E29; gnome-rows.md GN-4,
        // measured).
        .rules(
            where_lined(
                c,
                [
                    RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
                    RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
                    RuleSelector::on(WidgetState::SELECTED),
                ],
            ),
            contrast_line(c),
        )
        .build();
    // Hovered, pressed and selected, the label as at rest: the row's rules set only
    // background-color (_sidebars.scss:126-147).
    let rest_label = placed(
        label(&typography.body, Some(c.window_foreground)),
        SIDEBAR_ITEM_MIN_HEIGHT,
    );
    let item_label = RuleBuilder::new(rest_label)
        .rules(
            [
                RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
                RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
                RuleSelector::on(WidgetState::SELECTED),
            ],
            [TextProp::Color(c.window_foreground)],
        )
        .build();
    // `sidebar.item_icon`, `sidebar.section_header`: gnome.md E20; gnome-rows.md GN-50 (measured):
    // 16, in the text's colour; Bold 11 in the text's colour
    let item_icon = RuleBuilder::new(IconStyle::default())
        .base([
            IconProp::Size(ICON_SMALL),
            IconProp::Color(c.window_foreground),
        ])
        .build();
    let mut sidebar = SidebarWidget::new(
        WidgetOrigin::Native,
        container,
        item,
        item_label,
        item_icon,
        RuleBuilder::new(button_label(typography, c.window_foreground)).build(),
        Some(SIDEBAR_ITEM_GAP),
    );
    sidebar.icon_inset = Some(sides.left);
    sidebar.icon_text_gap = Some(SIDEBAR_ICON_TEXT_GAP);
    let [min, max] = SIDEBAR_WIDTH_LIMITS.map(|limit| limit * text_scale);
    sidebar.width = Some(SidebarWidth::Fraction {
        of_window: SIDEBAR_WIDTH_FRACTION,
        min,
        max: Some(max),
    });
    // `sidebar.interaction`: gnome.md E35 (measured): GTK's list box
    sidebar.interaction = Some(SidebarInteraction::GtkListBox);
    sidebar
}

/// The popover's panel: its background and padding, the large corners
/// (0.7.2: `popover.border.corner_radius` is `defaults.border.corner_radius_lg`
/// where unstated, `resolve_border_inheritance`), its shadows, the first of
/// them its edge, and no outline.
fn popover_panel(c: &SchemeColors, layout: &LayoutMetrics) -> PartStyle {
    let mut panel = PartStyle::default();
    for prop in [
        fill(c.popover_background),
        PartProp::Stroke(Stroke::None),
        // `popover.border.corner_radius`: platform-facts.md (§2.16, §2.1.6), gnome.md 2.12
        corners(layout.corner_radius_lg),
        shadows(&outlined(POPOVER_SHADOWS, c.control_line())),
        PartProp::Padding(Edges::symmetric(
            POPOVER_PADDING_VERTICAL,
            POPOVER_PADDING_HORIZONTAL,
        )),
        // `popover.panel`, `menu.panel`, `combo_box.list`, `calendar.popup` transition:
        // gnome-rows.md GN-84.1 (measured); measured/gnome.md R2: whole in its first frame
        PartProp::Transition(Some(NO_TRANSITION)),
    ] {
        panel.apply(&prop);
    }
    panel
}

/// The popover: [`popover_panel`], its arrow in the panel's fill with
/// neither line nor shadow; its text in the window's.
fn popover(c: &SchemeColors, typography: &Typography, layout: &LayoutMetrics) -> PopoverWidget {
    let mut arrow = PartStyle::default();
    for prop in [
        fill(c.popover_background),
        PartProp::Stroke(Stroke::None),
        PartProp::Shadows(None),
        PartProp::MinSize(POPOVER_ARROW_SIZE.map(Some)),
    ] {
        arrow.apply(&prop);
    }
    let mut popover = PopoverWidget::new(
        WidgetOrigin::Native,
        popover_panel(c, layout),
        arrow,
        label(&typography.body, Some(c.window_foreground)),
    );
    // `popover.entrance_scale`: gnome-rows.md GN-84.1 (measured): at its full size from its first
    // frame to its last
    popover.entrance_scale = Some(1.0);
    popover
}

/// The switch: a track of exact sizes and corners, off and on (0.7.2:
/// `switch.checked_background` is `defaults.accent_color` where unstated),
/// with their hover colours; a thumb of an exact diameter and with a shadow,
/// its colour when off where stated, else its colour when on (0.7.2's
/// fallback of `unchecked_thumb_background`), hovered the on one's. 0.7.2 states no outline for either ("`None`
/// draws no outline"). Its label [`switch_label`], `AdwSwitchRow`'s title,
/// before the track, at least [`SWITCH_LABEL_GAP`] from it, the title taking
/// the row's free width. `state_glyphs` is the system's
/// [`switch_state_glyphs`](SystemOverrides::switch_state_glyphs).
fn switch(
    c: &SchemeColors,
    roles: &ColorRoles,
    typography: &Typography,
    state_glyphs: Option<bool>,
    motion: Motion,
) -> SwitchWidget {
    let size = [Some(SWITCH_TRACK_WIDTH), Some(SWITCH_TRACK_HEIGHT)];
    let [checked_hover, checked_pressed] = checked_layers(roles);
    let trough = c.window_foreground.mul_alpha(c.contrast.trough);
    let track = RuleBuilder::new(PartStyle::default())
        .base([
            fill(trough),
            PartProp::Stroke(Stroke::None),
            corners(SWITCH_TRACK_RADIUS),
            PartProp::MinSize(size),
            PartProp::MaxSize(size),
            focus_ring(roles, SWITCH_FOCUS_RING_OFFSET, motion),
            PartProp::Transition(Some(transition(STATE_TRANSITION, motion))),
        ])
        .rule(
            RuleSelector::on(WidgetState::CHECKED),
            // `switch.checked_background`: platform-facts.md (§2.21)
            [fill(roles.accent.fill)],
        )
        .rule(
            RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
            [fill(c.window_foreground.mul_alpha(c.contrast.trough_hover))],
        )
        // An on switch hovered and pressed: libadwaita's layers over the accent
        // ([`checked_layers`]; `&:checked { &:hover …; &:active … }`, _switch.scss:41-46 at
        // libadwaita 1.10.0), where 0.7.2 took its uncited `switch.hover_checked_background`.
        .rule(
            RuleSelector::on(WidgetState::HOVER | WidgetState::CHECKED)
                .except(WidgetState::DISABLED),
            [fill(checked_hover)],
        )
        // `switch:active`: $trough_active_color (_switch.scss:9 at libadwaita 1.10.0); a checked
        // switch takes its pressed layer.
        .rule(
            RuleSelector::on(WidgetState::PRESSED)
                .except(WidgetState::DISABLED)
                .except(WidgetState::CHECKED),
            [fill(layer_of(
                c.window_foreground,
                c.contrast.trough_pressed,
            ))],
        )
        .rule(
            RuleSelector::on(WidgetState::PRESSED | WidgetState::CHECKED)
                .except(WidgetState::DISABLED),
            [fill(checked_pressed)],
        )
        // Disabled, the off track as at rest, stated for DISABLED (spec §2, `from_state`):
        // `switch:disabled { filter: Opacity(var(--disabled-opacity)); }` fades the control and
        // changes no colour (_switch.scss:20-22 at libadwaita 1.10.0); an on one keeps the accent.
        .rule(
            RuleSelector::on(WidgetState::DISABLED).except(WidgetState::CHECKED),
            [fill(trough)],
        )
        .build();
    let thumb = RuleBuilder::new(PartStyle::default())
        .base([
            fill(c.switch_thumb_off.unwrap_or(c.switch_thumb)),
            PartProp::Stroke(Stroke::None),
            PartProp::Shadows(Some(Arc::from([SWITCH_THUMB_SHADOW]))),
            PartProp::MinSize([Some(SWITCH_THUMB_DIAMETER); 2]),
            PartProp::MaxSize([Some(SWITCH_THUMB_DIAMETER); 2]),
            // `switch.thumb` transition: gnome-rows.md GN-73 (measured): at its end in the first
            // frame
            PartProp::Transition(Some(NO_TRANSITION)),
        ])
        // Hovered, $slider_hover_color, white, the on thumb's: gnome.md 3.19 (_switch.scss:36-39
        // at libadwaita 1.10.0).
        .rule(
            RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
            [fill(c.switch_thumb)],
        )
        // The on thumb's diameter, `switch.thumb_diameter` (the constant's citation), stated for
        // `CHECKED` (spec §2, `from_state`).
        .rule(
            RuleSelector::on(WidgetState::CHECKED),
            [
                fill(c.switch_thumb),
                PartProp::MinSize([Some(SWITCH_THUMB_DIAMETER); 2]),
                PartProp::MaxSize([Some(SWITCH_THUMB_DIAMETER); 2]),
            ],
        )
        .build();
    let mut switch = SwitchWidget::new(
        WidgetOrigin::Native,
        track,
        thumb,
        switch_label(c, typography),
        // `label_side`, `label_gap_stretches`: libadwaita's labelled switch is `AdwSwitchRow`, its
        // title first and expanding (adw-action-row.ui:40-43), the switch a suffix at the row's
        // end (adw-switch-row.c:161; adw-action-row.ui:91-94, at libadwaita 1.10.0).
        Some(LabelSide::Leading),
        Some(SWITCH_LABEL_GAP),
        Some(true),
        state_glyphs,
        // `switch.disabled_opacity`: platform-facts.md (§2.21, §2.1.6)
        Some(roles.disabled_opacity),
    );
    // `switch.on_mark`: gnome-rows.md GN-83.24, GN-84.22 (measured): a line 2 x 12 with round ends,
    // 12 from the track's start, in the text's colour on the off track
    switch.on_mark = RuleBuilder::new(PartStyle::default())
        .base([
            PartProp::MinSize([Some(2.0), Some(12.0)]),
            corners(1.0),
            PartProp::Margin(Edges::new(0.0, 0.0, 0.0, 12.0)),
            fill(c.window_foreground),
        ])
        .rule(
            RuleSelector::on(WidgetState::CHECKED),
            // `switch.on_mark` on: gnome-rows.md GN-83.24, GN-84.22 (measured): white on the accent
            [fill(roles.accent.foreground)],
        )
        .build();
    // `switch.off_mark`: gnome-rows.md GN-83.24, GN-84.22 (measured): a ring 10 x 10 of a line 2
    // wide, 8 from the track's end, in the text's colour on the off track
    switch.off_mark = RuleBuilder::new(PartStyle::default())
        .base([
            PartProp::MinSize([Some(10.0); 2]),
            corners(5.0),
            PartProp::Margin(Edges::new(0.0, 8.0, 0.0, 0.0)),
            stroke(2.0, c.window_foreground),
        ])
        .rule(
            RuleSelector::on(WidgetState::CHECKED),
            // `switch.off_mark` on: gnome-rows.md GN-83.24, GN-84.22 (measured): white on the accent
            [stroke(2.0, roles.accent.foreground)],
        )
        .build();
    switch
}

/// The switch's label, `AdwSwitchRow`'s title: the row's text,
/// `view_fg_color` in a list and `card_fg_color` in a boxed list
/// (_lists.scss:5-7, :521; _misc.scss:202-204 at libadwaita 1.10.0), in the
/// body font, whose family, size and weight its rule leaves (:146-151); a
/// hovered, pressed or on row changes only its background and the switch's
/// (:75-78, :592-601; _switch.scss:8-9, :36-55; adw-switch-row.c:217-227);
/// insensitive, on or off, the row's text too, which the switch's
/// `disabled_opacity` fades once with the whole switch, as libadwaita fades the
/// title once (`label:disabled { filter: Opacity(var(--disabled-opacity)) }`,
/// _labels.scss:8-10; _colors.scss:320, :327).
fn switch_label(c: &SchemeColors, typography: &Typography) -> RuleSet<TextStyle, TextProp> {
    let same = [
        RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
        RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
        RuleSelector::on(WidgetState::CHECKED),
        RuleSelector::on(WidgetState::DISABLED),
    ];
    // An `AdwSwitchRow` and an `AdwExpanderRow` are one boxed row, of one least height.
    let title = placed(
        label(&typography.body, Some(c.window_foreground)),
        EXPANDER_HEADER_HEIGHT,
    );
    RuleBuilder::new(title)
        .rules(same, [TextProp::Color(c.window_foreground)])
        .build()
}

/// The dialog's title: the UI font at `size` and its own weight (0.7.2:
/// `dialog.title_font` is `defaults.font` where unstated).
fn dialog_title(typography: &Typography, size: FontSize, units: FontUnits) -> TextStyle {
    let mut title = label(&typography.body, None);
    title.size_px = font_px(size, units);
    title.defined_size = Some(size);
    title.weight = DIALOG_TITLE_WEIGHT;
    placed(title, 0.0)
}

/// The dialog's body: the UI font, its lines [`DIALOG_BODY_LINE_HEIGHT`]
/// times its size apart.
fn dialog_body(typography: &Typography) -> TextStyle {
    let mut body = label(&typography.body, None);
    body.line_height = DIALOG_BODY_LINE_HEIGHT * body.size_px;
    body.stated |= TextStated::LINE_HEIGHT;
    placed(body, 0.0)
}

/// The dialog: its panel in the dialog's background with the line inside its
/// edge and its shadows, its own corners, a least width and a greatest one
/// that grows with the text, as high as its content; the title's, the text's
/// and the buttons' padding; its
/// `title` ([`dialog_title`]), its body in the UI font (0.7.2:
/// `dialog.body_font` is `defaults.font` where unstated); centred over its
/// window, which it enters and leaves growing and fading on a spring; no
/// icon, on its buttons neither.
fn dialog(
    c: &SchemeColors,
    typography: &Typography,
    title: TextStyle,
    layout: &LayoutMetrics,
    direction: Direction,
    motion: Motion,
    text_scale: f32,
) -> DialogWidget {
    let greatest_width = (DIALOG_MAX_WIDTH * text_scale).min(DIALOG_MAX_WIDTH_LIMIT);
    let mut panel = PartStyle::default();
    for prop in [
        fill(c.dialog_background),
        // `dialog.border`: gnome.md 3.13; gnome-rows.md GN-56 (measured): 1 px inside the edge, its
        // first shadow's line outside it
        stroke(layout.border_width, c.window_inner_line),
        corners(DIALOG_CORNER_RADIUS),
        shadows(&outlined(DIALOG_SHADOWS, c.contrast.window_outline)),
        // The title's padding holds the room above the text.
        PartProp::Padding(physical_edges(
            Edges::new(
                0.0,
                DIALOG_PADDING_HORIZONTAL,
                DIALOG_BODY_PADDING_BOTTOM,
                DIALOG_PADDING_HORIZONTAL,
            ),
            direction,
        )),
        // `dialog.min_height`, `dialog.max_height` unstated: gnome.md 2.44: a dialog is as high as
        // its content (adw-alert-dialog.c:763-765 at libadwaita 1.10.0)
        PartProp::MinSize([Some(DIALOG_MIN_WIDTH), None]),
        PartProp::MaxSize([Some(greatest_width), None]),
    ] {
        panel.apply(&prop);
    }
    let mut dialog = DialogWidget::new(
        WidgetOrigin::Native,
        panel,
        title,
        dialog_body(typography),
        // `dialog.icon_size` unstated: gnome.md 2.46: an AdwAlertDialog has no icon
        IconStyle::default(),
        DIALOG_BUTTON_GAP,
        Some(DIALOG_BUTTON_ORDER),
        dialog_entrance(Some(DIALOG_ENTRANCE), motion),
    );
    dialog.entrance_scale = Some(DIALOG_ENTRANCE_SCALE);
    dialog.entrance_distance = Some(DIALOG_ENTRANCE_DISTANCE);
    dialog.entrance_transition = Some(transition(DIALOG_ENTRANCE_TRANSITION, motion));
    dialog.exit_transition = Some(transition(DIALOG_EXIT_TRANSITION, motion));
    // `dialog.placement`: gnome-rows.md GN-14 (measured): in the middle of its window
    dialog.placement = Some(DialogPlacement::Centered);
    // `dialog.button_icons`: measured/gnome.md; gnome-rows.md GN-56 (measured): none
    dialog.button_icons = Some(false);
    // `dialog.button`, `dialog.button_row_shares`, `dialog.text_align`: gnome.md E17; gnome-rows.md
    // GN-56 (measured): a response 44 high with corners of 12, the row shared evenly, heading and
    // body centred
    for prop in [
        PartProp::MinSize([None, Some(DIALOG_RESPONSE_HEIGHT)]),
        corners(DIALOG_RESPONSE_CORNER_RADIUS),
    ] {
        dialog.button.apply(&prop);
    }
    dialog.button_row_shares = Some(DialogButtonShares::Equal { min_shares: 1 });
    dialog.text_align = Some(DialogTextAlign::Center);
    dialog.title_close_gap = Some(DIALOG_TITLE_CLOSE_GAP);
    dialog.header_padding = Some(physical_edges(
        Edges::new(
            DIALOG_PADDING_TOP,
            DIALOG_PADDING_HORIZONTAL,
            DIALOG_TITLE_BODY_GAP,
            DIALOG_PADDING_HORIZONTAL,
        ),
        direction,
    ));
    dialog.footer_padding = Some(physical_edges(
        Edges::new(
            DIALOG_FOOTER_PADDING_TOP,
            DIALOG_PADDING_HORIZONTAL,
            DIALOG_PADDING_BOTTOM,
            DIALOG_PADDING_HORIZONTAL,
        ),
        direction,
    ));
    // `dialog.header_footer_from_outer_edge`: gnome-rows.md GN-56, GN-92.18 (measured): the title
    // and the buttons stand 32 and 24 from the panel's own edge, its line inside that
    dialog.header_footer_from_outer_edge = Some(true);
    // `dialog.area_line`: gnome-rows.md GN-92.11 (measured): on the last row above the buttons'
    // area, as wide as the dialog, while text lies below; never under the title, which scrolls
    // away with the text
    dialog.area_line = Some(Stroke::uniform(DIALOG_AREA_LINE_WIDTH, c.dialog_area_line));
    dialog.area_line_shade = Some(DIALOG_AREA_LINE_SHADE);
    dialog.area_line_placement = Some(DialogAreaLinePlacement::FooterOverMore);
    dialog
}

/// The size and the stroke of a check outside a check box, in a menu and in
/// a drop-down's row: the box's own.
fn check_icon() -> IconStyle {
    let mut icon = IconStyle::default();
    icon.apply(&IconProp::Size(CHECKBOX_INDICATOR_SIZE));
    icon.apply(&IconProp::StrokeWidth(Some(CHECK_MARK_STROKE_WIDTH)));
    icon
}

/// The combo box: `$button_color` with no outline, in the default border
/// colour, the default corners, no shadow, padded, of least sizes, its hover
/// fill; a button's label, the disabled text's colour when disabled (0.7.2:
/// `combo_box.disabled_text_color` is `defaults.disabled_text_color` where
/// unstated); its arrow's size, colour and shape; its list in a popover's
/// panel, round rows of which the pointer's alone is filled.
fn combo_box(
    c: &SchemeColors,
    roles: &ColorRoles,
    typography: &Typography,
    layout: &LayoutMetrics,
    direction: Direction,
    motion: Motion,
) -> ComboBoxWidget {
    // The trigger is a raised button and keeps `%button_basic_raised`'s fills (platform-facts.md
    // §2.24 background_color, hover_background; _buttons.scss:1-3, :28-42 at libadwaita 1.10.0;
    // _dropdowns.scss:1-12 adds no fill): the window text at BUTTON_ALPHA, BUTTON_HOVER_ALPHA and
    // BUTTON_PRESSED_ALPHA, translucent over what lies behind as libadwaita's `background-color`
    // is, where 0.7.2 stated the rest fill laid over the window and an uncited hover solid.
    let layer = |alpha: f32| fill(c.window_foreground.mul_alpha(alpha));
    let outline = || control_outline(c, roles, COMBO_BOX_BORDER_WIDTH);
    let field = RuleBuilder::new(PartStyle::default())
        .base([layer(BUTTON_ALPHA)])
        .base(outline())
        .base([
            // `combo_box.border.corner_radius`: platform-facts.md (§2.24, §2.1.6), gnome.md 2.12
            corners(layout.corner_radius),
            // `combo_box.border.shadow_enabled`: platform-facts.md §2.24 border.shadow_enabled: no
            // shadow
            PartProp::Shadows(None),
            PartProp::Padding(c.beside_control_line(physical_edges(
                Edges::symmetric(COMBO_BOX_PADDING_VERTICAL, COMBO_BOX_PADDING_HORIZONTAL),
                direction,
            ))),
            PartProp::MinSize([Some(COMBO_BOX_MIN_WIDTH), Some(COMBO_BOX_MIN_HEIGHT)]),
            // `combo_box.field` margin, focus: gnome-rows.md GN-15, GN-91.11 (measured)
            PartProp::Margin(Edges::ZERO),
            focus_ring(roles, FOCUS_RING_OFFSET, motion),
            // `combo_box.field` transition: gnome-rows.md GN-30, GN-73, GN-92.16 (measured on a
            // push button): a raised button
            PartProp::Transition(Some(transition(STATE_TRANSITION, motion))),
        ])
        // Hovered and pressed, the outline as at rest: the trigger is a raised button, whose
        // :hover and :active set only its background (_buttons.scss:35-42; _dropdowns.scss:1-12
        // adds no outline, at libadwaita 1.10.0).
        .rule(
            RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
            std::iter::once(layer(BUTTON_HOVER_ALPHA)).chain(outline()),
        )
        // Pressed: the trigger is a raised button, `&:active { background-color:
        // $button_active_color }` (_buttons.scss:3, :39-42; _dropdowns.scss:1-12 adds no fill, at
        // libadwaita 1.10.0).
        .rule(
            RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
            std::iter::once(layer(BUTTON_PRESSED_ALPHA)).chain(outline()),
        )
        .build();
    // Hovered and pressed, the label as at rest: no button rule sets `color` under :hover or
    // :active (_buttons.scss:28-56).
    let rest_label = placed(
        button_label(typography, c.window_foreground),
        COMBO_BOX_MIN_HEIGHT - 2.0 * COMBO_BOX_PADDING_VERTICAL,
    );
    let (selectors, color) =
        rest_color_rules(&rest_label, [WidgetState::HOVER, WidgetState::PRESSED]);
    let label = RuleBuilder::new(rest_label)
        .rules(selectors, color)
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            // `combo_box.disabled_text_color`: platform-facts.md (§2.24, §2.1.3)
            [TextProp::Color(roles.disabled_text)],
        )
        .build();
    // `combo_box.chevron`: gnome-rows.md GN-18 (measured): in the text's colour
    let chevron = RuleBuilder::new(IconStyle::default())
        .base([
            IconProp::Size(COMBO_BOX_ARROW_SIZE),
            IconProp::Color(c.window_foreground),
            IconProp::StrokeWidth(Some(ARROW_STROKE_WIDTH)),
        ])
        .build();
    let mut combo_box = ComboBoxWidget::new(
        WidgetOrigin::Native,
        field,
        label,
        chevron,
        None,
        // `combo_box.disabled_opacity`: platform-facts.md (§2.24, §2.1.6)
        Some(roles.disabled_opacity),
    );
    // `combo_box.list`: gnome-rows.md GN-83.6 (measured): the popover's panel with 6 of padding
    combo_box.list = RuleBuilder::new(popover_panel(c, layout))
        .base([
            PartProp::Padding(Edges::all(MENU_PANEL_PADDING)),
            // `combo_box.list` margin: gnome-rows.md GN-91.11 (measured): at the field's side and
            // foot
            PartProp::Margin(Edges::ZERO),
            PartProp::MaxSize([None, Some(COMBO_BOX_LIST_MAX_HEIGHT)]),
        ])
        .build();
    // `combo_box.item`, `combo_box.item_label`: gnome-rows.md GN-28, GN-83.6 (measured): a row 36
    // high, corners 9, the pointer's filled with fg 10 %, the chosen one marked and not filled; the
    // text in the window's colour in each
    combo_box.item = RuleBuilder::new(PartStyle::default())
        .base([
            PartProp::Fill(Paint::None),
            // `combo_box.item` stroke, shadows, margin: gnome-rows.md GN-83.6, GN-91.11 (measured)
            PartProp::Stroke(Stroke::None),
            PartProp::Shadows(None),
            PartProp::Margin(Edges::ZERO),
            corners(COMBO_BOX_ROW_CORNER_RADIUS),
            PartProp::MinSize([None, Some(COMBO_BOX_ROW_HEIGHT)]),
        ])
        .rule(
            RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
            [fill(layer_of(c.window_foreground, BUTTON_ALPHA))],
        )
        .build();
    combo_box.item_label =
        RuleBuilder::new(self::label(&typography.body, Some(c.window_foreground))).build();
    // `combo_box.item_check`, `combo_box.item_check_placement`: gnome-rows.md GN-83.6 (measured):
    // the chosen row's check at the row's end, 12 x 10, the check box's path (GN-17), in the
    // text's colour
    combo_box.item_check = RuleBuilder::new(check_icon())
        .base([IconProp::Color(c.window_foreground)])
        .build();
    combo_box.item_check_placement = Some(RowCheckPlacement::Trailing);
    combo_box.row_padding = Some(COMBO_BOX_ROW_PADDING);
    combo_box.chevron_shape = Some(arrow_mark(&BUTTON_ARROW_MARK_LINE));
    // `combo_box.placeholder`: gnome-rows.md GN-92.14 (measured): GTK has no placeholder; the one
    // text it shows with nothing chosen, "(None)" of an empty list, is in the field's own text
    // colour, #000006cc / #ffffff, not paler, and insensitive fades as an item's does
    combo_box.placeholder = RuleBuilder::new(TextStyle::default())
        .base([TextProp::Color(c.window_foreground)])
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            // `combo_box.disabled_text_color`: platform-facts.md (§2.24, §2.1.3)
            [TextProp::Color(roles.disabled_text)],
        )
        .build();
    // `combo_box.edit_focus`, `combo_box.edit_arrow_focus`: gnome-rows.md GN-92.28 (measured): 2 px
    // inside the entry's own edge whenever it has the focus, and inside the arrow's where the
    // keyboard shows it, a press on the arrow leaving it
    combo_box.edit_focus = Some(entry_ring(roles, motion));
    combo_box.edit_arrow_focus = Some(kept_at_press(keyboard_ring(
        roles,
        FOCUS_RING_OFFSET,
        motion,
    )));
    // `combo_box.edit_arrow_button`: gnome-rows.md GN-92.28 (measured): the arrow is a button
    // beside the entry, square where the two meet, with a button's corners at its end. At rest both
    // have one fill; hovered, pressed, and with the list open as pressed, the arrow's is a button's
    // (GN-38: the text at 15 and 30 %) where the entry's would be. The field's own fill lies under
    // this part, so each is the layer that makes the button's fill over it.
    let text = c.window_foreground;
    let over_field = |alpha: f32| {
        let (field, button) = (text.a * BUTTON_ALPHA, text.a * alpha);
        fill(layer_of(
            text.with_alpha(1.0),
            (button - field) / (1.0 - field),
        ))
    };
    // `combo_box.edit_arrow_button` corners: gnome-rows.md GN-92.28 (measured): a button's 9
    let round = layout.corner_radius;
    let (left, right) = match direction {
        Direction::Ltr => (0.0, round),
        Direction::Rtl => (round, 0.0),
    };
    // `combo_box.edit_arrow_button` stroke: gnome-rows.md GN-94.1, GN-93.6 (measured): the entry and
    // the arrow share one column, in which each one's fill, and under high contrast each one's
    // line, lies on the other's: over the field's fill, #000006 at 0.08 and white at 0.1, under high
    // contrast at 0.67 and 0.775. The arrow's fill of its state lies under it too
    let lines = c.contrast.control_line.into_iter().flat_map(|one| [one; 2]);
    let through: f32 = lines
        .chain([BUTTON_ALPHA])
        .map(|alpha| 1.0 - text.a * alpha)
        .product();
    let join = StrokeSide {
        width: CONTROL_LINE_WIDTH,
        paint: Paint::Solid(layer_of(text.with_alpha(1.0), 1.0 - through)),
    };
    let none = StrokeSide::default;
    let (at_left, at_right) = match direction {
        Direction::Ltr => (join, none()),
        Direction::Rtl => (none(), join),
    };
    combo_box.edit_arrow_button = RuleBuilder::new(PartStyle::default())
        .base([
            PartProp::Fill(Paint::None),
            PartProp::Stroke(Stroke::sides(
                none(),
                at_right,
                none(),
                at_left,
                StrokeAlign::Inside,
            )),
            PartProp::Corners(Corners {
                radius: CornerRadius::PerCorner {
                    top_left: left,
                    top_right: right,
                    bottom_right: right,
                    bottom_left: left,
                },
                curve: CornerCurve::Circular,
            }),
            PartProp::Margin(Edges::ZERO),
            PartProp::MinSize([Some(COMBO_BOX_EDIT_ARROW_WIDTH), None]),
            PartProp::MaxSize([Some(COMBO_BOX_EDIT_ARROW_WIDTH), None]),
            // `combo_box.edit_arrow_button` transition: gnome-rows.md GN-30, GN-73, GN-92.16
            // (measured on a push button): a raised button
            PartProp::Transition(Some(transition(STATE_TRANSITION, motion))),
        ])
        .rule(
            RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
            [over_field(BUTTON_HOVER_ALPHA)],
        )
        .rules(
            [WidgetState::PRESSED, WidgetState::OPEN]
                .map(|state| RuleSelector::on(state).except(WidgetState::DISABLED)),
            [over_field(BUTTON_PRESSED_ALPHA)],
        )
        .build();
    // `combo_box.interaction`: gnome.md E35 (measured): GTK's drop-down
    combo_box.interaction = Some(ComboBoxInteraction::GtkDropDown);
    combo_box
}

/// The segmented control: a track of `$button_color` with no outline, the
/// default corners, no shadow, padded around its segments; segments of a
/// least height, padded, their hover fill and the selected one's own fill
/// and text, a button's label, disabled [`strongly_disabled`].
fn segmented_control(
    c: &SchemeColors,
    roles: &ColorRoles,
    typography: &Typography,
    layout: &LayoutMetrics,
    direction: Direction,
    motion: Motion,
) -> SegmentedControlWidget {
    // `segmented_control.background_color`: platform-facts.md §2.25 background_color:
    // AdwToggleGroup's `background: $button_color`, `color-mix(in srgb, currentColor 10%,
    // transparent)` (_toggle-group.scss:12, _buttons.scss:1 at libadwaita 1.10.0), the window text
    // at BUTTON_ALPHA, translucent over what lies behind as libadwaita's `background` is, where
    // 0.7.2 stated it laid over the window.
    let track = RuleBuilder::new(PartStyle::default())
        .base([
            fill(c.window_foreground.mul_alpha(BUTTON_ALPHA)),
            // `segmented_control.border.color`, `segmented_control.border.line_width`:
            // platform-facts.md (§2.25): none; AdwToggleGroup sets no `border`, its inset line is
            // drawn only under `prefers-contrast: more` (_toggle-group.scss:9-27 at libadwaita
            // 1.10.0; gnome.md 1.37), where 0.7.2 took the default border
            contrast_line(c).unwrap_or(PartProp::Stroke(Stroke::None)),
            // `segmented_control.border.corner_radius`: platform-facts.md (§2.25, §2.1.6)
            corners(layout.corner_radius),
            // `segmented_control.border.shadow_enabled`: platform-facts.md §2.25
            // border.shadow_enabled: none
            PartProp::Shadows(None),
            PartProp::Padding(c.beside_control_line(Edges::all(SEGMENT_GROUP_PADDING))),
        ])
        .build();
    let segment = RuleBuilder::new(PartStyle::default())
        .base([
            // `segmented_control.segment` fill, stroke, shadows: gnome-rows.md GN-91.17 (measured):
            // none but the chosen one's
            PartProp::Fill(Paint::None),
            PartProp::Stroke(Stroke::None),
            PartProp::Shadows(None),
            PartProp::MinSize([None, Some(SEGMENT_HEIGHT)]),
            PartProp::Padding(c.beside_control_line(physical_edges(
                Edges::symmetric(SEGMENT_PADDING_VERTICAL, SEGMENT_PADDING_HORIZONTAL),
                direction,
            ))),
            // `segmented_control.segment` corners: platform-facts.md (§2.25),
            // `border.corner_radius`: every toggle rounds all four corners to the group's radius
            // less its padding,
            // `> toggle { border-radius: calc(#{$button_radius} - var(---group-padding)) }`
            // (_toggle-group.scss:29, :10 at libadwaita 1.10.0), `$button_radius: 9px`
            // (_common.scss:8), the track's corners: 9 − 3 = 6.
            corners(layout.corner_radius - SEGMENT_GROUP_PADDING),
            focus_ring(roles, SEGMENT_FOCUS_RING_OFFSET, motion),
            // `segmented_control.segment` margin: gnome-rows.md GN-83.7 (measured): none but the
            // gap
            PartProp::Margin(Edges::ZERO),
            // `segmented_control.segment` transition: gnome.md E118
            PartProp::Transition(Some(transition(STATE_TRANSITION, motion))),
        ])
        .base(clear_line(c))
        // Hovered and pressed, no outline: a toggle's :hover, :active and .keyboard-activating
        // set only its background (_toggle-group.scss:65-71 at libadwaita 1.10.0), its inset
        // line is drawn only under prefers-contrast: more (:73-77), the selected one's too.
        .rules(
            [
                RuleSelector::on(WidgetState::HOVER)
                    .except(WidgetState::DISABLED)
                    .except(WidgetState::SELECTED),
                RuleSelector::on(WidgetState::PRESSED)
                    .except(WidgetState::DISABLED)
                    .except(WidgetState::SELECTED),
            ],
            [contrast_line(c).unwrap_or(PartProp::Stroke(Stroke::None))],
        )
        .rules(
            where_lined(c, [RuleSelector::on(WidgetState::SELECTED)]),
            contrast_line(c),
        )
        // Hovered: AdwToggleGroup's `toggle:hover { background-color: $hover_color }`, the window
        // text at 7 %, a layer over the group's fill (platform-facts.md §2.25 hover_background;
        // _toggle-group.scss:65-67, _colors.scss:268 at libadwaita 1.10.0), the toolbar's
        // TOOLBAR_BUTTON_HOVER_ALPHA, where 0.7.2 stated an uncited solid.
        .rule(
            RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
            [fill(layer_of(
                c.window_foreground,
                TOOLBAR_BUTTON_HOVER_ALPHA,
            ))],
        )
        // Pressed: AdwToggleGroup's toggle :active, $active_color, the window text at 16 %
        // (_toggle-group.scss:69-70, _colors.scss:269 at libadwaita 1.10.0), the toolbar's
        // TOOLBAR_BUTTON_PRESSED_ALPHA.
        .rule(
            RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
            [fill(layer_of(
                c.window_foreground,
                TOOLBAR_BUTTON_PRESSED_ALPHA,
            ))],
        )
        .rule(
            RuleSelector::on(WidgetState::SELECTED),
            [fill(c.segment_selected)],
        )
        // `segmented_control.segment(SELECTED)` shadows: gnome.md E6; gnome-rows.md GN-83.7
        // (measured); disabled none (gnome.md E8, measured)
        .rule(
            RuleSelector::on(WidgetState::SELECTED).except(WidgetState::DISABLED),
            [shadows(&SEGMENT_SELECTED_SHADOWS)],
        )
        .build();
    // Hovered and pressed, the label as at rest: the toggle sets `color` only when :checked
    // (_toggle-group.scss:65-81). Disabled, at 0.3 of its opacity, the group's track and the
    // selected toggle's fill at half (gnome.md E8, measured).
    let rest_label = placed(
        button_label(typography, c.window_foreground),
        SEGMENT_HEIGHT - 2.0 * SEGMENT_PADDING_VERTICAL,
    );
    let (selectors, color) =
        rest_color_rules(&rest_label, [WidgetState::HOVER, WidgetState::PRESSED]);
    let label = RuleBuilder::new(rest_label)
        .rules(selectors, color)
        .rule(
            RuleSelector::on(WidgetState::SELECTED),
            [TextProp::Color(c.segment_selected_foreground)],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [TextProp::Color(strongly_disabled(c.window_foreground))],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED | WidgetState::SELECTED),
            [TextProp::Color(strongly_disabled(
                c.segment_selected_foreground,
            ))],
        )
        .build();
    // The line between toggles: AdwToggleGroup's `> separator` (_toggle-group.scss:141-159 at
    // libadwaita 1.10.0) draws GtkSeparator's `background: $border_color` (_misc.scss:21-22), the
    // splitter's line (currentColor at --border-opacity, `splitter_line`); a separator the group
    // marks `.hidden` draws nothing (_toggle-group.scss:152-154). It is asked for with the states of
    // both its neighbours: gnome.md E7; gnome-rows.md GN-83.7 (measured): none on either side of a
    // selected, a hovered and a pressed toggle, and none beside a selected one in a disabled group
    // (the sheet's `toggle_group__disabled`).
    let separator_size = [
        Some(SEGMENT_SEPARATOR_WIDTH),
        Some(SEGMENT_SEPARATOR_HEIGHT),
    ];
    let separator = RuleBuilder::new(PartStyle::default())
        .base([
            fill(c.splitter_line),
            // `segmented_control.separator` stroke: gnome-rows.md GN-83.7 (measured): a fill alone
            PartProp::Stroke(Stroke::None),
            PartProp::MinSize(separator_size),
            PartProp::MaxSize(separator_size),
        ])
        .rules(
            [
                RuleSelector::on(WidgetState::SELECTED),
                RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
                RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
            ],
            [PartProp::Fill(Paint::None)],
        )
        .build();
    let mut segmented = SegmentedControlWidget::new(
        WidgetOrigin::Native,
        track,
        segment,
        label,
        separator,
        SEGMENT_SEPARATOR_WIDTH,
        // `segmented_control.disabled_opacity`: platform-facts.md (§2.25, §2.1.6)
        Some(roles.disabled_opacity),
    );
    segmented.segment_gap = Some(SEGMENT_GAP);
    segmented
}

/// The card: its fill where stated, else the view's background (0.7.2:
/// `card.background_color` is `defaults.surface_color` where unstated), its
/// corners, its own focus ring, its shadows, the first of them its edge, and
/// no outline; hovered and pressed, as an
/// activatable card, a layer of the window's text over its fill.
fn card(c: &SchemeColors, roles: &ColorRoles, motion: Motion) -> CardWidget {
    let background = c.card_background.unwrap_or(c.view_background);
    let layer = |alpha: f32| fill(layer_of(c.window_foreground, alpha).composite_over(background));
    let container = RuleBuilder::new(PartStyle::default())
        // platform-facts.md (§2.26) border.color, border.line_width: none; `.card` sets no border,
        // its outline is the first of its box shadows (_misc.scss:201-208 at libadwaita 1.10.0)
        .base([
            fill(background),
            corners(CARD_CORNER_RADIUS),
            PartProp::Stroke(Stroke::None),
            shadows(&outlined(CARD_SHADOWS, c.control_line())),
            // `card.container` padding: gnome-rows.md GN-91.14 (measured): none, its content's room
            // is the application's
            PartProp::Padding(Edges::ZERO),
            focus_ring(roles, CARD_FOCUS_RING_OFFSET, motion),
        ])
        // gnome.md E13; gnome-rows.md GN-53, GN-83.14 (measured): fg 4 % hovered, 8 % pressed
        // over the card's fill
        .rule(
            RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
            [layer(VIEW_HOVER_ALPHA)],
        )
        .rule(
            RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
            [layer(CARD_PRESSED_ALPHA)],
        )
        .build();
    CardWidget::new(WidgetOrigin::Native, container)
}

/// The expander: the boxed list's fill, corners and shadows, the card's,
/// with no outline; a header of a least
/// height, padded, its hover fill, its own focus ring 1 px inside it; the
/// arrow's size, side and gap, its colour the dimmed text's, open the
/// accent's standalone one; the content unindented; the frame
/// drawn.
fn expander(
    c: &SchemeColors,
    roles: &ColorRoles,
    typography: &Typography,
    direction: Direction,
    motion: Motion,
) -> ExpanderWidget {
    // The frame's fill: platform-facts.md (§2.27) frame_enabled: the `list.boxed-list` holding the
    // row is a card (`@extend %card`, _lists.scss:520-521 at libadwaita 1.10.0), which fills
    // var(--card-bg-color) (§2.26 background_color; _misc.scss:203), the card's ([`card`]).
    let container = RuleBuilder::new(PartStyle::default())
        // `card.background_color`: platform-facts.md (§2.26, §2.1.3)
        .base(c.card_background.or(roles.view.background).map(fill))
        // `expander.border`: gnome.md 3.21: the card's shadows, the first of them its edge, and no
        // border
        .base([
            PartProp::Stroke(Stroke::None),
            corners(EXPANDER_CORNER_RADIUS),
            shadows(&outlined(CARD_SHADOWS, c.control_line())),
        ])
        .build();
    let header = RuleBuilder::new(PartStyle::default())
        .base([
            // `expander.header` fill: gnome-rows.md GN-91.17 (measured): none at rest
            PartProp::Fill(Paint::None),
            PartProp::MinSize([None, Some(EXPANDER_HEADER_HEIGHT)]),
            PartProp::Padding(physical_edges(
                Edges::symmetric(EXPANDER_PADDING_VERTICAL, EXPANDER_PADDING_HORIZONTAL),
                direction,
            )),
            focus_ring(roles, EXPANDER_HEADER_FOCUS_RING_OFFSET, motion),
        ])
        .rule(
            RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
            [fill(layer_of(c.window_foreground, BOXED_ROW_HOVER_ALPHA))],
        )
        // Pressed: the header is a %boxed_list_row (_lists.scss:524-526), whose activatable
        // :active fill is the text at 8 % (_lists.scss:352-360 at libadwaita 1.10.0).
        .rule(
            RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
            [fill(c.view_active)],
        )
        .build();
    let arrow = RuleBuilder::new(IconStyle::default())
        .base([
            IconProp::Size(EXPANDER_ARROW_SIZE),
            IconProp::Color(layer_of(c.window_foreground, c.contrast.dim)),
            IconProp::StrokeWidth(Some(ARROW_STROKE_WIDTH)),
        ])
        // Open, the arrow whole and in the accent's standalone colour: gnome.md 1.22
        // (_lists.scss:408-415 at libadwaita 1.10.0).
        .rule(
            RuleSelector::on(WidgetState::OPEN),
            [IconProp::Color(c.accent_standalone)],
        )
        .build();
    // Hovered and pressed, the title as at rest: %boxed_list_row's :hover and :active set only
    // background-color (_lists.scss:352-360).
    let title = placed(label(&typography.body, None), EXPANDER_HEADER_HEIGHT);
    let (selectors, color) = rest_color_rules(&title, [WidgetState::HOVER, WidgetState::PRESSED]);
    ExpanderWidget::new(
        WidgetOrigin::Native,
        container,
        header,
        RuleBuilder::new(title).rules(selectors, color).build(),
        arrow,
        Some(EXPANDER_ARROW_SIDE),
        Some(EXPANDER_ARROW_GAP),
        Some(EXPANDER_CONTENT_INDENT),
        Some(EXPANDER_FRAME_ENABLED),
    )
}

/// The tree, `GtkTreeExpander` in a list's or a table's rows (GN-95.1 to
/// GN-95.7): the arrow in the row's text's colour in every state, in a box of
/// the text's height, at the row's own padding; no look of its own under the
/// pointer, no lines and no motion.
fn tree(c: &SchemeColors, roles: &ColorRoles, typography: &Typography) -> TreeWidget {
    let arrow = RuleBuilder::new(IconStyle::default())
        .base([
            IconProp::Size(TREE_ARROW_SIZE),
            IconProp::StrokeWidth(Some(ARROW_STROKE_WIDTH)),
            IconProp::Color(c.window_foreground),
        ])
        .rule(
            RuleSelector::on(WidgetState::SELECTED),
            // `list.selection_text_color`: platform-facts.md (§2.15), gnome.md 1.6
            [IconProp::Color(roles.selection.foreground)],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            // `tree.arrow` DISABLED: gnome-rows.md GN-95.3 (measured): insensitive the arrow at
            // 0.5, under high contrast at 0.4; platform-facts.md (§2.1.6) `disabled_opacity`
            [IconProp::Color(layer_of(
                c.window_foreground,
                roles.disabled_opacity,
            ))],
        )
        .build();
    let arrow_button = RuleBuilder::new(PartStyle::default())
        // `tree.arrow_button` height: gnome-rows.md GN-95.1, GN-95.5 (measured): the text's, 18,
        // and 27 at the text scale 1.5
        .base([PartProp::MinSize([
            Some(TREE_ARROW_WIDTH),
            Some(typography.body.line_height),
        ])])
        .build();
    let mut tree = TreeWidget::new(WidgetOrigin::Native, arrow, arrow_button);
    tree.indent = Some(TREE_INDENT);
    tree.arrow_gap = Some(TREE_ARROW_GAP);
    tree.arrow_shape = Some(arrow_mark(&TREE_ARROW_MARK_LINE));
    // `tree.arrow_mirrored`: gnome-rows.md GN-95.3 (measured)
    tree.arrow_mirrored = Some(true);
    // `tree.toggles_at_press`: gnome-rows.md GN-89.12, GN-95.6 (measured)
    tree.toggles_at_press = Some(false);
    // `tree.highlight_after_arrow`: gnome-rows.md GN-95.4 (measured)
    tree.highlight_after_arrow = Some(false);
    // `tree.rows_transition`: gnome-rows.md GN-95.7 (measured)
    tree.rows_transition = Some(NO_TRANSITION);
    tree
}

/// The group box, `GtkFrame`: a round frame with no fill, its title in the
/// window's text at its top start, inside it.
fn group_box(c: &SchemeColors, typography: &Typography) -> GroupBoxWidget {
    GroupBoxWidget::new(
        WidgetOrigin::Native,
        RuleBuilder::new(PartStyle::default())
            .base([
                PartProp::Fill(Paint::None),
                stroke(GROUP_BOX_BORDER_WIDTH, c.frame),
                corners(GROUP_BOX_CORNER_RADIUS),
                // `group_box.container` shadows: gnome-rows.md GN-91.14 (measured)
                PartProp::Shadows(None),
                // `group_box.container` padding: gnome-rows.md GN-91.18, GN-92.13 (measured): round
                // a text, on all four sides with no title over it. It is the text's own room in
                // the frame: another child (a box of 50 x 40) has none and stands at the line's
                // inner edge; the model has one room for whatever stands in the box
                PartProp::Padding(Edges::all(GROUP_BOX_TITLE_INSET)),
            ])
            .build(),
        RuleBuilder::new(label(&typography.body, Some(c.window_foreground))).build(),
        Some(TitleAlign::Start),
        Some(GROUP_BOX_TITLE_PADDING),
    )
}

/// The message, `AdwBanner`: a bar of a least height, with neither line nor
/// corners, the same for each kind of message, its fill unstated under a
/// palette; its text bold and centred.
fn message(c: &SchemeColors, typography: &Typography) -> MessageWidget {
    let mut message = MessageWidget::new(
        WidgetOrigin::Native,
        RuleBuilder::new(PartStyle::default())
            .base(c.banner_background.map(fill))
            .base([
                PartProp::Stroke(Stroke::None),
                PartProp::Corners(Corners::NONE),
                PartProp::MinSize([None, Some(MESSAGE_MIN_HEIGHT)]),
                PartProp::Padding(Edges::all(MESSAGE_PADDING)),
            ])
            .build(),
        RuleBuilder::new(placed(
            button_label(typography, c.window_foreground),
            MESSAGE_MIN_HEIGHT - 2.0 * MESSAGE_PADDING,
        ))
        .build(),
        RuleBuilder::new(IconStyle::default()).build(),
        None,
    );
    // `message.label_align`: gnome-rows.md GN-60 (measured): the title centred
    message.label_align = Some(TitleAlign::Center);
    message
}

/// The badge, the view switcher's: fully round, in the accent, the same for
/// each kind of status; its text small and bold.
fn badge(roles: &ColorRoles, typography: &Typography) -> BadgeWidget {
    // `badge.label`: gnome.md E67: white, the accent's own text
    let mut text = button_label(typography, roles.accent.foreground);
    text.size_px *= BADGE_FONT_FACTOR;
    text.defined_size = text
        .defined_size
        .map(|size| scaled(size, BADGE_FONT_FACTOR));
    BadgeWidget::new(
        WidgetOrigin::Native,
        RuleBuilder::new(PartStyle::default())
            .base([
                // `badge.container`: gnome.md E67: in the accent
                fill(roles.accent.fill),
                // `badge.container` stroke: gnome-rows.md GN-91.14 (measured)
                PartProp::Stroke(Stroke::None),
                corners(BADGE_MIN_HEIGHT / 2.0),
                PartProp::Padding(Edges::symmetric(0.0, BADGE_PADDING_HORIZONTAL)),
                PartProp::MinSize([None, Some(BADGE_MIN_HEIGHT)]),
            ])
            .build(),
        RuleBuilder::new(placed(text, BADGE_MIN_HEIGHT)).build(),
    )
}

/// The calendar: in a frame on the view's background; the month and the year
/// in the UI font; the chosen day on the accent, today over a line, another
/// month's days fainter; no day of rest's colour; a date field's popup,
/// which no widget of GTK's or libadwaita's has, as a calendar put in a
/// popover.
fn calendar(
    c: &SchemeColors,
    roles: &ColorRoles,
    typography: &Typography,
    layout: &LayoutMetrics,
) -> CalendarWidget {
    let mut calendar = CalendarWidget::new(
        WidgetOrigin::Native,
        // `calendar.holiday`: gnome-rows.md GN-83.15 (measured): Saturdays and Sundays as weekdays
        None,
        // `calendar.title`: the sheet's `calendar__rest` (gnome-rows.md GN-61, measured), its line in
        // the height of the buttons beside it (GN-91.1)
        placed(
            label(&typography.body, Some(c.window_foreground)),
            BUTTON_MIN_HEIGHT,
        ),
        None,
        None,
        None,
    );
    // `calendar.popup`: gnome.md E60 (measured): the popover's panel, 8 of padding
    calendar.popup = popover_panel(c, layout);
    // `calendar.container`: gnome.md E31; gnome-rows.md GN-61 (measured): a frame of fg 15 % on the
    // view's background; in a popover a calendar has neither (E60). Under high contrast, not read
    // (GN-83.15), derived: fg 15 % is $border_color, 50 % there (gnome.md 1.37)
    let line = layer_of(c.window_foreground, c.contrast.border);
    for prop in [
        fill(c.view_background),
        stroke(CALENDAR_FRAME_WIDTH, line),
        // `calendar.container` corners: gnome-rows.md GN-91.5 (measured)
        PartProp::Corners(Corners::NONE),
    ] {
        calendar.container.apply(&prop);
    }
    // `calendar.day`, `calendar.day_label`: gnome.md E31; gnome-rows.md GN-61, GN-83.15 (measured):
    // the chosen day the accent in a box 37 x 24 with corners of 9, its number the accent's text;
    // today no fill, a line of fg 15 % along the box's bottom, its number in the text's colour; a
    // day of another month at 30 % of it. How a chosen today looks was not read.
    let chosen = RuleSelector::on(WidgetState::SELECTED).except(WidgetState::DISABLED);
    let today = RuleSelector::on(WidgetState::NONE)
        .except(WidgetState::SELECTED)
        .matcher(Some(CalendarDay::Today));
    calendar.day = RuleBuilder::new(PartStyle::default())
        .base([
            // `calendar.day` fill, stroke: gnome-rows.md GN-91.17 (measured): none
            PartProp::Fill(Paint::None),
            PartProp::Stroke(Stroke::None),
            PartProp::MinSize(CALENDAR_DAY_SIZE),
            corners(CALENDAR_DAY_CORNER_RADIUS),
        ])
        // `calendar.day` SELECTED: gnome.md E31: in the accent
        .rule(chosen, [fill(roles.accent.fill)])
        .rule(
            today,
            [
                PartProp::Corners(Corners::NONE),
                bottom_line(CALENDAR_TODAY_LINE_WIDTH, line),
            ],
        )
        .build();
    calendar.day_label = RuleBuilder::new(label(&typography.body, Some(c.window_foreground)))
        .rule(
            RuleSelector::on(WidgetState::NONE).matcher(Some(CalendarDay::OtherMonth)),
            [TextProp::Color(layer_of(
                c.window_foreground,
                CALENDAR_OTHER_MONTH_OPACITY,
            ))],
        )
        // `calendar.day_label` SELECTED: gnome.md E31; gnome-rows.md GN-61 (measured)
        .rule(chosen, [TextProp::Color(roles.accent.foreground)])
        .build();
    calendar
}

/// The rich text: GTK's markup has no list and no quote, and one paragraph
/// follows the other with no gap.
fn rich_text() -> RichTextWidget {
    let mut text = RichTextWidget::unstated(WidgetOrigin::Native);
    // `rich_text.block_spacing`: gnome.md E32; gnome-rows.md GN-83.16 (measured)
    text.block_spacing = Some(0.0);
    text
}

/// An arrow of round strokes through `line`, pointing down.
fn arrow_mark(line: &[[f32; 2]]) -> MarkShape {
    MarkShape::Lines {
        lines: Arc::from([Arc::from(line)]),
        round: true,
    }
}

/// libadwaita's marks: the check, the bar of a half-checked box and the
/// arrow, each in its unit square.
fn marks() -> Marks {
    Marks {
        check: Some(arrow_mark(&CHECK_MARK_LINE)),
        mixed: Some(MarkShape::Boxes {
            boxes: Arc::from(MIXED_MARK_BOX),
            corner_radius: MIXED_MARK_CORNER_RADIUS,
        }),
        arrow: Some(arrow_mark(&ARROW_MARK_LINE)),
    }
}

#[cfg(test)]
mod accent_tests;
#[cfg(test)]
mod contrast_tests;
#[cfg(test)]
mod part_tests;
#[cfg(test)]
mod size_tests;
#[cfg(all(test, feature = "serde"))]
mod snapshots;
#[cfg(test)]
mod tests;
