//! The `macos-monterey`, `macos-tahoe` and `macos-golden-gate` presets'
//! builder (spec §6): AppKit from macOS 12 Monterey to 15 Sequoia, and
//! AppKit's Liquid Glass look of macOS 26 Tahoe and of macOS 27 Golden Gate,
//! light and dark.
//!
//! `macos-golden-gate` is `macos-tahoe` but for what macOS 27 was read to
//! draw otherwise; what this page says of `macos-tahoe` holds for it too.
//! The presets share the builder and differ in their constants: each
//! has its own table of colours per scheme ([`SchemeColors`]) and its own
//! generation of metrics, fonts and other constants ([`Generation`]), each
//! constant with the citation its 0.7.2 TOML gives it. The builder runs in
//! three steps: the preset's constants for the scheme resolved for, with the
//! system's settings ([`ResolveInputs`]) laid over them as the 0.7.2 reader
//! writes them over its preset ([`resolve`]); the colour roles and the
//! globals made from them; the widgets derived from the roles, the globals
//! and the constants. A widget's colour that is a role's colour is taken
//! from the roles, not from a second copy of the constant.
//!
//! The active palette ([`ResolveInputs::palette`]) and then an explicit
//! accent ([`ResolveInputs::accent`]) are laid over the system's settings
//! (spec §6, resolution step 2, layer 3). A palette states the roles its
//! slots name (spec §7, "The roles a palette states"), and each slot whose
//! AppKit colour has the slot's name replaces that colour and every widget
//! colour the preset takes from it ([`lay_palette_over`]): `window_bg` is
//! `windowBackgroundColor`, the window's background (0.7.2's
//! `defaults.background_color`), so also the window's frame and every panel
//! and bar the preset fills with it (the menu bar's, the toolbar's, the
//! status bar's) and the menu's panel, whose measured composite is the
//! window's material;
//! the tabs at rest keep the alpha of their measured fill, [`SchemeColors::tab_fill`];
//! `view_bg` is `controlBackgroundColor`, the view's
//! background (`defaults.surface_color`), so also the calendar's ground, the
//! list's
//! (`list.background_color`, the same colour) with its header, which AppKit
//! draws in the table's fill, and its alternate rows, the text field's, the
//! text view's and the slider's knob where
//! the scheme states no knob colour, and, as far towards the text as AppKit's
//! are and at AppKit's alpha, the scroll bar's groove, knob and lines, the
//! grooves of the slider, the progress bar and a switch that is off, the
//! slider's ticks, the knobs, the check box's and the radio button's fills
//! that are not in the accent, and the selections without the focus, the
//! sidebar's too, whose text is `foreground`;
//! `sidebar_bg` is the sidebar's material, so its pane; `tooltip_bg`
//! is the tooltip's panel; `foreground` is `labelColor`, the window's text,
//! in which the preset letters its widgets, the sidebar's items
//! (`sidebar.font.color`, `labelColor`) and the tooltip's text, the text
//! of the controls, of the list's header and, at the preset's alpha, of the
//! placeholder, and the text of the eight surfaces (§7: one text colour); `foreground_muted` is
//! `secondaryLabelColor`, so the path control's items, a list row's icon,
//! its header's sort arrow, the calendar's weekdays, and a menu's shortcuts
//! and headings and the sidebar's headings; `border` is
//! `separatorColor`, so every outline drawn in the
//! default border, the text field's line (not where Increase Contrast draws a
//! stronger one) and the separator; `link` is `linkColor`; `caret` is
//! `textInsertionPointColor`; `error`, `warning`, `success` and `info` are
//! the status fills, `error` the destructive button's label and tint too;
//! `accent` is written as given as an explicit accent is
//! (below), and `accent_fg` is the text on it; `selection_bg` and
//! `selection_fg` are the selection's, which the text selection takes, and
//! the hovered menu item's text is the selection's text, as it is drawn on
//! the selection. Of the slots with no AppKit colour of their name,
//! `divider` states its role alone; `header_bg` is the title bar's, in every
//! window; `surface_bg` states the card's, the dialog's and
//! the popover's, so their panels, and is the button's and the pop-up
//! button's (spec §5, "Accent and gradients"), and, as far towards the text
//! as AppKit's are, a pressed tab's and segment's, a selected one's that is
//! not in the accent and a toolbar button's, lettered in `foreground`, which
//! at AppKit's alpha is a tab at rest and the segmented control's track too;
//! under Increase Contrast these, the scroll bar, the grooves, the knobs, the
//! boxes, the selections without the focus, the destructive button and
//! the menu's shortcuts and headings keep their own.
//! Every other colour keeps the
//! value of the layers below: the outlines of
//! their own, the disabled text, the grid's lines, the title bar's buttons,
//! the spinner, the status colours' text where it is readable
//! ([`Palette::text_on`]), the scrim, the search
//! match and the spelling mark.
//!
//! The accent's role is the accent as AppKit reports it (the system's, a
//! palette's `accent` or an explicit one). What AppKit paints from it
//! differs from it and from part to part, and follows the accent in force:
//! the default button's and every checked fill, the filled part of a slider
//! and a progress bar, `macos-tahoe`'s selected segment and the menu's
//! highlighted item are [`AccentPaints`], by the fits to the eight accents
//! of System Settings ([`accents`]; spec §5, "Accent and gradients"). Where
//! only tables exist (every painted part of `macos-monterey`, the menu's
//! highlighted item of `macos-tahoe`), an accent of the application's or of
//! a palette's own is painted as given, pressed too. The selection's
//! background, the text selection's pale ground and the focus ring are the
//! colours AppKit reports for the accent, by their fits; the caret is the
//! accent, unless a palette states one ([`lay_accent_over`]). The link, the
//! status colours, the unfocused selection and the text in the text
//! selection keep the value of the layers below, as AppKit keeps them under
//! another accent. The text on the accent and on the selection is AppKit's
//! white (`alternateSelectedControlTextColor`) under a system's accent; under
//! an explicit one it is white or black ([`text_on_accent`]). An explicit
//! accent over a palette replaces its `accent`, `accent_fg`, `selection_bg`
//! and `selection_fg`, and its `link`, `info` and `caret` stand.
//!
//! Defined by the presets (spec §1, "Axis values without data"): the
//! variants `ButtonVariant::Primary` (0.7.2's `primary_*` fields),
//! `ButtonVariant::Destructive` (`hasDestructiveAction`) and
//! `ButtonVariant::Flat` (AppKit's borderless button, `bordered` NO),
//! `InputVariant::Search`, the title bar's buttons
//! ([`CaptionButtonKind`]), a list's
//! alternate rows (`ListKind::alternate`) and a table's room above its
//! header (`ListVariant::Table`), the two orientations of the
//! scroll bar and of the slider's groove and ticks, the control sizes of the
//! push button and the text field, and the contrast
//! levels `Normal` and `Increased`; a query for anything else returns the part's base
//! style. A maximized or full-screen window has no data of its own: its
//! frame and title bar are the normal window's.
//!
//! No part has an exclusive state group: where two rules can both match,
//! the later one wins (spec §3, "State combinations a source does not
//! state"), and a state without data of its own returns what the query
//! returns without that state. The precedences, each with its source:
//! - the button's body: the pressed fill over the hovered one and the
//!   disabled fill over both, as egui, which 0.7.2's egui connector letters
//!   from these fields, takes a pressed widget's look before a hovered one's
//!   and a widget that takes no input's before both (egui 0.37.0
//!   `src/style.rs`, `Widgets::style`); the primary fills, at rest and
//!   pressed, over the plain button's, and the disabled fill over
//!   them; the label's disabled colour over the primary text;
//!   the checked fill and label over the hovered look, as
//!   hover draws nothing on a push button (`platform-facts.md`
//!   §2.3, `hover_border_color`), and the checked and pressed fill over the
//!   checked one, as AppKit draws a pressed checked toggle in a fill of its
//!   own (`docs/facts/macos/button.toml` on `v0.8.0-rc1` at `78ee0efd`); the
//!   primary look over both, as over the hovered and the pressed ones, and
//!   the disabled look over it by egui's order; the checked and disabled
//!   fill and label over the disabled look, the primary one included, as
//!   AppKit draws a disabled checked toggle in a look of its own (the same
//!   facts), pressed or not, as a disabled and pressed button draws as a
//!   disabled one (the same facts: run 42272240639's disabled-and-pressed
//!   and disabled layers of 402 buttons are the same pixels); the borderless
//!   button's absent fill and outline over the push button's at rest,
//!   hovered, pressed and disabled, as measured (os-probe runs 41006842699
//!   and 42272240639, `layers-key-styles_b.toml` and
//!   `layers-key-image_b.toml` `*-flat.fill`, `*-flat.stroke` absent), and
//!   the checked fills over its absent fill, as no checked
//!   borderless button was measured; the borderless button's measured
//!   labels over the push button's, at rest, hovered and pressed, and on
//!   `macos-tahoe` disabled (`layers-key-styles_b.toml` `*-flat.label`; on
//!   `macos-monterey` the facts state no disabled label of its own, so the
//!   push button's holds), the checked labels over them as over its fill;
//! - the check box's and the radio button's indicator: the checked fill and
//!   outline over the hovered fill, as 0.7.2's egui widgets draw a checked
//!   box or circle in its checked look whatever the pointer does (the
//!   `Selected` variant "while it is checked":
//!   `connectors/native-theme-egui-widgets/src/radio_button.rs`); the
//!   disabled fill over the hovered and the pressed ones and the disabled
//!   edge over every other, by egui's order above; the checked and disabled
//!   fill over the checked one, as AppKit draws a disabled checked box and
//!   circle in a fill of its own (os-probe run 45345116763,
//!   `*.normal.{checkbox,radio}_disabled_on` `fill`);
//! - the list's and the sidebar's item, its label and its icon: the unfocused
//!   selection's look (`SELECTED | UNFOCUSED_VIEW`) over the selection's, as
//!   AppKit draws the selected row of a view that is not the first responder
//!   unemphasized (platform-facts.md §2.1.3,
//!   `selection_inactive_background`; MAC-61.8); the list's label's disabled
//!   colour over both, by egui's order above;
//! - the scroll bar's handle and the toolbar's button and its label: the
//!   pressed fill (and label) over the hovered one, by egui's order above;
//!   the toolbar's checked fill and label over both, as AppKit draws an on
//!   toggle hovered and pressed in fills and labels of its own (os-probe run
//!   45634379188, `*.toolbar_toggle_on`), and the checked and pressed over
//!   the checked and hovered, by egui's order; the disabled fill and label
//!   over every other, by egui's order, as no disabled checked toolbar
//!   button was measured;
//! - the slider's knob (`macos-monterey`), the menu's item label and the
//!   pop-up button's field and label: the disabled look over the hovered
//!   one, by egui's order above;
//! - the tab, the sidebar's item and the segmented control's segment: the
//!   selected fill over the hovered fill, as 0.7.2's egui connector puts the
//!   selection's colour in the selection's fill and the hover colour in the
//!   hovered widgets' fill (`connectors/native-theme-egui/src/mapping.md`)
//!   and egui fills a selected item with the selection's fill over its
//!   hovered look (egui 0.37.0 `src/style.rs`, `Style::interact_selectable`);
//!   the tab's selected fill and label over the pressed ones too (its
//!   pressed fill is an unselected tab's alone), by the same;
//! - the switch's track: the on track over the hovered off track, the
//!   hovered on track being the on track (0.7.2's
//!   `switch.hover_checked_background` unset, which the table of homes,
//!   `tests/next_homes.toml` until the 0.8.0 cut, compared with the on track); the disabled off
//!   track over both and the disabled on track (`DISABLED | CHECKED`) over
//!   every other, as 0.7.2 states each disabled track apart
//!   (`switch.disabled_unchecked_background`, `disabled_checked_background`).
//!   The knob: the disabled colour over the rest, on or off
//!   (`switch.disabled_thumb_color`, which the table compares in both
//!   states).
//!
//! An inactive window (`ThemeContext::window_active` false) has the inactive
//! title bar: `macos-monterey`'s own, `macos-tahoe`'s the active one (0.7.2:
//! `window.inactive_title_bar_background` is `window.title_bar_background`
//! where unstated, `resolve_widget_to_widget`), the title in its own colour
//! and the title bar's buttons in one colour.
//!
//! Of the context it acts on the scheme and on the text scale: every font
//! size, converted at the font DPI (the system's, else [`FONT_DPI`]), times the text scale, not
//! rounded, as macOS draws fonts at fractional sizes (0.7.2 states no
//! whole-pixel rounding for it), and every line height times it too; each
//! `defined_size` stays the unscaled size (spec §6, resolution step 2). The
//! motion preference collapses or scales the motion tokens, of which the
//! presets state none, and the transitions they state; under no motion, and
//! under Reduce Motion, the dialog's entrance is `DialogEntranceStyle::None`,
//! and under Reduce Motion the popover comes and goes at its full size. The
//! direction mirrors the per-side values that differ between the two sides:
//! the room at a toolbar's two ends, a column header's padding, the pop-up
//! button's (the
//! left from left to right, the right from right to left), the margins of
//! its accent square and of an editable one's arrow's button
//! ([`arrow_button`], [`edit_arrow_button`]), the margin of
//! the title bar's buttons towards the end that holds them, the scroll
//! handle's distance from its view's edge and the lines at the sides of its
//! groove ([`scrollbar`]); every other
//! per-side value is the same on the left and on the right. Where the
//! application blurs what lies behind them (`ThemeContext::backdrop_blur`)
//! and Reduce Transparency (`ThemeContext::reduced_transparency`) is off, the
//! menu, the popover, the dialog and the title bar have their translucent
//! look ([`translucent`]), otherwise the constants', the opaque one. Under
//! `Contrast::Increased` (Increase Contrast) the scheme's colours are
//! [`contrast`]'s, with lines of its own round the controls
//! ([`ContrastEdges`]), and the accent's paints are mixed by that level's
//! weights ([`accents`]); an accent of the application's is used as given at
//! both levels. With
//! `ThemeContext::button_shapes` a toolbar button of `macos-monterey` has its
//! outline ([`SchemeColors::toolbar_button_shape`]) and every control of
//! `macos-golden-gate` a line ([`borders`]); with
//! `ThemeContext::differentiate_without_color` the switch shows its marks.
//! Bold text changes nothing: macOS has no such setting. Of the system's
//! settings with no colour, full keyboard access makes the toolbar's buttons
//! Tab stops and font smoothing states `typography.rendering.smoothing`.
//!
//! Short source names in the citations, from the TOMLs' headers: "probe" in
//! a `macos-monterey` constant's citation is the OS probe's report on macOS
//! 14.8.9 and 15.7.9, `docs/evidence/os-probe/2026-10-11-run-38129819806/`
//! `os-probe-macos-14/probe.toml` and `os-probe-macos-15/probe.toml`, which
//! report the same value on every line cited; "probe" in a `macos-tahoe`
//! constant's citation, and "probe 26" in either, is its report on macOS
//! 26.6.2, `os-probe-macos-26/probe.toml` of the same run (os-probe-xcode-27,
//! macOS 27.0.1, reports the same colour or size on every line cited). The
//! probe resolves each NSColor per appearance with Reduce Transparency on;
//! a colour with alpha is stated as the API gives it, and its citation gives
//! the composite over the colour it sits on. A `macos-tahoe` value whose
//! citation says "no macOS 26 source" is one no source gives for macOS 26:
//! it carries `macos-monterey`'s value.
//!
//! Sources: `macos-monterey.toml` and `macos-tahoe.toml` of 0.7.2
//! (`src/presets/`), each constant with its citation: `docs/platform-facts.md`
//! by section, a row of the fact files (`macos.md`, `macos-rows.md`,
//! `fits.md`), the upstream source or the probe; 0.7.2's inheritance rules
//! (`src/resolve/inheritance.rs`, `src/resolve/validate.rs`,
//! `src/resolve/validate_helpers.rs`) where 0.7.2 fills a value the TOML does
//! not state.

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::IconSet;
use crate::color::Color;
use crate::fonts::{is_macos_system_mono_family, is_macos_system_ui_family};
use crate::geometry::{
    CornerCurve, CornerRadius, Corners, Edges, ShadowLayer, Stroke, StrokeAlign, StrokeSide,
};
use crate::icons::{IconSizes, IconThemeSpec};
use crate::layout::{
    ArrowSide, ContextMenuDismissal, DialogButtonOrder, DialogButtonShares, DialogPlacement,
    DialogTextAlign, LabelSide, LayoutMetrics, MenuCheckStyle, TitleAlign, TitlePlacement,
};
use crate::marks::{MarkShape, Marks};
use crate::motion::{
    CaretShape, CaretSpec, DialogEntranceStyle, DragRule, MotionTokens, Timing, Transition,
    UiTimings,
};
use crate::paint::Paint;
use crate::palette::Palette;
use crate::preset::{Preset, ResolveInputs};
use crate::presets::helpers::{
    Motion, bottom_line, dialog_entrance, from_the_edge, from_the_ends, linear_font_px, motion,
    motion_tokens, physical_edges, rest_color_rules, transition,
};
use crate::query::{
    ButtonVariant, CalendarDay, Contrast, ControlSize, Direction, InputVariant, ListVariant,
    MotionPreference, Orientation, Scheme, ThemeContext, WidgetState,
};
use crate::reader::{OsColors, OsFont, SystemOverrides};
use crate::required::{RequiredValue, Unstated};
use crate::roles::{
    AccentColors, ColorRoles, RoleOrigin, SelectionColors, StatusColors, StatusKind, SurfaceColors,
};
use crate::rules::{
    ButtonMatcher, IconProp, ListMatcher, PartProp, Patched, RuleBuilder, RuleSelector, RuleSet,
    TextProp,
};
use crate::style::{
    DecorationKind, FocusIndicator, FocusKind, FocusTravel, FocusTrigger, FontSize, FontStyle,
    IconRenderingMode, IconStated, IconStyle, PartStyle, TextDecoration, TextStated, TextStyle,
};
use crate::typography::{Antialiasing, FontHinting, MnemonicUnderline, TextRendering, Typography};
use crate::widgets::{
    BadgeWidget, BreadcrumbWidget, CalendarWidget, ComboBoxInteraction, GroupBoxWidget,
    IndeterminateMotion, InputInteraction, ListInteraction, MenuInteraction, MessageWidget,
    RichTextWidget, SidebarInteraction, SidebarWidth, SpinnerKind, SpinnerSpokes, TagWidget,
    ToolbarButtonFocus,
};
use crate::widgets::{ButtonInteraction, SliderInteraction};
use crate::widgets::{
    ButtonWidget, CardWidget, CheckboxWidget, ComboBoxWidget, DialogWidget, ExpanderWidget,
    InputWidget, LinkWidget, ListWidget, MenuBarWidget, MenuWidget, PopoverWidget,
    ProgressBarWidget, RadioWidget, ResolvedTheme, RowCheckPlacement, ScrollbarReveal,
    ScrollbarWidget, SegmentedControlWidget, SeparatorWidget, SidebarWidget, SliderWidget,
    SpinnerWidget, SplitterWidget, StatusBarWidget, SwitchWidget, TabWidget, ToolbarWidget,
    TooltipWidget, TreeWidget, WidgetOrigin,
};
use crate::window::{CaptionButtonKind, CaptionLayout, EdgeFlags, WindowChrome};

mod accents;
mod borders;
mod contrast;
mod translucent;

use accents::AccentPaints;
use translucent::{TranslucentLook, lay_translucent_over};

// ---------------------------------------------------------------------------
// The constants
// ---------------------------------------------------------------------------

/// The colours of one preset's scheme, each from its 8-bit sRGB channels
/// ([`srgb8`]) as the preset's TOML states it; `None` where that preset's
/// TOML does not state it.
#[derive(Clone, Copy)]
struct SchemeColors {
    background: Color,
    foreground: Color,
    muted: Color,
    border: Color,
    surface: Color,
    accent: Color,
    accent_foreground: Color,
    shadow: Color,
    link: Color,
    selection_background: Color,
    selection_foreground: Color,
    selection_inactive_background: Color,
    selection_inactive_foreground: Color,
    text_selection_background: Color,
    text_selection_foreground: Color,
    /// `unemphasizedSelectedTextBackgroundColor`: the text selection where
    /// the view lacks the focus.
    text_selection_inactive_background: Color,
    /// `unemphasizedSelectedTextColor`: the selected text where the view
    /// lacks the focus.
    text_selection_inactive_foreground: Color,
    disabled_text: Color,
    /// The text of a disabled button, field, segment and menu item, and of a
    /// menu's shortcuts and headings; `None` where it is the disabled text.
    control_disabled_text: Option<Color>,
    /// A disabled field's placeholder; `None` where it is the one at rest.
    placeholder_disabled: Option<Color>,
    focus_ring: Color,
    error: Color,
    warning: Color,
    success: Color,
    info: Color,
    button_background: Color,
    button_pressed: Option<Color>,
    button_disabled: Color,
    button_foreground: Color,
    /// The pressed push button's label colour, `None` where it keeps
    /// [`SchemeColors::button_foreground`].
    button_pressed_foreground: Option<Color>,
    /// A disabled checked toggle's label; `None` where it is the disabled
    /// button's.
    button_checked_disabled_foreground: Option<Color>,
    /// The borderless button's labels at rest (and hovered), pressed and
    /// disabled; `None` where it takes the push button's, the disabled one
    /// `None` where only that is the push button's.
    button_flat_foreground: Option<(Color, Color, Option<Color>)>,
    /// The destructive button's label.
    button_destructive_foreground: Color,
    /// The destructive button's fill; `None` where it is the push button's.
    button_destructive: Option<Color>,
    /// The unchecked box's or circle's fill, from its top to its bottom.
    checkbox_unchecked: [Color; 2],
    /// The unchecked box's edge; the circle's is its sides'.
    checkbox_unchecked_border: FieldEdge,
    /// The unchecked box's edge pressed; `None` where it is the rest one.
    checkbox_pressed_border: Option<FieldEdge>,
    /// The unchecked radio button's edge pressed; `None` where it is the
    /// rest one.
    radio_pressed_border: Option<Color>,
    /// The unchecked check box's fill pressed.
    checkbox_pressed: Color,
    /// The unchecked box's or circle's fill disabled.
    checkbox_disabled: Color,
    /// The disabled box's edge, checked or not, the circle's its sides';
    /// `#00000000` where no edge shows.
    checkbox_disabled_border: FieldEdge,
    /// The checked box's or circle's fill disabled, measured, where the
    /// generation does not draw it on the accent; `None` where it does
    /// ([`AccentPaints::check_disabled`]).
    checkbox_checked_disabled: Option<Color>,
    /// The disabled check mark's and dot's colour; `None` where it was not
    /// read.
    checkbox_disabled_mark: Option<Color>,
    /// The mark in a checked box, circle and pop-up arrow square and the
    /// label of a default button or a checked toggle ([`on_accent`]); `None`
    /// where it is the accent's text.
    on_accent: Option<Color>,
    /// The same label while the button is pressed; `None` where it is the
    /// rest one.
    on_accent_pressed: Option<Color>,
    input_background: Color,
    /// The text field's edge: up to macOS 15 its frame's outermost pixel, from
    /// macOS 26 one pixel outside its frame (macos.md 103, 105).
    input_edge: FieldEdge,
    /// The disabled text field's edge; `None` where it is the enabled one.
    input_disabled_edge: Option<FieldEdge>,
    /// The text area's fill, `textBackgroundColor`.
    text_area_background: Color,
    caret: Color,
    /// The disabled text field's fill; `None` where it is the enabled one.
    input_disabled: Option<Color>,
    input_foreground: Color,
    placeholder: Color,
    /// The background of a match in a text search.
    find_highlight: Color,
    /// The dots under a misspelt word.
    spelling_error: Color,
    /// Whether the line between two rows where a drag would drop was read: it
    /// is in the chosen row's colour ([`list`]).
    list_drop_line: bool,
    list_alternate: Color,
    list_background: Color,
    list_grid: Color,
    list_header_background: Color,
    list_header_foreground: Color,
    /// The line under the table's header.
    list_header_line: Color,
    /// The header's row above that line, where the line has two rows of two
    /// colours; the line is then the lower one alone.
    list_header_line_above: Option<Color>,
    /// The line between two of the header's sections.
    list_header_separator: Color,
    /// The legacy-style scroller's knob at rest.
    scrollbar_thumb_legacy: Color,
    /// The legacy-style scroller's knob hovered and held, which AppKit draws
    /// alike.
    scrollbar_thumb_legacy_active: Color,
    /// The overlay-style scroller's knob.
    scrollbar_thumb_overlay: Color,
    /// That knob hovered and held, and the line round it; `None` where both
    /// are as at rest.
    scrollbar_thumb_overlay_active: Option<(Color, Color)>,
    /// The line of one pixel round the legacy-style and the overlay-style
    /// scroller's knob; `None` where none shows.
    scrollbar_thumb_lines: [Option<Color>; 2],
    /// The overlay-style scroller's track at rest.
    scrollbar_track: Color,
    /// The overlay-style scroller's track with the pointer on its knob.
    scrollbar_track_overlay_active: Color,
    /// The legacy-style scroller's track.
    scrollbar_track_legacy: Color,
    /// The outermost columns of one pixel of an upright legacy-style track,
    /// the one towards the content and the one at the view's edge, the
    /// track's fill in them included; `None` where they are the track's fill.
    scrollbar_track_legacy_lines: Option<[Color; 2]>,
    /// The same of an overlay-style track with the pointer on its knob.
    scrollbar_track_overlay_lines: Option<[Color; 2]>,
    tooltip_background: Color,
    /// The tooltip's text; `None` where its ink alone was read.
    tooltip_foreground: Option<Color>,
    title_bar_background: Color,
    title_bar_inactive_background: Option<Color>,
    /// The line between the title bar and the content, key or not.
    title_bar_line: Color,
    /// The title in a window that is not key; `None` where a palette states
    /// the window's text, which it then keeps.
    title_inactive: Option<Color>,
    /// The close, the minimize and the zoom button's fill and edge; the edge
    /// `None` where it was not read.
    caption_buttons: [(Color, Option<Color>); 3],
    /// The three buttons' one fill and edge in a window that is not key.
    caption_buttons_inactive: (Color, Option<Color>),
    /// The close and the minimize button's fill while held, where it is no
    /// shade of the one at rest that both schemes share ([`window`]).
    caption_held: Option<[Color; 2]>,
    /// The close, the minimize and the zoom button's mark.
    caption_marks: [Color; 3],
    slider_track: Color,
    slider_tick: Color,
    slider_thumb: Option<Color>,
    slider_disabled_fill: Color,
    slider_disabled_track: Option<Color>,
    slider_disabled_thumb: Option<Color>,
    /// The knob pressed; `None` where it is the rest one.
    slider_thumb_pressed: Option<Color>,
    /// The progress bar's groove.
    progress_bar_track: Color,
    spinner: Color,
    /// The menu's panel.
    menu_background: Color,
    menu_hover_foreground: Color,
    /// The highlighted item's fill where a palette states it; `None` where
    /// it is the accent's ([`AccentPaints::menu_row`]).
    menu_hover: Option<Color>,
    /// The shortcuts' and the sections' headings' text where a palette states
    /// it; `None` where it is a disabled item's.
    menu_quiet_foreground: Option<Color>,
    /// The highlighted item's fill, measured on the default accent, where it
    /// is another than the accent's; `None` where it is not or another accent
    /// is laid over ([`drop_accent_measurements`]).
    menu_row: Option<Color>,
    /// An unselected tab at rest.
    tab_fill: Color,
    /// Its line; `None` where it has none.
    tab_edge: Option<FieldEdge>,
    /// An unselected tab pressed.
    tab_pressed: Color,
    /// A selected tab's fill, measured on the default accent; `None` where
    /// the generation does not draw it on the accent or another accent is
    /// laid over ([`drop_accent_measurements`]).
    tab_selected: Option<Color>,
    /// A selected tab's fill and label, measured, where the generation does
    /// not draw it on the accent; `None` where it does.
    tab_selected_off_accent: Option<(Color, Color)>,
    /// The line outside a selected tab; `None` where it was not read.
    tab_selected_edge: Option<FieldEdge>,
    /// A selected tab's shadow where it has one of its own; `None` where it
    /// casts the selected segment's ([`segment_shadow`](Self::segment_shadow)).
    tab_selected_shadow: Option<ShadowLayer>,
    sidebar_background: Color,
    /// The line inside the source list's own edge, 1 wide, on the sides
    /// [`Generation::sidebar_line_all_round`] says; `None` where it has none.
    sidebar_line: Option<Color>,
    sidebar_foreground: Color,
    /// A chosen source-list row's fill in a focused list, a pressed one's too
    /// where the press chooses it, measured on the default accent; `None`
    /// where another accent is laid over ([`drop_accent_measurements`]): the
    /// selection's.
    sidebar_selected: Option<Color>,
    /// A pressed row's fill where the press chooses it and it is another than
    /// the chosen one's, measured on the default accent; `None` where it is
    /// the same or another accent is laid over ([`drop_accent_measurements`]).
    sidebar_pressed: Option<Color>,
    /// What else a source list draws in colours of its own.
    source_list: SourceList,
    switch_unchecked: Color,
    /// The knob. macOS 15 draws no track under it: where the window shows
    /// through the knob, its colours here are opaque, those it has over the
    /// window's [`background`](Self::background), and exact there alone.
    switch_thumb: Color,
    /// The knob pressed, off and on; `None` where it stays as at rest.
    switch_pressed_thumb: Option<Color>,
    /// The off track pressed.
    switch_pressed_unchecked: Color,
    switch_disabled_unchecked: Color,
    switch_disabled_thumb: Option<Color>,
    /// The bar that tells an on switch without colour
    /// ([`Generation::switch_on_mark`]).
    switch_on_mark: Color,
    /// The ring that tells an off one ([`Generation::switch_off_mark`]).
    switch_off_mark: Color,
    combo_background: Color,
    combo_foreground: Color,
    /// The pop-up button's bezel pressed.
    combo_pressed: Color,
    combo_disabled: Color,
    /// An editable combo box's accent square and arrow while it is held,
    /// measured on the default accent; `None` where they stay as at rest or
    /// another accent is laid over ([`drop_accent_measurements`]).
    combo_edit_held: Option<HeldSquare>,
    /// The graphical date picker.
    calendar: CalendarColors,
    /// The segmented control's track, under its unselected segments.
    segmented_track: Color,
    /// The track's line; `None` where none is drawn.
    segmented_rim: Option<FieldEdge>,
    /// The line between two unselected segments.
    segment_separator: Color,
    /// The selected segment's fill at rest and pressed, where the generation
    /// does not draw it on the accent; `None` where it does
    /// ([`AccentPaints::segment`]).
    segmented_active: Option<(Color, Color)>,
    segmented_active_foreground: Option<Color>,
    /// An unselected segment pressed.
    segment_pressed: Color,
    /// A disabled segment's label, the selected one's too where its fill is
    /// not the accent's; on the accent it keeps
    /// [`SEGMENT_DISABLED_LABEL_ALPHA`] of its own.
    segment_disabled_label: Color,
    expander_arrow: Color,
    /// The chevron pressed; `None` where it is the rest one.
    expander_arrow_pressed: Option<Color>,
    /// The dot in the middle of a split view's divider.
    splitter_grip: Color,
    /// A toolbar button's label at rest.
    toolbar_label: Color,
    /// A toolbar button's label hovered; `None` where it is the rest one.
    toolbar_label_hover: Option<Color>,
    /// A toolbar button's label pressed.
    toolbar_label_pressed: Color,
    /// A toolbar button's fill hovered, opaque over the opaque title bar.
    toolbar_button_hover: Color,
    /// A toolbar button's fill pressed, opaque over the opaque title bar.
    toolbar_button_pressed: Color,
    /// The same under Reduce Motion, where it was read to be another.
    toolbar_button_pressed_still: Option<Color>,
    /// A toolbar button as it is pressed, where that is not at once.
    toolbar_button_held: Option<Transition>,
    /// A toolbar button's fill at rest and disabled, opaque over the opaque
    /// title bar; `None` where it draws none at rest and disabled, which the
    /// preset states as no fill.
    toolbar_button_rest: Option<Color>,
    /// The line of a toolbar button that is not checked; `None` where it is
    /// not stated.
    toolbar_button_edge: Option<FieldEdge>,
    /// The same hovered and pressed; `None` where it is the one at rest.
    toolbar_button_active_edges: Option<[Color; 2]>,
    /// The line of a checked toolbar button; `None` where it has none.
    toolbar_checked_edge: Option<Color>,
    /// The line of a toolbar button that is not checked where the user has
    /// the shapes of toolbar buttons shown, and of one with a title without
    /// the setting too; `None` where the setting changes nothing.
    toolbar_button_shape: Option<Color>,
    /// A toolbar button's label disabled.
    toolbar_label_disabled: Color,
    /// A checked toolbar button's fill at rest, hovered and pressed,
    /// measured, where the generation does not draw it on the accent; `None`
    /// where it does.
    toolbar_checked_off_accent: Option<(Color, Color, Color)>,
    /// A checked toolbar button's fill hovered where the generation draws it
    /// on the accent, measured on the default accent; `None` where it does
    /// not or another accent is laid over ([`drop_accent_measurements`]).
    toolbar_checked_hover: Option<Color>,
    /// A checked toolbar button's label at rest, hovered and pressed; on the
    /// accent, the accent's text ([`lay_accent_text`]).
    toolbar_checked_label: (Color, Color, Color),
    /// A toolbar button's icon at rest and hovered.
    toolbar_icon: (Color, Color),
    /// An unchecked toolbar button's icon pressed; `None` where it was not
    /// read.
    toolbar_icon_pressed: Option<Color>,
    /// A checked toolbar button's icon at rest, hovered and pressed, as its
    /// label.
    toolbar_checked_icon: (Color, Color, Color),
    /// A toolbar button's icon disabled.
    toolbar_icon_disabled: Color,
    /// The box's fill.
    card_fill: Color,
    /// The box's outline; `None` where it draws none.
    card_border: Option<Color>,
    /// The alert's panel.
    dialog_background: Color,
    /// The popover's panel.
    popover_background: Color,
    /// The same at its lower edge, where the fill runs from the other at its
    /// upper one to this.
    popover_background_end: Option<Color>,
    /// What dims a window under its sheet.
    scrim: Color,
    /// A token's fill, measured on the default accent; `None` where another
    /// accent is laid over ([`drop_accent_measurements`]).
    tag_fill: Option<Color>,
    /// The shadow of the active window and of the alert.
    window_shadow: Shadow,
    /// The shadow of a window that is not active.
    window_inactive_shadow: Shadow,
    /// The line just inside the edge of the window, active and not, and of the
    /// other panels.
    window_rim: PanelRim,
    window_inactive_rim: PanelRim,
    tooltip_rim: PanelRim,
    menu_rim: PanelRim,
    popover_rim: PanelRim,
    /// The alert's.
    dialog_rim: PanelRim,
    menu_shadow: Shadow,
    popover_shadow: Shadow,
    tooltip_shadow: Shadow,
    /// The push button's and the pop-up button's shadow; `None` where they
    /// cast none.
    button_shadow: Option<Shadow>,
    /// The unchecked box's and circle's shadow; `None` where they cast none.
    checkbox_shadow: Option<Shadow>,
    /// The selected segment's shadow; `None` where it casts none, or where
    /// it was not fitted.
    segment_shadow: Option<Shadow>,
    /// Whether the selected segment casts one that was not fitted.
    segment_shadow_unread: bool,
    /// The slider's knob's shadow.
    slider_thumb_shadow: Shadow,
    /// The switch's knob's shadow; `None` where no fit settled it.
    switch_thumb_shadow: Option<&'static [ShadowLayer]>,
    /// The alert's shadow where it is not the active window's.
    dialog_shadow: Option<Shadow>,
    /// The black of the line outside the menu, the popover and the alert
    /// under Increase Contrast, laid over their shadows
    /// ([`lay_outer_lines_over`]).
    contrast_outer_lines: Option<[f32; 3]>,
    /// The same of the line outside the tooltip.
    contrast_tooltip_line: Option<f32>,
    /// The line between two groups of a menu; `None` where it is the border.
    menu_separator: Option<Color>,
    /// The arrow of an outline view under Increase Contrast; `None` where it
    /// is the muted text.
    tree_arrow: Option<Color>,
    contrast_edges: ContrastEdges,
    /// The panels and the title bar over a blur of what lies behind them,
    /// with Reduce Transparency off; the fields above hold their opaque look.
    translucent: TranslucentLook,
}

/// A source list's colour of its own.
#[derive(Clone, Copy)]
enum SourceInk {
    /// It is the same under every accent.
    Own(Color),
    /// It was measured on the default accent and follows it: dropped where
    /// another is laid over ([`drop_accent_measurements`]).
    OfAccent(Color),
}

impl SourceInk {
    /// The colour.
    const fn color(self) -> Color {
        match self {
            Self::Own(color) | Self::OfAccent(color) => color,
        }
    }

    /// It where it does not follow the accent.
    fn without_accent(self) -> Option<Self> {
        match self {
            Self::Own(_) => Some(self),
            Self::OfAccent(_) => None,
        }
    }
}

/// What a source list draws in colours of its own, beside a chosen row's fill
/// in a focused one; each `None` where it has none and the list's or the
/// sidebar's stands.
#[derive(Clone, Copy)]
struct SourceList {
    /// A chosen row's fill in a list without the focus.
    unfocused: Option<Color>,
    /// Such a row's text.
    unfocused_label: Option<SourceInk>,
    /// A row's icon.
    icon: Option<SourceInk>,
    /// Such a row's icon.
    unfocused_icon: Option<SourceInk>,
    /// The heading over a group of rows.
    heading: Option<Color>,
}

impl SourceList {
    /// There is none.
    const NONE: Self = Self {
        unfocused: None,
        unfocused_label: None,
        icon: None,
        unfocused_icon: None,
        heading: None,
    };
}

/// The accent square of an editable combo box held down.
#[derive(Clone, Copy)]
struct HeldSquare {
    /// Its fill at the top and at the bottom.
    fill: [Color; 2],
    /// The arrow's colour on it; `None` where it stays as at rest.
    arrow: Option<Color>,
}

/// The graphical date picker's colours, beside the text's and the
/// selection's.
#[derive(Clone, Copy)]
struct CalendarColors {
    /// Its ground; `None` where it was not read, as for the other two.
    ground: Option<Color>,
    /// The number of a day of another month.
    other_month: Option<Color>,
    /// Today's number, measured on the default accent; `None` where another
    /// is laid over ([`drop_accent_measurements`]).
    today: Option<Color>,
    /// The panel a date field opens it in, in the popover's line and shadow.
    panel: Option<Color>,
}

// `calendar.container.fill`, `calendar.day_label`, the same on all three (measured,
// measured/macos-rows.md MAC-61.15); `calendar.popup.fill`, read in light alone (measured,
// measured/macos-rows.md MAC-63.2, MAC-65.43)
const LIGHT_CALENDAR: CalendarColors = CalendarColors {
    ground: Some(srgb8(0xffff_ffff)),
    other_month: Some(srgb8(0x0000_0042)),
    today: Some(srgb8(0x0060_e5ff)),
    panel: Some(srgb8(0xffff_ffff)),
};
const DARK_CALENDAR: CalendarColors = CalendarColors {
    ground: Some(srgb8(0xffff_ff0d)),
    other_month: Some(srgb8(0xffff_ff3f)),
    today: Some(srgb8(0x26a0_ffff)),
    panel: None,
};

impl CalendarColors {
    /// None of them: a look the calendar was not read in.
    const NONE: Self = Self {
        ground: None,
        other_month: None,
        today: None,
        panel: None,
    };
}

/// A shadow in the two layers it was fitted in.
type Shadow = [ShadowLayer; 2];

/// A layer in black at `alpha`, moved `down`.
const fn shadow_layer(alpha: f32, blur: f32, spread: f32, down: f32) -> ShadowLayer {
    ShadowLayer {
        offset_x: 0.0,
        offset_y: down,
        blur,
        spread,
        color: Color::new(0.0, 0.0, 0.0, alpha),
        inset: false,
    }
}

/// A panel's shadow: the line of one pixel round its edge, black at `line`,
/// and the shadow itself.
const fn panel_shadow(line: f32, alpha: f32, blur: f32, down: f32) -> Shadow {
    [
        shadow_layer(line, 0.0, 1.0, 0.0),
        shadow_layer(alpha, blur, 0.0, down),
    ]
}

/// The shadows of the slider's and the switch's knob, from the fits to the
/// screen (MAC-60.42; macOS 15's switch MAC-60.44).
const MONTEREY_DARK_SWITCH_KNOB_SHADOW: [ShadowLayer; 1] = [shadow_layer(0.523, 1.27, 0.0, 0.2)];
const TAHOE_LIGHT_KNOB_SHADOW: Shadow = [
    shadow_layer(0.1, 4.0, 0.0, 1.0),
    shadow_layer(0.1, 24.0, 0.0, 3.0),
];
const TAHOE_DARK_KNOB_SHADOW: Shadow = [
    shadow_layer(0.1, 4.0, 0.0, 1.0),
    shadow_layer(0.08, 20.0, 0.0, 3.0),
];
const GOLDEN_GATE_DARK_KNOB_SHADOW: Shadow = [
    shadow_layer(0.1, 4.0, 0.0, 1.0),
    shadow_layer(0.12, 24.0, 0.0, 3.0),
];

/// The colours of a control's or a panel's line, side by side: each is the
/// pixel read at the edge, the fill that AppKit draws there included.
#[derive(Clone, Copy)]
struct FieldEdge {
    top: Color,
    /// The left and the right side.
    side: Color,
    bottom: Color,
}

impl FieldEdge {
    /// No line that shows.
    // No platform value: a zero, which states no line.
    const NONE: Self = Self::all(srgb8(0x0000_0000));

    /// One colour on all four sides.
    const fn all(color: Color) -> Self {
        Self {
            top: color,
            side: color,
            bottom: color,
        }
    }

    /// The same line in `color`, on the sides where one shows.
    fn recoloured(self, color: Color) -> Self {
        let side = |drawn: Color| if drawn.a > 0.0 { color } else { drawn };
        Self {
            top: side(self.top),
            side: side(self.side),
            bottom: side(self.bottom),
        }
    }

    /// The line `width` wide in these colours. The part's fill ends at its
    /// inner edge: under it, it would count twice. Where no side shows, the
    /// fill runs to the part's edge.
    fn stroke(self, width: f32) -> PartProp {
        let Self { top, side, bottom } = self;
        if top == side && side == bottom {
            let align = if side.a > 0.0 {
                StrokeAlign::Outside
            } else {
                StrokeAlign::Inside
            };
            return PartProp::Stroke(Stroke::uniform_aligned(width, side, align));
        }
        let line = |color| StrokeSide {
            width,
            paint: Paint::Solid(color),
        };
        PartProp::Stroke(Stroke::sides(
            line(top),
            line(side),
            line(bottom),
            line(side),
            StrokeAlign::Outside,
        ))
    }
}

/// The lines AppKit draws round its controls under Increase Contrast, and on
/// macOS 27 while "Show borders" is on ([`borders`]), 1 wide; of two, the first
/// is the control's at rest, the second the disabled one's.
#[derive(Clone, Copy)]
struct ContrastEdges {
    /// The push button's and the pop-up button's.
    control: Option<[FieldEdge; 2]>,
    /// The disabled segmented control's; `None` where it is the one at rest.
    segmented_disabled: Option<FieldEdge>,
    /// The switch's while it is off.
    switch: Option<[FieldEdge; 2]>,
    /// The switch's while it is on, laid over the accent's fill; `None` where
    /// the accent's own line is drawn ([`AccentPaints::edge`]).
    switch_on: Option<[Color; 2]>,
    /// The switch's knob's.
    switch_thumb: Option<[FieldEdge; 2]>,
    /// The slider's groove's, and its filled part's while it is disabled.
    slider_track: Option<FieldEdge>,
    /// That disabled filled part's; `None` where it is the groove's.
    slider_filled_disabled: Option<FieldEdge>,
    /// The slider's knob's.
    slider_thumb: Option<[FieldEdge; 2]>,
    /// The slider's and the switch's knob's where it lies just outside them,
    /// over what is there.
    thumbs_outside: Option<[Color; 2]>,
    /// The progress bar's groove's.
    progress_bar: Option<FieldEdge>,
    /// Every control's while it is held, of what holds the accent too; `None`
    /// where it is the one at rest.
    held: Option<Color>,
    /// What moves each channel of a held fill that holds the accent, of 0 to
    /// 255, for its line; `None` where it is `held`.
    held_on_accent: Option<f32>,
    /// A held tab's and a held segment's that is not chosen; `None` where it
    /// has none of its own.
    held_in_bars: Option<Color>,
}

impl ContrastEdges {
    /// There is none.
    const NONE: Self = Self {
        control: None,
        segmented_disabled: None,
        switch: None,
        switch_on: None,
        switch_thumb: None,
        slider_track: None,
        slider_filled_disabled: None,
        slider_thumb: None,
        thumbs_outside: None,
        progress_bar: None,
        held: None,
        held_on_accent: None,
        held_in_bars: None,
    };

    /// The line of a held control, where it has one of its own.
    fn held_stroke(&self) -> Option<PartProp> {
        self.held.map(|line| FieldEdge::all(line).stroke(1.0))
    }

    /// The same of a held control that holds the accent, in `fill`.
    fn held_stroke_over(&self, fill: &Paint) -> Option<PartProp> {
        match (self.held_on_accent, fill) {
            (Some(by), Paint::Solid(color)) => {
                Some(accents::edge_stroke(Some(accents::line(*color, 1.0, by))))
            }
            _ => self.held_stroke(),
        }
    }

    /// The same of a tab and of a segment that is not chosen.
    fn held_stroke_in_bars(&self) -> Option<PartProp> {
        self.held_in_bars
            .map(|line| FieldEdge::all(line).stroke(1.0))
    }

    /// The strokes of `edges`, at rest and disabled, or none.
    fn strokes(edges: Option<[FieldEdge; 2]>) -> [PartProp; 2] {
        edges.map_or(
            [
                PartProp::Stroke(Stroke::None),
                PartProp::Stroke(Stroke::None),
            ],
            |edges| edges.map(|edge| edge.stroke(1.0)),
        )
    }
}

/// The line just inside a panel's edge, 1 wide.
#[derive(Clone, Copy)]
enum PanelRim {
    /// There is none.
    Absent,
    /// No row gives it: it is not stated.
    Unread,
    /// The pixels read there.
    Line(FieldEdge),
    /// A palette's border, a line of its own over the panel's fill.
    Palette(Color),
}

impl PanelRim {
    /// The panel's stroke; `None` where it is not stated.
    fn stroke(self) -> Option<PartProp> {
        match self {
            Self::Absent => Some(PartProp::Stroke(Stroke::None)),
            Self::Unread => None,
            Self::Line(edge) => Some(edge.stroke(1.0)),
            Self::Palette(color) => Some(PartProp::Stroke(Stroke::uniform(1.0, color))),
        }
    }
}

/// `macos-monterey`'s light scheme.
const MONTEREY_LIGHT: SchemeColors = SchemeColors {
    // `defaults.background_color`: platform-facts.md: windowBackgroundColor, probe
    background: srgb8(0xecec_ecff),
    // `defaults.text_color`: platform-facts.md: labelColor, probe; over background_color #242424
    foreground: srgb8(0x0000_00d8),
    // `defaults.muted_color`: platform-facts.md: secondaryLabelColor, probe; over background_color
    // #767676
    muted: srgb8(0x0000_007f),
    // `defaults.border.color`: platform-facts.md (§2.1.3): separatorColor, probe; over
    // background_color #d5d5d5
    border: srgb8(0x0000_0019),
    // `defaults.surface_color`: platform-facts.md: controlBackgroundColor, probe
    surface: srgb8(0xffff_ffff),
    // `defaults.accent_color`: platform-facts.md (§2.1.3): controlAccentColor, probe (the same in
    // darkAqua)
    accent: srgb8(0x007a_ffff),
    // `defaults.accent_text_color`: platform-facts.md: alternateSelectedControlTextColor, probe
    accent_foreground: srgb8(0xffff_ffff),
    // `defaults.shadow_color`: platform-facts.md: NSShadow.shadowColor's default, black at 1/3
    // (85/255, the nearest 8-bit alpha)
    shadow: srgb8(0x0000_0055),
    // `defaults.link_color`: platform-facts.md: linkColor, probe
    link: srgb8(0x0068_daff),
    // `defaults.selection_background`: platform-facts.md (§2.1.3): selection_background,
    // selection_text_color, selection_inactive_background, selection_inactive_text_color,
    // text_selection_background and text_selection_color: selectedContentBackgroundColor,
    // alternateSelectedControlTextColor, unemphasizedSelectedContentBackgroundColor and labelColor
    // on it, selectedTextBackgroundColor and selectedTextColor, probe; labelColor's measured on
    // macOS 15 (os-probe run 42215651196)
    selection_background: srgb8(0x0064_e1ff),
    // `defaults.selection_text_color`: alternateSelectedControlTextColor (measured, os-probe run
    // 41006842699, macOS 15.7.9, probe.toml `macos.colors.aqua.alternateSelectedControlTextColor`;
    // `docs/facts/macos/roles.toml` on `v0.8.0-rc1` at `78ee0efd`, `role.selection.foreground`
    // scheme:light)
    selection_foreground: srgb8(0xffff_ffff),
    // `defaults.selection_inactive_background`: platform-facts.md (§2.1.3),
    // unemphasizedSelectedContentBackgroundColor, the drawn row measured on macOS 15 and 26
    selection_inactive_background: srgb8(0xdcdc_dcff),
    // `defaults.selection_inactive_text_color`: platform-facts.md (§2.1.3), labelColor, the
    // unemphasized row's label measured on macOS 15 and 26
    selection_inactive_foreground: srgb8(0x0000_00d8),
    // `defaults.text_selection_background`: selectedTextBackgroundColor, which AppKit's
    // NSColor.h:222 in Xcode 16.4's macOS 15.5 SDK (`xcode@16.4`) declares and
    // `role.global.selection_text_background` takes (measured, os-probe run 41006842699, macOS
    // 15.7.9, probe.toml `macos.colors.aqua.selectedTextBackgroundColor`;
    // `docs/facts/macos/roles.toml` on `v0.8.0-rc1` at `78ee0efd`, `input.highlight` scheme:light)
    text_selection_background: srgb8(0xb3d7_ffff),
    // `defaults.text_selection_color`: selectedTextColor (measured, os-probe run 41006842699, macOS
    // 15.7.9, probe.toml `macos.colors.aqua.selectedTextColor`; `docs/facts/macos/roles.toml` on
    // `v0.8.0-rc1` at `78ee0efd`, `role.global.selection_text_foreground` scheme:light)
    text_selection_foreground: srgb8(0x0000_00ff),
    // `text_selection.unfocused_background` and `unfocused_foreground`: the named system colours
    // unemphasizedSelectedTextBackgroundColor and unemphasizedSelectedTextColor, probe (os-probe
    // run 42215651196, macOS 15, `[macos.colors.aqua]`; 0.7.2 states neither)
    text_selection_inactive_background: srgb8(0xdcdc_dcff),
    text_selection_inactive_foreground: srgb8(0x0000_00ff),
    // `defaults.disabled_text_color`: platform-facts.md: disabledControlTextColor, probe; over
    // background_color #b2b2b2
    disabled_text: srgb8(0x0000_003f),
    // `defaults.focus_ring_color`: platform-facts.md (§2.1.5): keyboardFocusIndicatorColor, probe;
    // over background_color #76aaf0
    focus_ring: srgb8(0x0067_f47f),
    // `defaults.danger_color`: platform-facts.md (§2.1.4): systemRedColor, systemOrangeColor,
    // systemGreenColor and systemBlueColor, probe; the text on the fill is stated by no source
    // (measured/macos.md R3)
    error: srgb8(0xff3b_30ff),
    // `defaults.warning_color`: systemOrangeColor (measured, os-probe run 41006842699, macOS
    // 15.7.9, probe.toml `macos.colors.aqua.systemOrangeColor`; `docs/facts/macos/roles.toml` on
    // `v0.8.0-rc1` at `78ee0efd`, `role.@system_orange` scheme:light)
    warning: srgb8(0xff95_00ff),
    // `defaults.success_color`: systemGreenColor (measured, os-probe run 41006842699, macOS 15.7.9,
    // probe.toml `macos.colors.aqua.systemGreenColor`; `docs/facts/macos/roles.toml` on
    // `v0.8.0-rc1` at `78ee0efd`, `role.@system_green` scheme:light)
    success: srgb8(0x28cd_41ff),
    // `defaults.info_color`: systemBlueColor (measured, os-probe run 41006842699, macOS 15.7.9,
    // probe.toml `macos.colors.aqua.systemBlueColor`; `docs/facts/macos/roles.toml` on `v0.8.0-rc1`
    // at `78ee0efd`, `role.@system_blue` scheme:light)
    info: srgb8(0x007a_ffff),
    // `button.background_color`: platform-facts.md (§2.3): controlColor, probe
    button_background: srgb8(0xffff_ffff),
    // `button.active_background`: platform-facts.md (§2.3); `docs/facts/macos/button.toml` on
    // `v0.8.0-rc1` at `78ee0efd`, `button.body.fill` states [pressed] (measured, os-probe run
    // 41006842699, macOS 15, layers-key-push.toml `key.push.aqua.pressed.*-plain.fill`)
    button_pressed: Some(srgb8(0xf0f0_f0ff)),
    // `button.disabled_background`: platform-facts.md (§2.3): the bezel at half its alpha, white at
    // 128/255 (measured, os-probe run 40348854007,
    // renders/aqua/push_button-regular-disabled@2x.png, not key); over background_color #f6f6f6
    button_disabled: srgb8(0xffff_ff80),
    // `button.font.color`: platform-facts.md (§2.3): controlTextColor, probe; over the button's
    // fill #272727
    button_foreground: srgb8(0x0000_00d8),
    // `button.active_text_color`: platform-facts.md (§2.3)
    // `docs/facts/macos/button.toml` on `v0.8.0-rc1` at `78ee0efd`,
    // `button.label.text.fill` scheme:light states [pressed] (measured, os-probe run 41006842699,
    // macOS 15, layers-key-push.toml `key.push.aqua.pressed.regular-plain.label`), opaque over the
    // pressed fill #f0f0f0
    button_pressed_foreground: Some(srgb8(0x2424_24ff)),
    // a disabled checked toggle's label: the disabled button's (measured, os-probe run
    // 41006842699, macOS 15, the captures MAC-50.9 names)
    button_checked_disabled_foreground: None,
    // `button.label` `variant=Flat`: measured/macos-rows.md MAC-60.1:
    // the borderless button's labels: #00000080 at rest, labelColor pressed, its #000000d8 drawn as
    // #000000d9 (measured, os-probe run 41006842699, `os-probe-macos-15/layers-key-styles_b.toml`,
    // `key.styles_b.aqua.{normal,pressed}.*-flat.label`; `docs/facts/macos/button.toml` on
    // `v0.8.0-rc1` at `78ee0efd`, `button.label.text.fill` preset:macos-monterey variants [flat],
    // row MAC-B01); disabled, the push button's: the facts state no disabled label of its own,
    // the push button's (`states = ["disabled"]`, read on the push bezel) holding for it
    button_flat_foreground: Some((srgb8(0x0000_0080), srgb8(0x0000_00d8), None)),
    // `checkbox.unchecked_background`: platform-facts.md (§2.5): ← background_color, the unchecked
    // box measured white on macOS 14 and 15, in one colour from its top, the stop 0 (os-probe run
    // 40348854007, renders/aqua/checkbox-regular-off@2x.png; the radio's the same)
    checkbox_unchecked: [srgb8(0xffff_ffff); 2],
    // `checkbox.indicator(NONE).stroke`, `(PRESSED)`: the box's outer row #d1d1d1, darker at the
    // top (#bcbcbc); pressed #c7c7c7 (top #b3b3b3), one row in each (measured, os-probe run
    // 45198750893, macOS 15, `*.normal.checkbox_off`, `*.pressed.checkbox_off` `edge_*`;
    // fits-accents.md, L192). At two pixels a point, at rest alone, #d6d6d6 (top #c3c3c3) (os-probe
    // run 40348854007, renders/aqua/checkbox-regular-off@2x.png; the radio's within 4 levels)
    checkbox_unchecked_border: FieldEdge {
        top: srgb8(0xbcbc_bcff),
        side: srgb8(0xd1d1_d1ff),
        bottom: srgb8(0xd1d1_d1ff),
    },
    checkbox_pressed_border: Some(FieldEdge {
        top: srgb8(0xb3b3_b3ff),
        side: srgb8(0xc7c7_c7ff),
        bottom: srgb8(0xc7c7_c7ff),
    }),
    // `radio.indicator` PRESSED stroke: the pressed circle's left edge #c5c5c5f8 (top #b2b2b2f8),
    // at rest #cfcfcff8 (#bbbbbbf8), the side read as the box's is (measured, os-probe run
    // 45345116763, macOS 15, `*.pressed.radio_off` against `*.normal.radio_off` `edge_*`)
    radio_pressed_border: Some(srgb8(0xc5c5_c5f8)),
    // `checkbox.indicator` PRESSED fill: #f2f2f2, at rest #ffffff (measured, os-probe run
    // 45198750893, macOS 15, `*.pressed.checkbox_off` `fill`)
    checkbox_pressed: srgb8(0xf2f2_f2ff),
    // `checkbox.indicator`, `radio.indicator` DISABLED fill: measured/macos-rows.md MAC-CTL-2.1:
    // white at alpha 128/255, the box's and the circle's
    // (measured, os-probe run 45345116763, macOS 15, `*.normal.checkbox_disabled_off`,
    // `*.normal.radio_disabled_off` `fill`)
    checkbox_disabled: srgb8(0xffff_ff80),
    // `checkbox.indicator` DISABLED stroke: #d1d1d180 on the sides and the bottom (top #bbbbbb80),
    // checked or not; the circle's #d0d0d07c (top #bbbbbb7c) (measured, the same run,
    // `*.normal.checkbox_disabled_{off,on}`, `*.normal.radio_disabled_off` `edge_*`)
    checkbox_disabled_border: FieldEdge {
        top: srgb8(0xbbbb_bb80),
        side: srgb8(0xd1d1_d180),
        bottom: srgb8(0xd1d1_d180),
    },
    // `checkbox.indicator(DISABLED|CHECKED).fill`: not the accent: the unchecked one's white at
    // alpha 128/255 (measured, the same run, `*.normal.checkbox_disabled_on`,
    // `*.normal.radio_disabled_on` `fill`; MAC-CTL-2.1, read again in the layer of run 51618929382),
    // the same under every accent (MAC-50.4). The #f2f2f280 and #f3f3f380 of fits-accents.md, 2.3
    // are not taken: they are the colours in the window's image, over its background, beside the
    // layer's alpha
    checkbox_checked_disabled: Some(srgb8(0xffff_ff80)),
    // `checkbox.checkmark`, `radio.dot` DISABLED and CHECKED: measured/macos-rows.md MAC-CTL-2.2:
    // #01010140
    // (measured, the same run, `*.normal.checkbox_disabled_on`, `*.normal.radio_disabled_on`
    // `label`)
    checkbox_disabled_mark: Some(srgb8(0x0101_0140)),
    // `button.label(CHECKED)` and the default button's, pressed: labelColor's white, which a
    // pressed button's letters show where the same letters are all #ffffff at rest (measured,
    // measured/macos-rows.md MAC-50.9; os-probe run 41006842699, `button-pass`, `regular-default`
    // and `regular-toggle_on`: alpha 217, as labelColor reads in the same capture)
    on_accent: None,
    on_accent_pressed: Some(srgb8(0xffff_ffd8)),
    // `input.background_color`: platform-facts.md (§2.4): textBackgroundColor, probe
    input_background: srgb8(0xffff_ffff),
    // `input.caret_color`: platform-facts.md (§2.4): textInsertionPointColor, probe, the same in
    // darkAqua
    caret: srgb8(0x007a_ffff),
    // `input.field(DISABLED).fill`: white at alpha 128/255 (measured, macos.md E5,
    // measured/macos.md R13,
    // measured/macos-rows.md MAC-CTL-4.1)
    input_disabled: Some(srgb8(0xffff_ff80)),
    // `input.font.color`: platform-facts.md (§2.4): textColor, probe
    input_foreground: srgb8(0x0000_00ff),
    // `input.placeholder_color`: platform-facts.md: placeholderTextColor, probe; over the field's
    // background_color #c0c0c0
    placeholder: srgb8(0x0000_003f),
    // `list.alternate_row_background`: platform-facts.md (§2.15):
    // alternatingContentBackgroundColors[1], probe
    list_alternate: srgb8(0xf4f5_f5ff),
    // `list.background_color`: platform-facts.md (§2.15): controlBackgroundColor, probe,
    // alternatingContentBackgroundColors[0]
    list_background: srgb8(0xffff_ffff),
    // `list.grid_color`: #00000019, what a shown grid line draws (gridColor itself is #e6e6e6),
    // on macOS 15 and 26 (measured, macos.md E3, measured/macos-rows.md MAC-CTL-11.2)
    list_grid: srgb8(0x0000_0019),
    // `list.header_background`: platform-facts.md (§2.15): the table's own fill in a key window,
    // measured on macOS 14 and 15, which agree (os-probe run 40320895749,
    // os-probe-macos-14/probe.toml)
    list_header_background: srgb8(0xffff_ffff),
    // `list.header_font.color`: platform-facts.md (§2.15): headerTextColor, probe
    list_header_foreground: srgb8(0x0000_00d8),
    // `scrollbar.thumb` fill, legacy style: measured/macos-rows.md MAC-CTL-10.4:
    // #c2c2c2, opaque over the opaque track #fafafa, so the knob's own alpha is not seen
    // (measured, os-probe run 45252258079, macOS 15, Reduce Transparency off,
    // `*.normal.scroller_knob_legacy` `fill`)
    scrollbar_thumb_legacy: srgb8(0xc2c2_c2ff),
    // `scrollbar.thumb` HOVER and PRESSED fill, legacy style: measured/macos-rows.md MAC-34.4:
    // #7d7d7d, hovered and held
    // alike (measured, the same run, `*.hovered.scroller_knob_legacy`,
    // `*.pressed.scroller_knob_legacy` `fill`)
    scrollbar_thumb_legacy_active: srgb8(0x7d7d_7dff),
    // `scrollbar.thumb.fill`, overlay style: black at 0.50, which over the hovered track gives the
    // #6a6a6adf read, hovered and held alike (measured, measured/macos-rows.md MAC-60.45,
    // MAC-34.5); at rest, over no track, 0.50 too (MAC-CTL-10.1)
    scrollbar_thumb_overlay: srgb8(0x0000_0080),
    scrollbar_thumb_overlay_active: None,
    // `scrollbar.thumb.shadows`: none shows on the legacy style, white at 0.146 on the overlay one
    // (measured, measured/macos-rows.md MAC-60.45, MAC-66.15)
    scrollbar_thumb_lines: [None, Some(srgb8(0xffff_ff25))],
    // `scrollbar.track_color`: platform-facts.md (§2.8): transparent in overlay mode
    scrollbar_track: srgb8(0x0000_0000),
    // `scrollbar.track(HOVER_WITHIN)` fill, and stroke, legacy and overlay style (measured,
    // measured/macos-rows.md MAC-60.47)
    scrollbar_track_overlay_active: srgb8(0xfafa_fabf),
    scrollbar_track_legacy_lines: Some([srgb8(0xe8e8_e8ff), srgb8(0xeded_edff)]),
    scrollbar_track_overlay_lines: Some([srgb8(0xd9d9_d9c7), srgb8(0xf3f3_f3c0)]),
    // `scrollbar.track` fill, legacy style: measured/macos-rows.md MAC-CTL-10.4:
    // #fafafa, the opaque track round the knob (measured,
    // os-probe run 45252258079, macOS 15, Reduce Transparency off, `*.normal.scroller_knob_legacy`
    // `common`, the commonest colour after the knob's)
    scrollbar_track_legacy: srgb8(0xfafa_faff),
    // `tooltip.panel.fill`: #f6f6f6, opaque, Reduce Transparency on, as the menu, the dialog and
    // the popover are stated: the translucent fill with it off (#d9d9d9 at alpha 0.90) shows its
    // blurred backdrop, which the model does not say (measured, measured/macos-rows.md MAC-52.1,
    // MAC-31.1)
    tooltip_background: srgb8(0xf6f6_f6ff),
    // `tooltip.text.color`: #000000b2, macOS 26's, read on letters that cover their pixels whole
    // (measured, measured/macos-rows.md MAC-64.15)
    tooltip_foreground: Some(srgb8(0x0000_00b2)),
    // `window.title_bar_background`: platform-facts.md (§2.2): a key window's title bar with Reduce
    // Transparency on, measured on macOS 14 and 15, which agree (os-probe run 40320895749,
    // os-probe-macos-14/probe.toml)
    title_bar_background: srgb8(0xffff_ffff),
    // `window.inactive_title_bar_background`: platform-facts.md (§2.2): the title bar of a window
    // that is not key while another window of the application is, measured on macOS 14 and 15,
    // which agree (os-probe run 40324458365, os-probe-macos-14/not-key/probe.toml)
    title_bar_inactive_background: Some(srgb8(0xecec_ecff)),
    // `window.title_bar.stroke`, its lower side: with Reduce Transparency on (measured,
    // measured/macos-rows.md MAC-60.12)
    title_bar_line: srgb8(0xd0d0_d0ff),
    // `slider.track_color`: platform-facts.md (§2.9): black at alpha 13/255 (measured, os-probe run
    // 40348854007, renders/aqua/slider-regular@2x.png; a key window draws #eaeaea over #f6f6f6,
    // os-probe-macos-14/probe.toml), not muted_color; over background_color #e0e0e0
    slider_track: srgb8(0x0000_000d),
    // `slider.tick.fill` (measured, measured/macos-rows.md MAC-60.16)
    slider_tick: srgb8(0x0000_0026),
    slider_thumb: None,
    // `slider.thumb` PRESSED fill: #f0f0f0, at rest #ffffff (measured, os-probe runs 45198750893
    // and 45208260830, macOS 15, `*.pressed.slider_knob` `fill`)
    slider_thumb_pressed: Some(srgb8(0xf0f0_f0ff)),
    // `slider.disabled_fill_color`: platform-facts.md (§2.9): no value fill when disabled, the bar
    // black at alpha 7/255 on both sides of the knob (measured, os-probe run 40348854007,
    // renders/aqua/slider-regular-disabled@2x.png), the groove's own
    slider_disabled_fill: layer_above(srgb8(0x0000_0007), srgb8(0x0000_0007)),
    // `slider.disabled_track_color`: platform-facts.md (§2.9): black at alpha 7/255 (measured, the
    // same render); over background_color #e6e6e6
    slider_disabled_track: Some(srgb8(0x0000_0007)),
    // `slider.disabled_thumb_color`: platform-facts.md (§2.9): white at alpha 128/255 (measured,
    // the same render); over background_color #f6f6f6
    slider_disabled_thumb: Some(srgb8(0xffff_ff80)),
    // `spinner.fill_color`: platform-facts.md (§2.23): black fins at a graded alpha, the leading
    // one 82/255 (measured in the probe's renders/aqua/progress_spinning-regular@2x.png); over the
    // window background #a0a0a0
    spinner: srgb8(0x0000_0052),
    // `menu.hover_text_color`: platform-facts.md: selectedMenuItemTextColor, probe
    menu_hover_foreground: srgb8(0xffff_ffff),
    menu_hover: None,
    menu_quiet_foreground: None,
    // `menu.item(HOVER).fill`: #0064e1, Reduce Transparency on, on the default accent (measured,
    // measured/macos-rows.md MAC-60.5)
    menu_row: Some(srgb8(0x0064_e1ff)),
    // `tab.tab.fill`: an unselected tab at rest, black at alpha 13/255 (measured, os-probe run
    // 45252258079, macOS 15, Reduce Transparency off, `*.normal.tab` `fill`)
    tab_fill: srgb8(0x0000_000d),
    // `tab.tab` PRESSED fill: measured/macos-rows.md MAC-60.2:
    // an unselected tab pressed, #f0f0f0 (measured, os-probe run
    // 45198750893, macOS 15, `*.pressed.tab` `fill`)
    tab_pressed: srgb8(0xf0f0_f0ff),
    tab_selected: None,
    // `tab.active_background`, `tab.label` SELECTED: platform-facts.md (§2.11): the selected tab
    // white, lettered
    // #262626, a composite over the opaque fill (measured, os-probe run 45252258079, macOS 15,
    // Reduce Transparency off, `aqua.normal.tab_One` `fill`, `label`)
    tab_selected_off_accent: Some((srgb8(0xffff_ffff), srgb8(0x2626_26ff))),
    tab_selected_edge: None,
    tab_selected_shadow: None,
    // `sidebar.background_color`: platform-facts.md (§2.12): NSVisualEffectView's sidebar
    // material, which blends what lies behind the window (#dddddd over the runners' black
    // desktop, os-probe run 45252258079, macOS 15, Reduce Transparency off,
    // `*.normal.source_list_row` `fill`), stated in its opaque rendering with Reduce Transparency
    // on, #f6f6f6 (measured, os-probe run 40320895749), as the model has no material form whose
    // blur and tint a source states; its label over that rendering #494949 (measured, os-probe
    // run 45231684209, macOS 15, Reduce Transparency on, `aqua.normal.source_list_row` `fill`
    // #f6f6f6, `label`, `ink`)
    sidebar_background: srgb8(0xf6f6_f6ff),
    sidebar_foreground: srgb8(0x4949_49ff),
    // `sidebar.item` SELECTED and PRESSED fill: measured/macos-rows.md MAC-61.8, MAC-60.3:
    // #0064e1, on the default accent, over the material's Reduce
    // Transparency rendering, as the sidebar's fill (measured, os-probe run 45231684209, macOS 15,
    // Reduce Transparency on, `aqua.pressed.source_list_row` `fill`)
    sidebar_selected: Some(srgb8(0x0064_e1ff)),
    // `sidebar.item`, `item_label`, `item_icon`, `section_header` (measured,
    // measured/macos-rows.md MAC-61.8, MAC-61.10)
    source_list: SourceList {
        unfocused: Some(srgb8(0xdddd_ddff)),
        unfocused_label: Some(SourceInk::Own(srgb8(0x4242_42ff))),
        icon: Some(SourceInk::OfAccent(srgb8(0x0a7a_ffff))),
        unfocused_icon: Some(SourceInk::OfAccent(srgb8(0x006d_f2ff))),
        heading: Some(srgb8(0xb6b6_b6ff)),
    },
    // `switch.unchecked_background`: platform-facts.md (§2.21): black at alpha 26/255 (measured,
    // renders/aqua/switch-regular-off@2x.png); over background_color #d4d4d4
    switch_unchecked: srgb8(0x0000_001a),
    // `switch.thumb_background`: platform-facts.md (§2.21): white (measured)
    switch_thumb: srgb8(0xffff_ffff),
    // `switch.thumb(PRESSED).fill` (measured, measured/macos-rows.md MAC-60.30)
    switch_pressed_thumb: Some(srgb8(0xf0f0_f0ff)),
    // `switch.track` PRESSED fill: the off track pressed, black at alpha 41/255, at rest 26/255
    // (measured, os-probe run 45208260830, macOS 15, `*.pressed.switch_off` `common`)
    switch_pressed_unchecked: srgb8(0x0000_0029),
    // `switch.disabled_unchecked_background`: platform-facts.md (§2.21): black at alpha 7/255
    // (measured, os-probe run 40348854007, renders/aqua/switch-regular-disabled-off@2x.png); over
    // background_color #e6e6e6
    switch_disabled_unchecked: srgb8(0x0000_0007),
    // `switch.disabled_thumb_color`: platform-facts.md (§2.21): white at alpha 128/255 (measured,
    // the same render), with no track under it: over the window's #ececec #f6f6f6, opaque (derived,
    // measured/macos-rows.md MAC-60.30)
    switch_disabled_thumb: Some(srgb8(0xf6f6_f6ff)),
    // `combo_box.background_color`: platform-facts.md (§2.24): controlColor, probe
    combo_background: srgb8(0xffff_ffff),
    // `combo_box.font.color`: platform-facts.md (§2.24): controlTextColor, probe; over the fill
    // #272727
    combo_foreground: srgb8(0x0000_00d8),
    // `combo_box.field` PRESSED fill: #f0f0f0, at rest #ffffff, read on the highlighted cell, as
    // the mouse-down opens the menu over the button (measured, os-probe run 45208260830, macOS 15,
    // `*.highlighted.popup` `fill`)
    combo_pressed: srgb8(0xf0f0_f0ff),
    // `combo_box.field(DISABLED).fill`: white at alpha 128/255 (measured, measured/macos.md A26,
    // measured/macos-rows.md MAC-CTL-3.1)
    combo_disabled: srgb8(0xffff_ff80),
    // `combo_box.edit_arrow_button(PRESSED).fill` (measured, measured/macos-rows.md MAC-61.4)
    combo_edit_held: Some(HeldSquare {
        fill: [srgb8(0x137c_ebff), srgb8(0x0068_ebff)],
        arrow: None,
    }),
    calendar: LIGHT_CALENDAR,
    // `segmented_control.active_background`: Interactive state colors (platform-facts.md section
    // 2.25 macOS) platform-facts.md (§2.25): the selected segment in a key window, measured on
    // macOS 14 and 15, which agree (os-probe run 40320895749, os-probe-macos-14/probe.toml);
    // pressed #f0f0f0; both under every accent (measured, MAC-50.4; fits-accents.md, 2.3)
    segmented_active: Some((srgb8(0xffff_ffff), srgb8(0xf0f0_f0ff))),
    // `segmented_control.active_text_color`: platform-facts.md (§2.25): labelColor (probe); a key
    // window's selected label measures within one level of it over the segment on macOS 14 and 15
    // (os-probe run 40320895749, os-probe-macos-14/renders/key_window/aqua.png)
    segmented_active_foreground: Some(srgb8(0x0000_00d8)),
    // `segmented_control.segment` PRESSED fill: measured/macos-rows.md MAC-51.2:
    // an unselected segment pressed, #f0f0f0
    // (measured, os-probe run 45198750893, macOS 15, `*.pressed.segment` `fill`)
    segment_pressed: srgb8(0xf0f0_f0ff),
    // `expander.arrow.color`: a DisclosureGroup's chevron, tertiaryLabelColor: #b6b6b6 over
    // #f6f6f6, black at alpha 66/255 (measured, macos.md 14, 118)
    expander_arrow: srgb8(0x0000_0042),
    // `expander.arrow(PRESSED).color`: secondaryLabelColor (measured, macos.md 17)
    expander_arrow_pressed: Some(srgb8(0x0000_007f)),
    // `splitter.grip.fill`: black at alpha 26/255 (measured, macos.md 77, E27)
    splitter_grip: srgb8(0x0000_001a),
    // `toolbar.button_label.color`: #606060, hovered alike; pressed #343434; opaque over the
    // opaque title bar (measured, os-probe run 45252258079, macOS 15, Reduce Transparency off,
    // `*.normal.toolbar_button`, `*.hovered.toolbar_button`, `*.pressed.toolbar_button` `label`)
    toolbar_label: srgb8(0x6060_60ff),
    // `toolbar.button_label(HOVER)`: as at rest, and translucent and unchanged over the probe's
    // backdrops (run 45231684209's toolbar sheet, `*.normal.toolbar_button`,
    // `*.hovered.toolbar_button` `label`)
    toolbar_label_hover: None,
    toolbar_label_pressed: srgb8(0x3434_34ff),
    // `toolbar.button` HOVER and PRESSED fill: measured/macos-rows.md MAC-34.1:
    // #dfdfdf hovered, #d2d2d2
    // pressed, over the title bar's #ececec, opaque over the opaque title bar (measured, os-probe
    // run 45252258079, macOS 15, Reduce Transparency off, `aqua.hovered.toolbar_button`,
    // `aqua.pressed.toolbar_button`, `aqua.normal.toolbar_button` `fill`)
    toolbar_button_hover: srgb8(0xdfdf_dfff),
    toolbar_button_pressed: srgb8(0xd2d2_d2ff),
    toolbar_button_pressed_still: None,
    toolbar_button_held: None,
    // `toolbar.button.fill`, `(DISABLED)`: none, the title bar inside the rest ring, disabled
    // alike, the image-only button with no ring (measured, os-probe run 45634379188, macOS 15,
    // toolbar states sheet, `toolbar_bezel_fitted-toolbar_states_sheet.toml`,
    // `aqua.normal.toolbar_button`, `aqua.normal.toolbar_image` `fill` "none (the title bar)";
    // `aqua.normal.toolbar_button_disabled` `fill`, `edge_*`); the 1 px rest ring is not stated
    toolbar_button_rest: None,
    toolbar_button_edge: None,
    // `toolbar.button.stroke` with the shapes of toolbar buttons shown: #dfdfdf over #ececec, the
    // outline the image-only button then has (measured, measured/macos-rows.md MAC-54.2)
    toolbar_button_shape: Some(srgb8(0xdfdf_dfff)),
    // `toolbar.button_label` DISABLED: measured/macos-rows.md MAC-CTL-14.1:
    // #acacac, opaque (measured, the same run's
    // `controls-toolbar_states_sheet.toml`, `aqua.normal.toolbar_button_disabled` `label`)
    toolbar_label_disabled: srgb8(0xacac_acff),
    // `toolbar.button` CHECKED fill, at rest, HOVER and PRESSED: measured/macos-rows.md
    // MAC-CTL-14.1 at rest, the other two by the run alone: the toolbar-bezel
    // button as an on `NSButtonTypePushOnPushOff` toggle, #dfdfdf at rest (the hover fill's
    // colour), #c6c6c6 hovered, #b9b9b9 pressed, opaque over the opaque title bar (measured, the
    // same run's `controls-toolbar_states_sheet.toml`,
    // `aqua.{normal,hovered,pressed}.toolbar_toggle_on` `fill`); unchanged under the red accent,
    // so kept under any accent (os-probe run 45663039135, macOS 15,
    // `os-probe-macos-15-controls-accent/controls-toolbar_states_sheet.toml`, 48 of 48 entries
    // equal to the default accent's)
    toolbar_checked_off_accent: Some((srgb8(0xdfdf_dfff), srgb8(0xc6c6_c6ff), srgb8(0xb9b9_b9ff))),
    toolbar_checked_hover: None,
    // `toolbar.button_label` CHECKED, at rest, HOVER and PRESSED: #424242 at
    // rest, #343434 hovered and pressed (the same keys, `label`)
    toolbar_checked_label: (srgb8(0x4242_42ff), srgb8(0x3434_34ff), srgb8(0x3434_34ff)),
    // `toolbar.button_icon.color`, `(HOVER)`: the image-only button's glyph, #676767 at rest,
    // #666666 hovered, its pixel farthest from the fill (measured, the same run's
    // `controls-toolbar_states_sheet.toml`, `aqua.{normal,hovered}.toolbar_image` `ink`)
    toolbar_icon: (srgb8(0x6767_67ff), srgb8(0x6666_66ff)),
    // `toolbar.button_icon` CHECKED, at rest, HOVER and PRESSED: the glyph of
    // the image-only and the titled button as an on `NSButtonTypePushOnPushOff` toggle, #4b4b4b at
    // rest, #3b3b3b hovered and pressed, alike on both, not the checked label's colour; unchanged
    // under the red accent (measured, os-probe run 45663039135, macOS 15, toolbar states sheet,
    // `os-probe-macos-15-controls{,-accent}/controls-toolbar_states_sheet.toml`,
    // `aqua.{normal,hovered,pressed}.toolbar_{image_on,titled_image_on}` `icon`)
    toolbar_checked_icon: (srgb8(0x4b4b_4bff), srgb8(0x3b3b_3bff), srgb8(0x3b3b_3bff)),
    // `toolbar.button_icon` DISABLED: #afafaf on the image-only and the titled button, not
    // the disabled label's colour (measured, the same run's
    // `controls-toolbar_states_sheet.toml`,
    // `aqua.normal.toolbar_{image_disabled,titled_image_disabled}` `icon`)
    toolbar_icon_disabled: srgb8(0xafaf_afff),
    // `card.container.fill`: NSBox (primary, untitled), black at alpha 8/255 (measured, os-probe
    // run 45252258079, macOS 15, `*.normal.box` `fill`)
    card_fill: srgb8(0x0000_0008),
    // `card.container.stroke`: NSBox (primary, untitled), black at alpha 19/255, 1 px (measured,
    // os-probe run 45198750893, macOS 15, `*.normal.box` `edge_*`)
    card_border: Some(srgb8(0x0000_0013)),
    // `button.label.color`, the destructive button's: systemRedColor, on the plain bezel (measured,
    // measured/macos.md R3, measured/macos-rows.md MAC-27.1)
    button_destructive_foreground: srgb8(0xff3b_30ff),
    button_destructive: None,
    // `input.field.stroke`: black at alpha 20/255 on the top and the sides, 61/255 at the bottom
    // (measured, macos.md 103)
    input_edge: FieldEdge {
        top: srgb8(0x0000_0014),
        side: srgb8(0x0000_0014),
        bottom: srgb8(0x0000_003d),
    },
    // `input.field(DISABLED).stroke`: #00000005 along the top, #0000001b at the bottom (measured,
    // measured/macos-rows.md MAC-CTL-4.1), the sides as the top
    input_disabled_edge: Some(FieldEdge {
        top: srgb8(0x0000_0005),
        side: srgb8(0x0000_0005),
        bottom: srgb8(0x0000_001b),
    }),
    // `text_area.field.fill`: textBackgroundColor (measured/macos-rows.md TEXT-1.3)
    text_area_background: srgb8(0xffff_ffff),
    // `colors.find_highlight`: #ffff00 (measured, measured/macos-rows.md MAC-47.1)
    find_highlight: srgb8(0xffff_00ff),
    // `colors.spelling_error`: the dots' #ff6c64 (measured, measured/macos-rows.md MAC-32.1)
    spelling_error: srgb8(0xff6c_64ff),
    // `list.header` stroke, `list.header_separator.fill`: #e5e5e5 both (measured, macos.md E18,
    // measured/macos-rows.md MAC-CTL-11.1)
    list_header_line: srgb8(0xe5e5_e5ff),
    list_header_line_above: None,
    list_header_separator: srgb8(0xe5e5_e5ff),
    // `window.title.color` in a window that is not key: #a4a4a4 (measured, measured/macos-rows.md
    // MAC-66.21)
    title_inactive: Some(srgb8(0xa4a4_a4ff)),
    // `window.caption_button` fill and stroke: close, minimize and zoom, then all three in a
    // window that is not key (measured, macos.md E15, measured/macos-rows.md F2W-2.3)
    caption_buttons: [
        (srgb8(0xff5f_57ff), Some(srgb8(0xdf3d_35ff))),
        (srgb8(0xfebc_2eff), Some(srgb8(0xdf9b_0bff))),
        (srgb8(0x28c8_40ff), Some(srgb8(0x06a6_1dff))),
    ],
    caption_buttons_inactive: (srgb8(0xcaca_caff), Some(srgb8(0xa6a6_a6ff))),
    // `window.caption_button(PRESSED).fill`: #b43d37 and #b3811f, darker (measured,
    // measured/macos-rows.md MAC-65.36)
    caption_held: Some([srgb8(0xb43d_37ff), srgb8(0xb381_1fff)]),
    // `window.caption_icon.color`: the strongest pixel of each mark at scale 2 (measured,
    // measured/macos-rows.md MAC-65.36)
    caption_marks: [srgb8(0x7e07_07ff), srgb8(0xb371_0cff), srgb8(0x0062_00ff)],
    // `progress_bar.track.fill`: black at alpha 13/255 (measured, macos.md 100,
    // measured/macos-rows.md MAC-CTL-9.1)
    progress_bar_track: srgb8(0x0000_000d),
    // `menu.panel.fill`: #ececec, Reduce Transparency on (measured, macos.md E8,
    // measured/macos-rows.md MAC-23.5)
    menu_background: srgb8(0xecec_ecff),
    // `segmented_control.track`: black at alpha 13/255 in a line at 24/255 (measured, macos.md 107)
    segmented_track: srgb8(0x0000_000d),
    segmented_rim: Some(FieldEdge::all(srgb8(0x0000_0018))),
    // `segmented_control.separator.fill`: black at alpha 38/255 with the track's 13/255 under it
    // (measured, macos.md 95, 107, E28)
    segment_separator: layer_above(srgb8(0x0000_0026), srgb8(0x0000_000d)),
    // `toolbar.button_icon(PRESSED).color`: #3c3c3c (measured, macos.md 34, E24)
    toolbar_icon_pressed: Some(srgb8(0x3c3c_3cff)),
    // `dialog.panel.fill`, `popover.panel.fill`: #eaeaea and #f6f6f6, Reduce Transparency on
    // (measured, macos.md E9, measured/macos-rows.md MAC-26.1)
    dialog_background: srgb8(0xeaea_eaff),
    popover_background: srgb8(0xf6f6_f6ff),
    // `colors.scrim`: #aaaaaa at alpha 0.6, over a window with a sheet (measured, macos.md E12,
    // measured/macos-rows.md MAC-18.2)
    scrim: srgb8(0xaaaa_aa99),
    // `tag.container.fill`: a token's (measured, measured/macos.md A17, measured/macos-rows.md
    // MAC-CTL-6.1)
    tag_fill: Some(srgb8(0xb2d7_ffff)),
    // `window.frame`, `dialog.panel`, `menu.panel`, `popover.panel`, `tooltip.panel` shadows: the
    // line round the panel, then its shadow (fitted, fits.md S9, S10, S12 to S14)
    window_shadow: panel_shadow(0.13, 0.4, 40.0, 18.0),
    window_inactive_shadow: panel_shadow(0.12, 0.25, 24.0, 8.0),
    // `window.frame.stroke`, `tooltip.panel.stroke`, `popover.panel.stroke`, `dialog.panel.stroke`:
    // none that shows with Reduce Transparency on, which the fills are stated for: the edge rows
    // lie within 4 of 255 of the fill, the top of a window that is not key and of the alert 6 and
    // 7 above it (os-probe run 52053201519, `window-plain`, `alert-buttons_3`, `popover-min_y`; run
    // 53052267363, `tip-long`; the window's measured/macos-rows.md MAC-59.2); with it off a window
    // has a rim of #ededed (measured, measured/macos-rows.md F2W-6.3)
    window_rim: PanelRim::Absent,
    window_inactive_rim: PanelRim::Absent,
    tooltip_rim: PanelRim::Absent,
    menu_rim: PanelRim::Unread,
    popover_rim: PanelRim::Absent,
    dialog_rim: PanelRim::Absent,
    // `menu.panel`, `popover.panel`, `tooltip.panel` shadows (fitted, fits.md S12, S13, S14)
    menu_shadow: panel_shadow(0.12, 0.25, 16.0, 4.0),
    popover_shadow: panel_shadow(0.12, 0.25, 16.0, 4.0),
    tooltip_shadow: panel_shadow(0.08, 0.2, 8.0, 2.0),
    // `button.body`, `combo_box.field` shadows (fitted, fits.md S21)
    button_shadow: Some([
        shadow_layer(0.96, 2.95, -2.44, -0.56),
        shadow_layer(1.0, 2.15, -3.16, 2.8),
    ]),
    // `checkbox.indicator`, `radio.indicator` shadows: none (fits.md S22)
    checkbox_shadow: None,
    // `segmented_control.segment(SELECTED)` shadows (fitted, fits.md S23)
    segment_shadow_unread: false,
    segment_shadow: Some([
        shadow_layer(0.15, 0.0, 1.0, 0.0),
        shadow_layer(1.0, 2.05, -1.46, 1.04),
    ]),
    // `slider.thumb.shadows` (measured, measured/macos-rows.md MAC-60.43)
    slider_thumb_shadow: [
        shadow_layer(0.086, 0.48, 0.0, 0.67),
        shadow_layer(0.228, 1.72, 0.0, 0.27),
    ],
    // `switch.thumb.shadows`: no fit settled it in light (measured/macos-rows.md MAC-60.44)
    switch_thumb_shadow: None,
    dialog_shadow: None,
    contrast_outer_lines: None,
    popover_background_end: None,
    menu_separator: None,
    contrast_edges: ContrastEdges::NONE,
    tree_arrow: None,
    translucent: translucent::MONTEREY_LIGHT,
    // `list.drop_indicator` (measured, measured/macos-rows.md MAC-63.35)
    list_drop_line: true,
    tab_edge: None,
    // `sidebar.container.stroke`: the divider, #d1d1d1, read with Reduce Transparency off and
    // stated with it on too (measured, measured/macos-rows.md MAC-66.18)
    sidebar_line: Some(srgb8(0xd1d1_d1ff)),
    sidebar_pressed: None,
    // `switch.on_mark.fill`, `switch.off_mark.stroke`: #ffffff and black at 0.33 (measured,
    // measured/macos-rows.md MAC-65.44)
    switch_on_mark: srgb8(0xffff_ffff),
    switch_off_mark: srgb8(0x0000_0054),
    // `segmented_control.label(DISABLED).color`, the chosen segment's too (measured,
    // measured/macos-rows.md MAC-64.24)
    segment_disabled_label: srgb8(0x0000_0040),
    toolbar_button_active_edges: None,
    toolbar_checked_edge: None,
    contrast_tooltip_line: None,
    control_disabled_text: None,
    placeholder_disabled: None,
};

/// `macos-monterey`'s dark scheme.
const MONTEREY_DARK: SchemeColors = SchemeColors {
    // `defaults.background_color`: platform-facts.md: windowBackgroundColor, probe
    background: srgb8(0x3232_32ff),
    // `defaults.text_color`: platform-facts.md: labelColor, probe; over background_color #e0e0e0
    foreground: srgb8(0xffff_ffd8),
    // `defaults.muted_color`: platform-facts.md: secondaryLabelColor, probe; over background_color
    // #a3a3a3
    muted: srgb8(0xffff_ff8c),
    // `defaults.border.color`: platform-facts.md (§2.1.3): separatorColor, probe; over
    // background_color #464646
    border: srgb8(0xffff_ff19),
    // `defaults.surface_color`: platform-facts.md: controlBackgroundColor, probe
    surface: srgb8(0x1e1e_1eff),
    // `defaults.accent_color`: platform-facts.md (§2.1.3): controlAccentColor, probe, the same as
    // in Aqua, as on macOS 26.6.2 and 27.0.1 (os-probe-macos-26 and os-probe-xcode-27, probe.toml)
    accent: srgb8(0x007a_ffff),
    // `defaults.accent_text_color`: platform-facts.md: alternateSelectedControlTextColor, probe
    accent_foreground: srgb8(0xffff_ffff),
    // `defaults.shadow_color`: platform-facts.md: NSShadow.shadowColor's default, black at 1/3
    // (85/255, the nearest 8-bit alpha)
    shadow: srgb8(0x0000_0055),
    // `defaults.link_color`: platform-facts.md: linkColor, probe
    link: srgb8(0x419c_ffff),
    // `defaults.selection_background`: platform-facts.md (§2.1.3): selection_background,
    // selection_text_color, selection_inactive_background, selection_inactive_text_color,
    // text_selection_background and text_selection_color: selectedContentBackgroundColor,
    // alternateSelectedControlTextColor, unemphasizedSelectedContentBackgroundColor and labelColor
    // on it, selectedTextBackgroundColor and selectedTextColor, probe; labelColor's measured on
    // macOS 15 (os-probe run 42215651196)
    selection_background: srgb8(0x0059_d1ff),
    // `defaults.selection_text_color`: alternateSelectedControlTextColor (measured, os-probe run
    // 41006842699, macOS 15.7.9, probe.toml
    // `macos.colors.darkAqua.alternateSelectedControlTextColor`; `docs/facts/macos/roles.toml` on
    // `v0.8.0-rc1` at `78ee0efd`, `role.selection.foreground` scheme:dark)
    selection_foreground: srgb8(0xffff_ffff),
    // `defaults.selection_inactive_background`: platform-facts.md (§2.1.3),
    // unemphasizedSelectedContentBackgroundColor, the drawn row measured on macOS 15 and 26
    selection_inactive_background: srgb8(0x4646_46ff),
    // `defaults.selection_inactive_text_color`: platform-facts.md (§2.1.3), labelColor, the
    // unemphasized row's label measured on macOS 15 and 26
    selection_inactive_foreground: srgb8(0xffff_ffd8),
    // `defaults.text_selection_background`: selectedTextBackgroundColor, which AppKit's
    // NSColor.h:222 in Xcode 16.4's macOS 15.5 SDK (`xcode@16.4`) declares and
    // `role.global.selection_text_background` takes (measured, os-probe run 41006842699, macOS
    // 15.7.9, probe.toml `macos.colors.darkAqua.selectedTextBackgroundColor`;
    // `docs/facts/macos/roles.toml` on `v0.8.0-rc1` at `78ee0efd`, `input.highlight` scheme:dark)
    text_selection_background: srgb8(0x3f63_8bff),
    // `defaults.text_selection_color`: selectedTextColor (measured, os-probe run 41006842699, macOS
    // 15.7.9, probe.toml `macos.colors.darkAqua.selectedTextColor`; `docs/facts/macos/roles.toml`
    // on `v0.8.0-rc1` at `78ee0efd`, `role.global.selection_text_foreground` scheme:dark)
    text_selection_foreground: srgb8(0xffff_ffff),
    // `text_selection.unfocused_background` and `unfocused_foreground`: the named system colours
    // unemphasizedSelectedTextBackgroundColor and unemphasizedSelectedTextColor, probe (os-probe
    // run 42215651196, macOS 15, `[macos.colors.darkAqua]`; 0.7.2 states neither)
    text_selection_inactive_background: srgb8(0x4646_46ff),
    text_selection_inactive_foreground: srgb8(0xffff_ffff),
    // `defaults.disabled_text_color`: platform-facts.md: disabledControlTextColor, probe; over
    // background_color #656565
    disabled_text: srgb8(0xffff_ff3f),
    // `defaults.focus_ring_color`: platform-facts.md (§2.1.5): keyboardFocusIndicatorColor, probe;
    // over background_color #266d98
    focus_ring: srgb8(0x1aa9_ff7f),
    // `defaults.danger_color`: platform-facts.md (§2.1.4): systemRedColor, systemOrangeColor,
    // systemGreenColor and systemBlueColor, probe; the text on the fill is stated by no source
    // (measured/macos.md R3)
    error: srgb8(0xff45_3aff),
    // `defaults.warning_color`: systemOrangeColor (measured, os-probe run 41006842699, macOS
    // 15.7.9, probe.toml `macos.colors.darkAqua.systemOrangeColor`; `docs/facts/macos/roles.toml`
    // on `v0.8.0-rc1` at `78ee0efd`, `role.@system_orange` scheme:dark)
    warning: srgb8(0xff9f_0aff),
    // `defaults.success_color`: systemGreenColor (measured, os-probe run 41006842699, macOS 15.7.9,
    // probe.toml `macos.colors.darkAqua.systemGreenColor`; `docs/facts/macos/roles.toml` on
    // `v0.8.0-rc1` at `78ee0efd`, `role.@system_green` scheme:dark)
    success: srgb8(0x32d7_4bff),
    // `defaults.info_color`: systemBlueColor (measured, os-probe run 41006842699, macOS 15.7.9,
    // probe.toml `macos.colors.darkAqua.systemBlueColor`; `docs/facts/macos/roles.toml` on
    // `v0.8.0-rc1` at `78ee0efd`, `role.@system_blue` scheme:dark)
    info: srgb8(0x0a84_ffff),
    // `button.background_color`: platform-facts.md (§2.3): controlColor, probe; over the window
    // background #656565
    button_background: srgb8(0xffff_ff3f),
    // `button.active_background`: platform-facts.md (§2.3); `docs/facts/macos/button.toml` on
    // `v0.8.0-rc1` at `78ee0efd`, `button.body.fill` states [pressed] (measured, os-probe run
    // 41006842699, macOS 15, layers-key-push.toml `key.push.darkAqua.pressed.*-plain.fill`)
    button_pressed: Some(srgb8(0xffff_ff5c)),
    // `button.disabled_background`: platform-facts.md (§2.3): the bezel at half its alpha, white at
    // 32/255 (measured, os-probe run 40348854007,
    // renders/darkAqua/push_button-regular-disabled@2x.png, not key); over background_color #4c4c4c
    button_disabled: srgb8(0xffff_ff20),
    // `button.font.color`: platform-facts.md (§2.3): controlTextColor, probe; over the button's
    // fill #e7e7e7
    button_foreground: srgb8(0xffff_ffd8),
    // `button.active_text_color`: as at rest: `docs/facts/macos/button.toml` on `v0.8.0-rc1` at
    // `78ee0efd` states no dark pressed `button.label.text.fill` (the pressed capture reads
    // #ffffffd9, the rest #ffffffda; os-probe run 41006842699, macOS 15)
    button_pressed_foreground: None,
    // a disabled checked toggle's label: the disabled button's, as in the light scheme
    button_checked_disabled_foreground: None,
    // `button.label` `variant=Flat`: measured/macos-rows.md MAC-60.1:
    // the borderless button's labels: #ffffff8c at rest, labelColor pressed, its #ffffffd8 drawn as
    // #ffffffd9 (measured, os-probe run 41006842699, `os-probe-macos-15/layers-key-styles_b.toml`,
    // `key.styles_b.darkAqua.{normal,pressed}.*-flat.label`; `docs/facts/macos/button.toml` on
    // `v0.8.0-rc1` at `78ee0efd`, `button.label.text.fill` preset:macos-monterey scheme:dark
    // variants [flat], row MAC-B01); disabled, the push button's, as in the light scheme
    button_flat_foreground: Some((srgb8(0xffff_ff8c), srgb8(0xffff_ffd8), None)),
    // `checkbox.indicator(NONE).fill`: white from alpha 33/255 at the top to 73/255 at the bottom,
    // not controlBackgroundColor (measured, os-probe run 40348854007,
    // renders/darkAqua/checkbox-regular-off@2x.png, the radio's the same; fits-accents.md, L191;
    // its first row is a lighter line, #ffffff2e, left out)
    checkbox_unchecked: [srgb8(0xffff_ff21), srgb8(0xffff_ff49)],
    // `checkbox.unchecked_border_color`: platform-facts.md (§2.5): ← border.color, none: the fill
    // runs to the box's edge, a faint dark rim outside it (measured, the same render;
    // `checkbox_shadow`)
    checkbox_unchecked_border: FieldEdge::NONE,
    // `checkbox.indicator(PRESSED).stroke`: as at rest: every pressed edge pixel is the pressed
    // fill #ffffff5c (top #ffffff62), so no line of its own shows (measured, os-probe run
    // 45198750893, macOS 15, `*.pressed.checkbox_off` `edge_*`)
    checkbox_pressed_border: None,
    // `radio.indicator(PRESSED).stroke`: as at rest: the pressed circle's edge, left #f9f9f95b
    // (top #fcfcfc62), is the pressed fill #ffffff5c within 6 levels, no line of its own
    // (measured, os-probe run 45345116763, macOS 15, `*.pressed.radio_off` `fill`, `edge_*`)
    radio_pressed_border: None,
    // `checkbox.indicator` PRESSED fill: white at alpha 92/255, at rest 41/255 (measured, the
    // same run, `*.pressed.checkbox_off` `fill`)
    checkbox_pressed: srgb8(0xffff_ff5c),
    // `checkbox.indicator`, `radio.indicator` DISABLED fill: measured/macos-rows.md MAC-CTL-2.1:
    // white at alpha 21/255, the box's and the circle's
    // (measured, os-probe run 45345116763, macOS 15, `*.normal.checkbox_disabled_off`,
    // `*.normal.radio_disabled_off` `fill`)
    checkbox_disabled: srgb8(0xffff_ff15),
    // `checkbox.indicator(DISABLED).stroke`: none: every edge pixel is within 6 alpha levels of the
    // fill (#ffffff17 to #ffffff1b; the circle's #ffffff18, #f6f6f61c), so no line of its own shows
    // (measured, the same run, `*.normal.{checkbox,radio}_disabled_{off,on}` `edge_*`)
    checkbox_disabled_border: FieldEdge::NONE,
    // `checkbox.indicator(DISABLED|CHECKED).fill`: not the accent: white at alpha 33/255 in the
    // box's middle row, the same under every accent (measured, MAC-50.4; fits-accents.md, 2.3)
    checkbox_checked_disabled: Some(srgb8(0xffff_ff21)),
    // `checkbox.checkmark(DISABLED|CHECKED).color`, `radio.dot(DISABLED|CHECKED).fill`: white at
    // alpha 64/255 (measured, macos.md 18, measured/macos-rows.md MAC-CTL-2)
    checkbox_disabled_mark: Some(srgb8(0xffff_ff40)),
    // The marks of the checked box, the circle and the pop-up's arrows, `button.label(CHECKED)`
    // and the default button's: labelColor's white, at rest and pressed (measured,
    // measured/macos-rows.md MAC-50.9; os-probe run 41006842699, `button-pass`, and, for the
    // marks, run 53052267363, `accents/blue`, `normal` and `highlighted`: alpha 217 to 218, as
    // labelColor reads)
    on_accent: Some(srgb8(0xffff_ffd8)),
    on_accent_pressed: None,
    // `input.field.fill`: white at alpha 13/255, not textBackgroundColor (measured, macos.md 104,
    // measured/macos-rows.md MAC-CTL-4.1)
    input_background: srgb8(0xffff_ff0d),
    // `input.caret_color`: platform-facts.md (§2.4): textInsertionPointColor, probe
    caret: srgb8(0x007a_ffff),
    // `input.field(DISABLED).fill`: white at alpha 6/255 (measured, macos.md E5,
    // measured/macos.md R13, measured/macos-rows.md MAC-CTL-4.1)
    input_disabled: Some(srgb8(0xffff_ff06)),
    // `input.font.color`: platform-facts.md (§2.4): textColor, probe
    input_foreground: srgb8(0xffff_ffff),
    // `input.placeholder_color`: platform-facts.md: placeholderTextColor, probe; over the field's
    // background_color #565656
    placeholder: srgb8(0xffff_ff3f),
    // `list.alternate_row_background`: platform-facts.md (§2.15):
    // alternatingContentBackgroundColors[1], probe; over the list's background_color #292929
    list_alternate: srgb8(0xffff_ff0c),
    // `list.background_color`: platform-facts.md (§2.15): controlBackgroundColor, probe,
    // alternatingContentBackgroundColors[0]
    list_background: srgb8(0x1e1e_1eff),
    // `list.grid_color`: #ffffff19, what a shown grid line draws (gridColor itself is #1a1a1a),
    // on macOS 15 and 26 (measured, macos.md E3, measured/macos-rows.md MAC-CTL-11.2)
    list_grid: srgb8(0xffff_ff19),
    // `list.header_background`: platform-facts.md (§2.15): the table's own fill in a key window,
    // measured on macOS 14 and 15, which agree (os-probe run 40320895749,
    // os-probe-macos-14/probe.toml)
    list_header_background: srgb8(0x1e1e_1eff),
    // `list.header_font.color`: platform-facts.md (§2.15): headerTextColor, probe
    list_header_foreground: srgb8(0xffff_ffff),
    // `scrollbar.thumb(NONE).fill`, legacy style: white at 0.30, which over the translucent track
    // #c9c9c913 gives the #f7f7f75a read (measured, measured/macos-rows.md MAC-60.45, MAC-CTL-10.4)
    scrollbar_thumb_legacy: srgb8(0xffff_ff4d),
    // `scrollbar.thumb` HOVER and PRESSED fill, legacy style, hovered and held alike: white
    // at 0.50, which over the track gives the #fbfbfb89 read (derived, os-probe run 45252258079,
    // macOS 15, Reduce Transparency off, `*.hovered.scroller_knob_legacy`,
    // `*.pressed.scroller_knob_legacy` `fill`)
    scrollbar_thumb_legacy_active: srgb8(0xffff_ff80),
    // `scrollbar.thumb.fill`, overlay style: white at 0.50, which over the hovered track gives the
    // #f8f8f893 read, hovered and held alike (measured, measured/macos-rows.md MAC-60.45,
    // MAC-34.5); at rest, over no track, 0.50 too (MAC-CTL-10.1)
    scrollbar_thumb_overlay: srgb8(0xffff_ff80),
    scrollbar_thumb_overlay_active: None,
    // `scrollbar.thumb.shadows`: black at 0.18 in both styles (measured, measured/macos-rows.md
    // MAC-60.45, MAC-66.15)
    scrollbar_thumb_lines: [Some(srgb8(0x0000_002e)); 2],
    // `scrollbar.track_color`: platform-facts.md (§2.8): transparent in overlay mode
    scrollbar_track: srgb8(0x0000_0000),
    // `scrollbar.track(HOVER_WITHIN)` fill, and stroke, legacy and overlay style, whose column at
    // the view's edge is as the track (measured, measured/macos-rows.md MAC-60.47)
    scrollbar_track_overlay_active: srgb8(0xc9c9_c926),
    scrollbar_track_legacy_lines: Some([srgb8(0xdbdb_db2b), srgb8(0xc5c5_c516)]),
    scrollbar_track_overlay_lines: Some([srgb8(0xe6e6_e633), srgb8(0xc9c9_c926)]),
    // `scrollbar.track` fill, legacy style: measured/macos-rows.md MAC-CTL-10.4:
    // #c9c9c913, the translucent track round the knob
    // (measured, os-probe run 45252258079, macOS 15, Reduce Transparency off,
    // `*.normal.scroller_knob_legacy` `common`, the commonest colour after the knob's)
    scrollbar_track_legacy: srgb8(0xc9c9_c913),
    // `tooltip.panel.fill`: #383838, opaque, Reduce Transparency on, as the menu, the dialog and
    // the popover are stated: the translucent fill with it off (#292929 at alpha 0.82) shows its
    // blurred backdrop, which the model does not say (measured, measured/macos-rows.md MAC-52.1,
    // MAC-31.1)
    tooltip_background: srgb8(0x3838_38ff),
    // `tooltip.text.color`: #ffffffe5, as in light (measured, measured/macos-rows.md MAC-64.15)
    tooltip_foreground: Some(srgb8(0xffff_ffe5)),
    // `window.title_bar_background`: platform-facts.md (§2.2): a key window's title bar with Reduce
    // Transparency on, measured on macOS 14 and 15, which agree (os-probe run 40320895749,
    // os-probe-macos-14/probe.toml)
    title_bar_background: srgb8(0x2626_26ff),
    // `window.inactive_title_bar_background`: platform-facts.md (§2.2): the title bar of a window
    // that is not key while another window of the application is, measured on macOS 14 and 15,
    // which agree (os-probe run 40324458365, os-probe-macos-14/not-key/probe.toml)
    title_bar_inactive_background: Some(srgb8(0x1414_14ff)),
    // `window.title_bar.stroke`, its lower side: with Reduce Transparency on (measured,
    // measured/macos-rows.md MAC-60.12)
    title_bar_line: srgb8(0x0000_00ff),
    // `slider.track_color`: platform-facts.md (§2.9): white at alpha 26/255 (measured, os-probe run
    // 40348854007, renders/darkAqua/slider-regular@2x.png; a key window draws #3e3e3e over
    // #282828, os-probe-macos-14/probe.toml), not muted_color; over background_color #474747
    slider_track: srgb8(0xffff_ff1a),
    // `slider.tick.fill` (measured, measured/macos-rows.md MAC-60.16)
    slider_tick: srgb8(0xffff_ff33),
    // `slider.thumb_color`: platform-facts.md (§2.9): the knob is white at alpha 128/255
    // (measured, renders/darkAqua/slider-regular@2x.png); over background_color #999999
    slider_thumb: Some(srgb8(0xffff_ff80)),
    // `slider.thumb` PRESSED fill: white at alpha 158/255, at rest 128/255 (measured, os-probe
    // runs 45198750893 and 45208260830, macOS 15, `*.pressed.slider_knob` `fill`)
    slider_thumb_pressed: Some(srgb8(0xffff_ff9e)),
    // `slider.disabled_fill_color`: soft_option interactive state colors (platform-facts.md
    // section 2.9 macOS) platform-facts.md (§2.9): no value fill when disabled, the bar white at
    // alpha 13/255 on both sides of the knob (measured, os-probe run 40348854007,
    // renders/darkAqua/slider-regular-disabled@2x.png), the groove's own
    slider_disabled_fill: layer_above(srgb8(0xffff_ff0d), srgb8(0xffff_ff0d)),
    // `slider.disabled_track_color`: platform-facts.md (§2.9): white at alpha 13/255 (measured, the
    // same render); over background_color #3c3c3c
    slider_disabled_track: Some(srgb8(0xffff_ff0d)),
    // `slider.disabled_thumb_color`: platform-facts.md (§2.9): white at alpha 32/255 (measured, the
    // same render); over background_color #4c4c4c
    slider_disabled_thumb: Some(srgb8(0xffff_ff20)),
    // `spinner.fill_color`: platform-facts.md (§2.23): white fins at a graded alpha, the leading
    // one 82/255 (measured in the probe's renders/darkAqua/progress_spinning-regular@2x.png); over
    // the window background #747474
    spinner: srgb8(0xffff_ff52),
    // `menu.hover_text_color`: platform-facts.md: selectedMenuItemTextColor, probe
    menu_hover_foreground: srgb8(0xffff_ffff),
    menu_hover: None,
    menu_quiet_foreground: None,
    // `menu.item(HOVER).fill`: #0059d1, Reduce Transparency on, on the default accent (measured,
    // measured/macos-rows.md MAC-60.5)
    menu_row: Some(srgb8(0x0059_d1ff)),
    // `tab.tab.fill`: an unselected tab at rest, white at alpha 13/255 (measured, os-probe run
    // 45252258079, macOS 15, Reduce Transparency off, `*.normal.tab` `fill`)
    tab_fill: srgb8(0xffff_ff0d),
    // `tab.tab` PRESSED fill: measured/macos-rows.md MAC-60.2:
    // an unselected tab pressed, white at alpha 100/255 (measured,
    // os-probe run 45198750893, macOS 15, `*.pressed.tab` `fill`)
    tab_pressed: srgb8(0xffff_ff64),
    tab_selected: None,
    // `tab.active_background`, `tab.label` SELECTED: platform-facts.md (§2.11): the selected tab
    // white at alpha
    // 73/255, lettered in labelColor, white at alpha 216/255, drawn as 217 (measured, os-probe run
    // 45252258079, macOS 15, Reduce Transparency off, `darkAqua.normal.tab_One` `fill`, `label`)
    tab_selected_off_accent: Some((srgb8(0xffff_ff49), srgb8(0xffff_ffd8))),
    tab_selected_edge: None,
    tab_selected_shadow: None,
    // `sidebar.background_color`: platform-facts.md (§2.12): the sidebar material, which blends
    // what lies behind the window (#424242 over the runners' black desktop, os-probe run
    // 45252258079, macOS 15, Reduce Transparency off, `*.normal.source_list_row` `fill`), stated
    // in its opaque rendering with Reduce Transparency on, #383838 (measured, os-probe run
    // 40320895749); its label over that rendering #ebebeb (measured, os-probe run 45231684209,
    // macOS 15, Reduce Transparency on, `darkAqua.normal.source_list_row` `fill` #383838,
    // `label`, `ink`)
    sidebar_background: srgb8(0x3838_38ff),
    sidebar_foreground: srgb8(0xebeb_ebff),
    // `sidebar.item` SELECTED and PRESSED fill: measured/macos-rows.md MAC-61.8, MAC-60.3:
    // #0059d1, on the default accent, over the material's Reduce
    // Transparency rendering, as the sidebar's fill (measured, os-probe run 45231684209, macOS 15,
    // Reduce Transparency on, `darkAqua.pressed.source_list_row` `fill`)
    sidebar_selected: Some(srgb8(0x0059_d1ff)),
    // `sidebar.item`, `item_label`, `item_icon`, `section_header` (measured,
    // measured/macos-rows.md MAC-61.8, MAC-61.10)
    source_list: SourceList {
        unfocused: Some(srgb8(0x5151_51ff)),
        unfocused_label: Some(SourceInk::Own(srgb8(0xeeee_eeff))),
        icon: Some(SourceInk::OfAccent(srgb8(0x1a94_ffff))),
        unfocused_icon: Some(SourceInk::OfAccent(srgb8(0x27a1_ffff))),
        heading: Some(srgb8(0x7979_79ff)),
    },
    // `switch.unchecked_background`: platform-facts.md (§2.21): white at alpha 26/255 (measured,
    // renders/darkAqua/switch-regular-off@2x.png); over background_color #474747
    switch_unchecked: srgb8(0xffff_ff1a),
    // `switch.thumb_background`: platform-facts.md (§2.21): white at alpha 191/255 (measured), off
    // and on, with no track under it: over the window's #323232 #cccccc, opaque (derived,
    // measured/macos-rows.md MAC-60.30)
    switch_thumb: srgb8(0xcccc_ccff),
    // `switch.thumb(PRESSED).fill`: white at alpha 222/255 (measured), over the window's #323232
    // #e4e4e4 (derived, measured/macos-rows.md MAC-60.30)
    switch_pressed_thumb: Some(srgb8(0xe4e4_e4ff)),
    // `switch.track` PRESSED fill: the off track pressed, white at alpha 41/255, at rest 26/255
    // (measured, os-probe run 45208260830, macOS 15, `*.pressed.switch_off` `common`)
    switch_pressed_unchecked: srgb8(0xffff_ff29),
    // `switch.disabled_unchecked_background`: platform-facts.md (§2.21): white at alpha 7/255
    // (measured, os-probe run 40348854007, renders/darkAqua/switch-regular-disabled-off@2x.png);
    // over background_color #383838
    switch_disabled_unchecked: srgb8(0xffff_ff07),
    // `switch.disabled_thumb_color`: platform-facts.md (§2.21): white at alpha 64/255 (measured,
    // the same render), with no track under it: over the window's #323232 #656565, opaque (derived,
    // measured/macos-rows.md MAC-60.30)
    switch_disabled_thumb: Some(srgb8(0x6565_65ff)),
    // `combo_box.background_color`: platform-facts.md (§2.24): controlColor, probe; over the window
    // background #656565
    combo_background: srgb8(0xffff_ff3f),
    // `combo_box.font.color`: platform-facts.md (§2.24): controlTextColor, probe; over the fill
    // #e7e7e7
    combo_foreground: srgb8(0xffff_ffd8),
    // `combo_box.field` PRESSED fill: white at alpha 92/255, at rest 64/255, read on the
    // highlighted cell (measured, os-probe run 45208260830, macOS 15, `*.highlighted.popup`
    // `fill`)
    combo_pressed: srgb8(0xffff_ff5c),
    // `combo_box.field(DISABLED).fill`: white at alpha 32/255 (measured, measured/macos.md A26,
    // measured/macos-rows.md MAC-CTL-3.1)
    combo_disabled: srgb8(0xffff_ff20),
    // `combo_box.edit_arrow_button(PRESSED).fill`, `combo_box.edit_chevron(PRESSED).color`
    // (measured, measured/macos-rows.md MAC-61.4)
    combo_edit_held: Some(HeldSquare {
        fill: [srgb8(0x24a0_f3ff), srgb8(0x2094_e6ff)],
        arrow: Some(srgb8(0xdef0_fcff)),
    }),
    calendar: DARK_CALENDAR,
    // `segmented_control.segment(SELECTED).fill`, `(SELECTED|PRESSED)`: a translucent white,
    // #e3e3e35a, pressed #fdfdfd65, with the track's #ffffff0d under it, under every accent
    // (measured, MAC-50.4; fits-accents.md, 2.3; macos.md 107); over the window's #323232 the two
    // give #707070, where os-probe run 40320895749 read #666666 on macOS 14
    segmented_active: Some((
        layer_above(srgb8(0xe3e3_e35a), srgb8(0xffff_ff0d)),
        layer_above(srgb8(0xfdfd_fd65), srgb8(0xffff_ff0d)),
    )),
    // `segmented_control.active_text_color`: platform-facts.md (§2.25): labelColor (probe); a key
    // window's selected label measures within one level of it over the segment on macOS 14 and 15
    // (os-probe run 40320895749, os-probe-macos-14/renders/key_window/darkAqua.png)
    segmented_active_foreground: Some(srgb8(0xffff_ffd8)),
    // `segmented_control.segment(PRESSED).fill`: an unselected segment pressed, white at alpha
    // 100/255 with the track's 13/255 under it (measured, measured/macos-rows.md MAC-51.2)
    segment_pressed: layer_above(srgb8(0xffff_ff64), srgb8(0xffff_ff0d)),
    // `expander.arrow.color`: a DisclosureGroup's chevron, #ffffff, pressed alike (measured,
    // macos.md 15, 17)
    expander_arrow: srgb8(0xffff_ffff),
    expander_arrow_pressed: None,
    // `splitter.grip.fill`: white at alpha 26/255 (measured, macos.md 77, E27)
    splitter_grip: srgb8(0xffff_ff1a),
    // `toolbar.button_label.color`: #b4b4b4, hovered alike; pressed #eeeeee; opaque over the
    // opaque title bar (measured, os-probe run 45252258079, macOS 15, Reduce Transparency off,
    // `*.normal.toolbar_button`, `*.hovered.toolbar_button`, `*.pressed.toolbar_button` `label`)
    toolbar_label: srgb8(0xb4b4_b4ff),
    // `toolbar.button_label(HOVER)`: as at rest, and translucent and unchanged over the probe's
    // backdrops (run 45231684209's toolbar sheet, `*.normal.toolbar_button`,
    // `*.hovered.toolbar_button` `label`)
    toolbar_label_hover: None,
    toolbar_label_pressed: srgb8(0xeeee_eeff),
    // `toolbar.button` HOVER and PRESSED fill: measured/macos-rows.md MAC-34.1:
    // #414141 hovered, #4e4e4e
    // pressed, over the title bar's #343434, opaque over the opaque title bar (measured, os-probe
    // run 45252258079, macOS 15, Reduce Transparency off, `darkAqua.hovered.toolbar_button`,
    // `darkAqua.pressed.toolbar_button`, `darkAqua.normal.toolbar_button` `fill`)
    toolbar_button_hover: srgb8(0x4141_41ff),
    toolbar_button_pressed: srgb8(0x4e4e_4eff),
    toolbar_button_pressed_still: None,
    toolbar_button_held: None,
    // `toolbar.button.fill`, `(DISABLED)`: none, the title bar inside the rest ring, disabled
    // alike, the image-only button with no ring (measured, os-probe run 45634379188, macOS 15,
    // toolbar states sheet, `toolbar_bezel_fitted-toolbar_states_sheet.toml`,
    // `darkAqua.normal.toolbar_button`, `darkAqua.normal.toolbar_image` `fill` "none (the title
    // bar)"; `darkAqua.normal.toolbar_button_disabled` `fill`, `edge_*`); the 1 px rest ring is not
    // stated
    toolbar_button_rest: None,
    toolbar_button_edge: None,
    // `toolbar.button.stroke` with the shapes of toolbar buttons shown: #414141 over #343434
    // (measured, measured/macos-rows.md MAC-54.2)
    toolbar_button_shape: Some(srgb8(0x4141_41ff)),
    // `toolbar.button_label` DISABLED: #585858, opaque (measured, the same run's
    // `controls-toolbar_states_sheet.toml`, `darkAqua.normal.toolbar_button_disabled` `label`)
    toolbar_label_disabled: srgb8(0x5858_58ff),
    // `toolbar.button` CHECKED fill, at rest, HOVER and PRESSED: measured/macos-rows.md
    // MAC-CTL-14.1 at rest, the other two by the run alone: the toolbar-bezel
    // button as an on `NSButtonTypePushOnPushOff` toggle, #414141 at rest (the hover fill's
    // colour), #5a5a5a hovered, #676767 pressed, opaque over the opaque title bar (measured, the
    // same run's `controls-toolbar_states_sheet.toml`,
    // `darkAqua.{normal,hovered,pressed}.toolbar_toggle_on` `fill`); unchanged under the red
    // accent, so kept under any accent (os-probe run 45663039135, macOS 15,
    // `os-probe-macos-15-controls-accent/controls-toolbar_states_sheet.toml`, 48 of 48 entries
    // equal to the default accent's)
    toolbar_checked_off_accent: Some((srgb8(0x4141_41ff), srgb8(0x5a5a_5aff), srgb8(0x6767_67ff))),
    toolbar_checked_hover: None,
    // `toolbar.button_label` CHECKED, at rest, HOVER and PRESSED: #ececec at
    // rest, #efefef hovered, #f0f0f0 pressed (the same keys, `label`)
    toolbar_checked_label: (srgb8(0xecec_ecff), srgb8(0xefef_efff), srgb8(0xf0f0_f0ff)),
    // `toolbar.button_icon.color`, `(HOVER)`: the image-only button's glyph, #aeaeae at rest and
    // hovered, its pixel farthest from the fill (measured, the same run's
    // `controls-toolbar_states_sheet.toml`, `darkAqua.{normal,hovered}.toolbar_image` `ink`)
    toolbar_icon: (srgb8(0xaeae_aeff), srgb8(0xaeae_aeff)),
    // `toolbar.button_icon` CHECKED, at rest, HOVER and PRESSED: the glyph of
    // the image-only and the titled button as an on `NSButtonTypePushOnPushOff` toggle, #e3e3e3 at
    // rest, #e7e7e7 hovered, #e9e9e9 pressed, alike on both, not the checked label's colour;
    // unchanged under the red accent (measured, os-probe run 45663039135, macOS 15, toolbar states
    // sheet, `os-probe-macos-15-controls{,-accent}/controls-toolbar_states_sheet.toml`,
    // `darkAqua.{normal,hovered,pressed}.toolbar_{image_on,titled_image_on}` `icon`)
    toolbar_checked_icon: (srgb8(0xe3e3_e3ff), srgb8(0xe7e7_e7ff), srgb8(0xe9e9_e9ff)),
    // `toolbar.button_icon` DISABLED: #565656 on the image-only and the titled button, not
    // the disabled label's colour (measured, the same run's
    // `controls-toolbar_states_sheet.toml`,
    // `darkAqua.normal.toolbar_{image_disabled,titled_image_disabled}` `icon`)
    toolbar_icon_disabled: srgb8(0x5656_56ff),
    // `card.container.fill`: NSBox (primary, untitled), white at alpha 8/255 (measured, os-probe
    // run 45252258079, macOS 15, `*.normal.box` `fill`)
    card_fill: srgb8(0xffff_ff08),
    // `card.container.stroke`: NSBox (primary, untitled), white at alpha 38/255, 1 px (measured,
    // os-probe run 45198750893, macOS 15, `*.normal.box` `edge_*`)
    card_border: Some(srgb8(0xffff_ff26)),
    // `button.label.color`, the destructive button's: #f01e14, on the plain bezel (measured,
    // measured/macos.md R3, measured/macos-rows.md MAC-27.1)
    button_destructive_foreground: srgb8(0xf01e_14ff),
    button_destructive: None,
    // `input.field.stroke`: #a0a0a03b along the top, #e6e6e61e at the sides, #ffffff42 at the
    // bottom (measured, macos.md 104)
    input_edge: FieldEdge {
        top: srgb8(0xa0a0_a03b),
        side: srgb8(0xe6e6_e61e),
        bottom: srgb8(0xffff_ff42),
    },
    // `input.field(DISABLED).stroke`: #a1a1a11b along the top, #ededed0e at the sides, #ffffff1e at
    // the bottom (measured, measured/macos-rows.md MAC-CTL-4.1)
    input_disabled_edge: Some(FieldEdge {
        top: srgb8(0xa1a1_a11b),
        side: srgb8(0xeded_ed0e),
        bottom: srgb8(0xffff_ff1e),
    }),
    // `text_area.field.fill`: textBackgroundColor (measured/macos-rows.md TEXT-1.3)
    text_area_background: srgb8(0x1e1e_1eff),
    // `colors.find_highlight`: #ffff00 (measured, measured/macos-rows.md MAC-47.1)
    find_highlight: srgb8(0xffff_00ff),
    // `colors.spelling_error`: the dots' #dc7b7b (measured, measured/macos-rows.md MAC-32.1)
    spelling_error: srgb8(0xdc7b_7bff),
    // `list.header` stroke, `list.header_separator.fill`: #353535 and #3f3f3f (measured, macos.md
    // E18, measured/macos-rows.md MAC-CTL-11.1)
    list_header_line: srgb8(0x3535_35ff),
    list_header_line_above: None,
    list_header_separator: srgb8(0x3f3f_3fff),
    // `window.title.color` in a window that is not key: #656565 (measured, measured/macos-rows.md
    // MAC-66.21)
    title_inactive: Some(srgb8(0x6565_65ff)),
    // `window.caption_button` fill: close, minimize and zoom, then all three in a window that is
    // not key; their edges, barely darker than the fills, were not given (measured, macos.md E15,
    // measured/macos-rows.md F2W-2.3)
    caption_buttons: [
        (srgb8(0xff5f_57ff), None),
        (srgb8(0xfebc_2eff), None),
        (srgb8(0x28c8_40ff), None),
    ],
    caption_buttons_inactive: (srgb8(0x4848_48ff), None),
    // `window.caption_button(PRESSED).fill`: #fd7e75 and #fce44c, lighter (measured,
    // measured/macos-rows.md MAC-65.36)
    caption_held: Some([srgb8(0xfd7e_75ff), srgb8(0xfce4_4cff)]),
    // `window.caption_icon.color` (measured, measured/macos-rows.md MAC-65.36)
    caption_marks: [srgb8(0xa107_07ff), srgb8(0xb371_0cff), srgb8(0x0062_00ff)],
    // `progress_bar.track.fill`: white at alpha 26/255 (measured, macos.md 100,
    // measured/macos-rows.md MAC-CTL-9.1)
    progress_bar_track: srgb8(0xffff_ff1a),
    // `menu.panel.fill`: #323232, Reduce Transparency on (measured, macos.md E8,
    // measured/macos-rows.md MAC-23.5)
    menu_background: srgb8(0x3232_32ff),
    // `segmented_control.track`: white at alpha 13/255 in a line of #a0a0a03b along the top,
    // #e6e6e61e at the sides, #ffffff42 at the bottom (measured, macos.md 107, os-probe run
    // 45198750893, macOS 15, `darkAqua.normal.segment` `edge_top`, `edge_bottom`)
    segmented_track: srgb8(0xffff_ff0d),
    segmented_rim: Some(FieldEdge {
        top: srgb8(0xa0a0_a03b),
        side: srgb8(0xe6e6_e61e),
        bottom: srgb8(0xffff_ff42),
    }),
    // `segmented_control.separator.fill`: #36363634 with the track's #ffffff0d under it, the line
    // between two segments neither of which is selected; the one beside the selected segment is
    // #5a5a5a22 (measured, the same run, `darkAqua.normal.segment` `edge_right`, `edge_left`;
    // measured/macos-rows.md MAC-51.2)
    segment_separator: layer_above(srgb8(0x3636_3634), srgb8(0xffff_ff0d)),
    // `toolbar.button_icon(PRESSED).color`: #e5e5e5 (measured, macos.md 34, E24)
    toolbar_icon_pressed: Some(srgb8(0xe5e5_e5ff)),
    // `dialog.panel.fill`, `popover.panel.fill`: #2c2c2c and #373737, Reduce Transparency on
    // (measured, macos.md E9, measured/macos-rows.md MAC-26.1)
    dialog_background: srgb8(0x2c2c_2cff),
    popover_background: srgb8(0x3737_37ff),
    // `colors.scrim`: about #141414 at alpha 0.61, over a window with a sheet (measured, macos.md
    // E12, measured/macos-rows.md MAC-18.2)
    scrim: srgb8(0x1414_149c),
    // `tag.container.fill`: a token's (measured, measured/macos.md A17, measured/macos-rows.md
    // MAC-CTL-6.1)
    tag_fill: Some(srgb8(0x2491_ff56)),
    // `window.frame`, `dialog.panel`, `menu.panel`, `popover.panel`, `tooltip.panel` shadows: the
    // line round the panel, then its shadow (fitted, fits.md S9, S10, S12 to S14)
    window_shadow: panel_shadow(0.94, 0.7, 40.0, 18.0),
    window_inactive_shadow: panel_shadow(0.85, 0.45, 24.0, 8.0),
    // `window.frame.stroke`: the light rim, its top lighter than its sides and its bottom, with
    // Reduce Transparency on, as the fills are stated (measured, measured/macos-rows.md MAC-59.1)
    window_rim: PanelRim::Line(FieldEdge {
        top: srgb8(0x6363_63ff),
        side: srgb8(0x5353_53ff),
        bottom: srgb8(0x5353_53ff),
    }),
    window_inactive_rim: PanelRim::Line(FieldEdge {
        top: srgb8(0x5252_52ff),
        side: srgb8(0x4f4f_4fff),
        bottom: srgb8(0x4f4f_4fff),
    }),
    // `tooltip.panel.stroke`: the outer of the two lines inside its edge (measured,
    // measured/macos-rows.md MAC-52.1)
    tooltip_rim: PanelRim::Line(FieldEdge::all(srgb8(0x5656_56ff))),
    menu_rim: PanelRim::Unread,
    popover_rim: PanelRim::Unread,
    dialog_rim: PanelRim::Unread,
    // `menu.panel`, `popover.panel`, `tooltip.panel` shadows (fitted, fits.md S12, S13, S14)
    menu_shadow: panel_shadow(0.84, 0.31, 16.0, 4.0),
    popover_shadow: panel_shadow(0.85, 0.3, 16.0, 4.0),
    tooltip_shadow: panel_shadow(0.45, 0.25, 8.0, 2.0),
    // `button.body`, `combo_box.field` shadows (fitted, fits.md S21)
    button_shadow: Some([
        shadow_layer(1.0, 2.54, -2.48, -0.86),
        shadow_layer(1.0, 2.08, -2.56, 1.94),
    ]),
    // `checkbox.indicator`, `radio.indicator` shadows (fitted, fits.md S22)
    checkbox_shadow: Some([
        shadow_layer(0.26, 0.88, 0.16, 0.05),
        shadow_layer(0.1, 0.77, 0.04, 1.04),
    ]),
    // the dark segment's light line and shadow were not fitted (fits.md S23)
    segment_shadow: None,
    segment_shadow_unread: true,
    // `slider.thumb.shadows` (measured, measured/macos-rows.md MAC-60.43)
    slider_thumb_shadow: [
        shadow_layer(0.12, 0.69, 0.0, 1.05),
        shadow_layer(0.671, 0.63, 0.0, 0.0),
    ],
    // `switch.thumb.shadows` (measured, measured/macos-rows.md MAC-60.44)
    switch_thumb_shadow: Some(&MONTEREY_DARK_SWITCH_KNOB_SHADOW),
    dialog_shadow: None,
    contrast_outer_lines: None,
    popover_background_end: None,
    menu_separator: None,
    contrast_edges: ContrastEdges::NONE,
    tree_arrow: None,
    translucent: translucent::MONTEREY_DARK,
    // `list.drop_indicator` (measured, measured/macos-rows.md MAC-63.35)
    list_drop_line: true,
    tab_edge: None,
    // `sidebar.container.stroke`: #000000, as in light (measured, measured/macos-rows.md MAC-66.18)
    sidebar_line: Some(srgb8(0x0000_00ff)),
    sidebar_pressed: None,
    // `switch.on_mark.fill`, `switch.off_mark.stroke`: #ffffff and white at 0.33 (measured,
    // measured/macos-rows.md MAC-65.44)
    switch_on_mark: srgb8(0xffff_ffff),
    switch_off_mark: srgb8(0xffff_ff54),
    // `segmented_control.label(DISABLED).color`, the chosen segment's too (measured,
    // measured/macos-rows.md MAC-64.24)
    segment_disabled_label: srgb8(0xffff_ff40),
    toolbar_button_active_edges: None,
    toolbar_checked_edge: None,
    contrast_tooltip_line: None,
    control_disabled_text: None,
    placeholder_disabled: None,
};

/// `macos-tahoe`'s light scheme.
const TAHOE_LIGHT: SchemeColors = SchemeColors {
    // `defaults.background_color`: platform-facts.md: windowBackgroundColor, probe
    background: srgb8(0xffff_ffff),
    // `defaults.text_color`: platform-facts.md: labelColor, probe; over background_color #272727
    foreground: srgb8(0x0000_00d8),
    // `defaults.muted_color`: platform-facts.md: secondaryLabelColor, probe; over background_color
    // #808080
    muted: srgb8(0x0000_007f),
    // `defaults.border.color`: platform-facts.md (§2.1.3): separatorColor, probe; over
    // background_color #e6e6e6
    border: srgb8(0x0000_0019),
    // `defaults.surface_color`: platform-facts.md: controlBackgroundColor, probe
    surface: srgb8(0xffff_ffff),
    // `defaults.accent_color`: platform-facts.md (§2.1.3): controlAccentColor, probe (the same in
    // darkAqua)
    accent: srgb8(0x007a_ffff),
    // `defaults.accent_text_color`: platform-facts.md: alternateSelectedControlTextColor, probe
    accent_foreground: srgb8(0xffff_ffff),
    // `defaults.shadow_color`: platform-facts.md: NSShadow.shadowColor's default, black at 1/3
    // (85/255, the nearest 8-bit alpha)
    shadow: srgb8(0x0000_0055),
    // `defaults.link_color`: platform-facts.md: linkColor, probe
    link: srgb8(0x0068_daff),
    // `defaults.selection_background`: platform-facts.md (§2.1.3): selection_background,
    // selection_text_color, selection_inactive_background, selection_inactive_text_color,
    // text_selection_background and text_selection_color: selectedContentBackgroundColor,
    // alternateSelectedControlTextColor, unemphasizedSelectedContentBackgroundColor and labelColor
    // on it, selectedTextBackgroundColor and selectedTextColor, probe; labelColor's measured on
    // macOS 26 (os-probe run 41195846264)
    selection_background: srgb8(0x0064_e1ff),
    // `defaults.selection_text_color`: alternateSelectedControlTextColor (measured, os-probe run
    // 40969040283, macOS 26.6.2, probe.toml `macos.colors.aqua.alternateSelectedControlTextColor`;
    // `docs/facts/macos/roles.toml` on `v0.8.0-rc1` at `78ee0efd`, `role.selection.foreground`
    // scheme:light)
    selection_foreground: srgb8(0xffff_ffff),
    // `defaults.selection_inactive_background`: platform-facts.md (§2.1.3),
    // unemphasizedSelectedContentBackgroundColor, the drawn row measured on macOS 15 and 26
    selection_inactive_background: srgb8(0xdcdc_dcff),
    // `defaults.selection_inactive_text_color`: platform-facts.md (§2.1.3), labelColor, the
    // unemphasized row's label measured on macOS 15 and 26
    selection_inactive_foreground: srgb8(0x0000_00d8),
    // `defaults.text_selection_background`: selectedTextBackgroundColor, which AppKit's
    // NSColor.h:233 in Xcode 26.6's macOS SDK (`xcode@26.6`) declares and
    // `role.global.selection_text_background` takes (measured, os-probe run 40969040283, macOS
    // 26.6.2, probe.toml `macos.colors.aqua.selectedTextBackgroundColor`;
    // `docs/facts/macos/roles.toml` on `v0.8.0-rc1` at `78ee0efd`, `input.highlight` scheme:light)
    text_selection_background: srgb8(0xb3d7_ffff),
    // `defaults.text_selection_color`: selectedTextColor (measured, os-probe run 40969040283, macOS
    // 26.6.2, probe.toml `macos.colors.aqua.selectedTextColor`; `docs/facts/macos/roles.toml` on
    // `v0.8.0-rc1` at `78ee0efd`, `role.global.selection_text_foreground` scheme:light)
    text_selection_foreground: srgb8(0x0000_00ff),
    // `text_selection.unfocused_background` and `unfocused_foreground`: the named system colours
    // unemphasizedSelectedTextBackgroundColor and unemphasizedSelectedTextColor, probe (os-probe
    // run 41195846264, macOS 26, `[macos.colors.aqua]`; 0.7.2 states neither)
    text_selection_inactive_background: srgb8(0xdcdc_dcff),
    text_selection_inactive_foreground: srgb8(0x0000_00ff),
    // `defaults.disabled_text_color`: platform-facts.md: disabledControlTextColor, probe; over
    // background_color #c0c0c0
    disabled_text: srgb8(0x0000_003f),
    // `defaults.focus_ring_color`: platform-facts.md (§2.1.5): keyboardFocusIndicatorColor, probe;
    // over background_color #80b3fa
    focus_ring: srgb8(0x0067_f47f),
    // `defaults.danger_color`: platform-facts.md (§2.1.4): systemRedColor, systemOrangeColor,
    // systemGreenColor and systemBlueColor, probe; the text on the fill is stated by no source
    // (measured/macos.md R3)
    error: srgb8(0xff38_3cff),
    // `defaults.warning_color`: systemOrangeColor (measured, os-probe run 40969040283, macOS
    // 26.6.2, probe.toml `macos.colors.aqua.systemOrangeColor`; `docs/facts/macos/roles.toml` on
    // `v0.8.0-rc1` at `78ee0efd`, `role.@system_orange` scheme:light)
    warning: srgb8(0xff8d_28ff),
    // `defaults.success_color`: systemGreenColor (measured, os-probe run 40969040283, macOS 26.6.2,
    // probe.toml `macos.colors.aqua.systemGreenColor`; `docs/facts/macos/roles.toml` on
    // `v0.8.0-rc1` at `78ee0efd`, `role.@system_green` scheme:light)
    success: srgb8(0x34c7_59ff),
    // `defaults.info_color`: systemBlueColor (measured, os-probe run 40969040283, macOS 26.6.2,
    // probe.toml `macos.colors.aqua.systemBlueColor`; `docs/facts/macos/roles.toml` on `v0.8.0-rc1`
    // at `78ee0efd`, `role.@system_blue` scheme:light)
    info: srgb8(0x0088_ffff),
    // `button.background_color`: platform-facts.md (§2.3): drawn in secondarySystemFillColor's
    // value (measured; probe); over background_color #ebebeb
    button_background: srgb8(0x0000_0014),
    // `button.active_background`: platform-facts.md (§2.3); `docs/facts/macos/button.toml` on
    // `v0.8.0-rc1` at `78ee0efd`, `button.body.fill` states [pressed] (measured, os-probe run
    // 41006842699, macOS 26, layers-key-push.toml `key.push.aqua.pressed.regular-plain.fill`)
    button_pressed: Some(srgb8(0x0000_002a)),
    // `button.disabled_background`: platform-facts.md (§2.3): the bezel at half its alpha, black at
    // 10/255 (measured, os-probe run 40348854007, renders/aqua/push_button-regular-disabled@2x.png,
    // not key); over background_color #f5f5f5
    button_disabled: srgb8(0x0000_000a),
    // `button.font.color`: platform-facts.md (§2.3): controlTextColor, probe; over the button's
    // fill #242424
    button_foreground: srgb8(0x0000_00d8),
    // `button.active_text_color`: as at rest: `docs/facts/macos/button.toml` on `v0.8.0-rc1` at
    // `78ee0efd` states one `button.label.text.fill` per scheme for every state but the disabled
    // and default ones (the pressed capture reads #000000d7; os-probe run 41006842699, macOS 26)
    button_pressed_foreground: None,
    // `button.label` CHECKED and DISABLED: #ffffff20 (measured, os-probe run 41006842699, macOS
    // 26.6.2, `os-probe-macos-26/layers-key-push.toml`, `key.push.aqua.disabled.*-toggle_on.label`;
    // under the red accent too, `tiebreak-derivations.toml`,
    // `derivation.checked_disabled_label_light_*`)
    button_checked_disabled_foreground: Some(srgb8(0xffff_ff20)),
    // `button.label` `variant=Flat`: measured/macos-rows.md MAC-60.1:
    // the borderless button's labels: #00000080 at rest, labelColor pressed, its #000000d8 drawn as
    // #000000d9, #00000040 disabled (measured, os-probe run 41006842699, `os-probe-macos-26/layers-key-styles_b.toml`,
    // `key.styles_b.aqua.{normal,pressed,disabled}.*-flat.label`; `docs/facts/macos/button.toml`
    // on `v0.8.0-rc1` at `78ee0efd`, `button.label.text.fill` preset:macos-tahoe scheme:light
    // variants [flat], row MAC-B01)
    button_flat_foreground: Some((
        srgb8(0x0000_0080),
        srgb8(0x0000_00d8),
        Some(srgb8(0x0000_0040)),
    )),
    // `checkbox.unchecked_background`: platform-facts.md (§2.5): macOS 26: the unchecked box is one
    // fill from its top, the stop 0, systemFillColor's value #00000019 (measured,
    // renders/aqua/checkbox-regular-off@2x.png; probe); the probe's window is never ordered front,
    // so this is the box of a window that is not key
    checkbox_unchecked: [srgb8(0x0000_0019); 2],
    // `checkbox.unchecked_border_color`: platform-facts.md (§2.5): macOS 26: none (measured), no
    // edge pixel differs from the fill; the same caveat
    checkbox_unchecked_border: FieldEdge::NONE,
    // `checkbox.indicator(PRESSED).stroke`: as at rest: every pressed edge pixel is the fill
    // (measured, os-probe run 45198750893, macOS 26, `*.pressed.checkbox_*` `edge_*`)
    checkbox_pressed_border: None,
    // `radio.indicator(PRESSED).stroke`: as at rest: every pressed edge pixel is the fill
    // (measured, os-probe run 45345116763, macOS 26, `*.pressed.radio_*` `fill`, `edge_*`)
    radio_pressed_border: None,
    // `checkbox.indicator` PRESSED fill: black at alpha 48/255, at rest 25/255 (measured, os-probe
    // run 45198750893, macOS 26, `*.pressed.checkbox_off` `fill`)
    checkbox_pressed: srgb8(0x0000_0030),
    // `checkbox.indicator`, `radio.indicator` DISABLED fill: measured/macos-rows.md MAC-CTL-2.3:
    // black at alpha 13/255, the box's and the circle's
    // (measured, os-probe run 45345116763, macOS 26, `*.normal.checkbox_disabled_off`,
    // `*.normal.radio_disabled_off` `fill`)
    checkbox_disabled: srgb8(0x0000_000d),
    // `checkbox.indicator(DISABLED).stroke`: none: every edge pixel is the fill, checked or not
    // (measured, the same run, `*.normal.{checkbox,radio}_disabled_{off,on}` `edge_*`)
    checkbox_disabled_border: FieldEdge::NONE,
    checkbox_checked_disabled: None,
    // `checkbox.checkmark`, `radio.dot` DISABLED and CHECKED: measured/macos-rows.md MAC-CTL-2.4:
    // #fefefe80
    // (measured, the same run, `*.normal.checkbox_disabled_on`, `*.normal.radio_disabled_on`
    // `label`)
    checkbox_disabled_mark: Some(srgb8(0xfefe_fe80)),
    on_accent: None,
    on_accent_pressed: None,
    // `input.background_color`: platform-facts.md (§2.4): textBackgroundColor, probe
    input_background: srgb8(0xffff_ffff),
    // `input.caret_color`: platform-facts.md (§2.4): textInsertionPointColor, probe
    caret: srgb8(0x007a_ffff),
    // `input.field(DISABLED).fill`: white at alpha 128/255 (measured, macos.md E5,
    // measured/macos.md R13,
    // measured/macos-rows.md MAC-CTL-4.3)
    input_disabled: Some(srgb8(0xffff_ff80)),
    // `input.font.color`: platform-facts.md (§2.4): textColor, probe
    input_foreground: srgb8(0x0000_00ff),
    // `input.placeholder_color`: platform-facts.md: placeholderTextColor, probe; over the field's
    // background_color #808080
    placeholder: srgb8(0x0000_007f),
    // `list.alternate_row_background`: platform-facts.md (§2.15):
    // alternatingContentBackgroundColors[1], probe
    list_alternate: srgb8(0xf4f5_f5ff),
    // `list.background_color`: platform-facts.md (§2.15): controlBackgroundColor, probe,
    // alternatingContentBackgroundColors[0]
    list_background: srgb8(0xffff_ffff),
    // `list.grid_color`: #00000019, what a shown grid line draws (gridColor itself is #e6e6e6),
    // on macOS 15 and 26 (measured, macos.md E3, measured/macos-rows.md MAC-CTL-11.2)
    list_grid: srgb8(0x0000_0019),
    // `list.header_background`: platform-facts.md (§2.15): the table's own fill in a key window,
    // measured on macOS 26 and xcode-27's macOS 27, which agree (os-probe run 40320895749,
    // os-probe-macos-26/probe.toml)
    list_header_background: srgb8(0xffff_ffff),
    // `list.header_font.color`: platform-facts.md (§2.15): headerTextColor, probe
    list_header_foreground: srgb8(0x0000_00d8),
    // `scrollbar.thumb.fill`, legacy and overlay style, the same picture (measured,
    // measured/macos-rows.md MAC-60.46): black at 0.50, which over the translucent track #0000000c
    // gives the #00000085 read (derived, MAC-34.5, MAC-CTL-10.5), and is what shows at rest, over
    // no track (MAC-CTL-10.1). Hovered and held as at rest (measured, os-probe run 45252258079,
    // macOS 26, Reduce Transparency off: `*.hovered.scroller_knob_legacy`,
    // `*.pressed.scroller_knob_legacy` differ from the rest capture in 0 pixels, the press tracked)
    scrollbar_thumb_legacy: srgb8(0x0000_007f),
    scrollbar_thumb_legacy_active: srgb8(0x0000_007f),
    scrollbar_thumb_overlay: srgb8(0x0000_007f),
    scrollbar_thumb_overlay_active: None,
    // `scrollbar.thumb.shadows`, `scrollbar.track.stroke`: no line (measured,
    // measured/macos-rows.md MAC-60.46, MAC-60.47)
    scrollbar_thumb_lines: [None; 2],
    scrollbar_track_legacy_lines: None,
    scrollbar_track_overlay_lines: None,
    // `scrollbar.track_color`: no macOS 26 source (platform-facts.md): macos-monterey's value, the
    // overlay mode's transparent track; the inherited window background would be the wrong kind
    scrollbar_track: srgb8(0x0000_0000),
    // `scrollbar.track(HOVER_WITHIN).fill`: the legacy track's (measured, measured/macos-rows.md
    // MAC-CTL-10.5, MAC-60.47, MAC-60.52)
    scrollbar_track_overlay_active: srgb8(0x0000_000c),
    // `scrollbar.track` fill, legacy style: measured/macos-rows.md MAC-CTL-10.5:
    // #0000000c, the translucent track round the knob
    // (measured, os-probe run 45252258079, macOS 26, Reduce Transparency off,
    // `*.normal.scroller_knob_legacy` `common`, the commonest colour after the knob's)
    scrollbar_track_legacy: srgb8(0x0000_000c),
    // `tooltip.panel.fill`: #f6f6f6, opaque, Reduce Transparency on, as the menu, the dialog and
    // the popover are stated: the translucent fill with it off (#e0e0e0 at alpha 0.90) shows its
    // blurred backdrop, which the model does not say (measured, measured/macos-rows.md MAC-52.1,
    // MAC-31.1)
    tooltip_background: srgb8(0xf6f6_f6ff),
    // `tooltip.text.color`: #000000b2, read on letters that cover their pixels whole (measured,
    // measured/macos-rows.md MAC-62.1)
    tooltip_foreground: Some(srgb8(0x0000_00b2)),
    // `window.title_bar_background`: platform-facts.md (§2.2): a key window's title bar with Reduce
    // Transparency on, measured on macOS 26 and xcode-27's macOS 27, which agree (os-probe run
    // 40320895749, os-probe-macos-26/probe.toml)
    title_bar_background: srgb8(0xffff_ffff),
    title_bar_inactive_background: None,
    // `window.title_bar.stroke`, its lower side (measured, measured/macos-rows.md F2W-4.4,
    // MAC-60.12)
    title_bar_line: srgb8(0xe6e6_e6ff),
    // `slider.track_color`: platform-facts.md (§2.9): systemFillColor's value (probe), black at
    // alpha 25/255 (measured, os-probe run 40348854007, renders/aqua/slider-regular@2x.png; a key
    // window draws #e4e4e4 over #ffffff, os-probe-macos-26/probe.toml), not muted_color; over
    // background_color #e6e6e6
    slider_track: srgb8(0x0000_0019),
    // `slider.tick.fill` (measured, measured/macos-rows.md MAC-60.16)
    slider_tick: srgb8(0x0000_0042),
    slider_thumb: None,
    // `slider.thumb(PRESSED).fill`: as at rest (measured, os-probe run 45217592058, macOS 26,
    // `*.pressed.slider_knob` `fill`)
    slider_thumb_pressed: None,
    // `slider.disabled_fill_color`: platform-facts.md (§2.9): no accent when disabled, the bar left
    // of the knob a grey darker than the track: #dfdfdf over the window's #ffffff in a key window
    // (os-probe run 40348854007, os-probe-macos-26/probe.toml), black at alpha 32/255 with the
    // groove's 25/255 under it
    slider_disabled_fill: layer_above(srgb8(0x0000_0020), srgb8(0x0000_0019)),
    slider_disabled_track: None,
    slider_disabled_thumb: None,
    // `spinner.fill_color`: platform-facts.md (§2.23): black fins at a graded alpha, the leading
    // one 82/255 (the render equals macOS 14.8.9's byte for byte); over the window background
    // #adadad
    spinner: srgb8(0x0000_0052),
    // `menu.hover_text_color`: platform-facts.md: selectedMenuItemTextColor, probe
    menu_hover_foreground: srgb8(0xffff_ffff),
    menu_hover: None,
    menu_quiet_foreground: None,
    // `menu.item(HOVER).fill`: #0064e1, Reduce Transparency on, on the default accent (measured,
    // measured/macos-rows.md MAC-58.16)
    menu_row: Some(srgb8(0x0064_e1ff)),
    // `tab.tab.fill`: an unselected tab at rest, black at alpha 19/255 (measured, os-probe run
    // 45252258079, macOS 26, Reduce Transparency off, `*.normal.tab` `fill`)
    tab_fill: srgb8(0x0000_0013),
    // `tab.tab` PRESSED fill: measured/macos-rows.md MAC-60.2:
    // an unselected tab pressed, black at alpha 63/255 (measured, os-probe
    // run 45198750893, macOS 26, `*.pressed.tab` `fill`)
    tab_pressed: srgb8(0x0000_003f),
    // `tab.active_background`: platform-facts.md (§2.11): measured/macos-rows.md MAC-57.9:
    // #0077f9, on the default accent, lettered white (measured, os-probe
    // run 45252258079, macOS 26, Reduce Transparency off, `aqua.normal.tab_One` `fill`, `label`)
    tab_selected: Some(srgb8(0x0077_f9ff)),
    tab_selected_off_accent: None,
    tab_selected_edge: None,
    tab_selected_shadow: None,
    // `sidebar.background_color`: platform-facts.md (§2.12): the sidebar material, which blends
    // what lies behind the window (#dddddd over the runners' black desktop, os-probe run
    // 45252258079, macOS 26, Reduce Transparency off, `*.normal.source_list_row` `fill`), stated
    // in its opaque rendering with Reduce Transparency on, #f6f6f6 (measured, os-probe run
    // 40320895749, macOS 26); its label over that rendering #000000 (measured, os-probe run
    // 45231684209, macOS 26, Reduce Transparency on, `aqua.normal.source_list_row` `fill`
    // #f6f6f6, `label`, `ink`)
    sidebar_background: srgb8(0xf6f6_f6ff),
    sidebar_foreground: srgb8(0x0000_00ff),
    // `sidebar.item` SELECTED and PRESSED fill: measured/macos-rows.md MAC-61.8, MAC-60.3:
    // #0076fb, on the default accent, over the material's Reduce
    // Transparency rendering, as the sidebar's fill (measured, os-probe run 45231684209, macOS 26,
    // Reduce Transparency on, `aqua.pressed.source_list_row` `fill`)
    sidebar_selected: Some(srgb8(0x0076_fbff)),
    // `sidebar.item`, `item_label`, `item_icon`, `section_header` (measured,
    // measured/macos-rows.md MAC-61.8, MAC-61.10)
    source_list: SourceList {
        unfocused: Some(srgb8(0xecec_ecff)),
        unfocused_label: Some(SourceInk::OfAccent(srgb8(0x0070_f5ff))),
        icon: Some(SourceInk::Own(srgb8(0x1919_19ff))),
        unfocused_icon: Some(SourceInk::OfAccent(srgb8(0x0066_ebff))),
        heading: Some(srgb8(0x7777_77ff)),
    },
    // `switch.unchecked_background`: platform-facts.md (§2.21): black at alpha 25/255 (measured),
    // systemFillColor's value (probe); over background_color #e6e6e6
    switch_unchecked: srgb8(0x0000_0019),
    // `switch.thumb_background`: platform-facts.md (§2.21): white (measured)
    switch_thumb: srgb8(0xffff_ffff),
    switch_pressed_thumb: None,
    // `switch.track` PRESSED fill: the off track pressed, black at alpha 50/255, at rest 26/255
    // (measured, os-probe run 45217592058, macOS 26, `*.pressed.switch_off` `common`; a near tie
    // with alpha 49/255)
    switch_pressed_unchecked: srgb8(0x0000_0032),
    // `switch.disabled_unchecked_background`: platform-facts.md (§2.21): black at alpha 13/255
    // (measured, os-probe run 40348854007, renders/aqua/switch-regular-disabled-off@2x.png); over
    // background_color #f2f2f2
    switch_disabled_unchecked: srgb8(0x0000_000d),
    switch_disabled_thumb: None,
    // `combo_box.background_color`: platform-facts.md (§2.24): drawn in secondarySystemFillColor's
    // value (measured; probe); over background_color #ebebeb
    combo_background: srgb8(0x0000_0014),
    // `combo_box.font.color`: platform-facts.md (§2.24): labelColor = controlTextColor, probe; over
    // the fill #242424
    combo_foreground: srgb8(0x0000_00d8),
    // `combo_box.field` PRESSED fill: black at alpha 42/255, at rest 19/255 (measured, os-probe
    // run 45198750893, macOS 26, `*.pressed.popup` `common`, on the part the open menu leaves
    // uncovered; run 45217592058's `*.highlighted.popup` `fill` the same)
    combo_pressed: srgb8(0x0000_002a),
    // `combo_box.field(DISABLED).fill`: black at alpha 10/255 (measured, measured/macos.md A26,
    // measured/macos-rows.md MAC-CTL-3.2)
    combo_disabled: srgb8(0x0000_000a),
    combo_edit_held: None,
    calendar: LIGHT_CALENDAR,
    segmented_active: None,
    segmented_active_foreground: None,
    // `segmented_control.segment` PRESSED fill: measured/macos-rows.md MAC-57.7:
    // an unselected segment pressed, black at alpha
    // 63/255 with the track's 19/255 under it (measured, os-probe run 45198750893, macOS 26,
    // `*.pressed.segment` `fill`)
    segment_pressed: layer_above(srgb8(0x0000_003f), srgb8(0x0000_0013)),
    // `expander.arrow.color`: a DisclosureGroup's chevron, #bfbfbf over #ffffff, black at alpha
    // 64/255 (measured, macos.md 16)
    expander_arrow: srgb8(0x0000_0040),
    // `expander.arrow(PRESSED).color`: #7f7f7f over #ffffff, black at alpha 128/255 (measured,
    // macos.md 17)
    expander_arrow_pressed: Some(srgb8(0x0000_0080)),
    // `splitter.grip.fill`: black at alpha 26/255 (measured, macos.md 77, E27)
    splitter_grip: srgb8(0x0000_001a),
    // `toolbar.button_label.color`: #4d4d4d, hovered #494949, pressed #454545, opaque over the
    // opaque title bar of the real toolbar (measured, os-probe run 45252258079, macOS 26, Reduce
    // Transparency off, `*.normal.toolbar_button`, `*.hovered.toolbar_button`,
    // `*.pressed.toolbar_button` `label`)
    toolbar_label: srgb8(0x4d4d_4dff),
    // `toolbar.button_label` HOVER: measured/macos-rows.md MAC-57.19:
    // the real toolbar's above; over the probe's backdrops not
    // settled, a material that adapts to what lies behind it (os-probe run 45242497701, toolbar
    // sheet, `*.toolbar_button` `label`, `fill`)
    toolbar_label_hover: Some(srgb8(0x4949_49ff)),
    toolbar_label_pressed: srgb8(0x4545_45ff),
    // `toolbar.button` HOVER and PRESSED fill: measured/macos-rows.md MAC-34.1:
    // #f2f2f2 hovered, #e6e6e6
    // pressed, over the title bar's #ffffff, opaque over the opaque title bar of the real toolbar
    // (measured, os-probe run 45252258079, macOS 26, Reduce Transparency off,
    // `aqua.hovered.toolbar_button`, `aqua.pressed.toolbar_button`, `aqua.normal.toolbar_button`
    // `fill`)
    toolbar_button_hover: srgb8(0xf2f2_f2ff),
    toolbar_button_pressed: srgb8(0xe6e6_e6ff),
    toolbar_button_pressed_still: None,
    toolbar_button_held: None,
    // `toolbar.button.fill`, `(DISABLED)`: the rest capsule, #ffffff, opaque over the opaque title
    // bar, disabled unchanged, the image-only button's the same (measured, os-probe run
    // 45634379188, macOS 26, toolbar states sheet, `aqua.normal.toolbar_button`,
    // `aqua.normal.toolbar_button_disabled`, `aqua.normal.toolbar_image` `fill`); its light edge
    // is the fill (`toolbar_bezel_fitted-toolbar_states_sheet.toml`, `edge_*`)
    toolbar_button_rest: Some(srgb8(0xffff_ffff)),
    toolbar_button_edge: None,
    // showing the shapes of toolbar buttons changes nothing (measured, measured/macos-rows.md
    // MAC-54.3)
    toolbar_button_shape: None,
    // `toolbar.button_label` DISABLED: measured/macos-rows.md MAC-57.19:
    // #bfbfbf, opaque (measured, the same run's
    // `controls-toolbar_states_sheet.toml`, `aqua.normal.toolbar_button_disabled` `label`)
    toolbar_label_disabled: srgb8(0xbfbf_bfff),
    toolbar_checked_off_accent: None,
    // `toolbar.button` CHECKED and HOVER fill: measured/macos-rows.md MAC-57.20:
    // the toolbar-bezel button as an on
    // `NSButtonTypePushOnPushOff` toggle, #006df2 hovered, at rest the accent #007aff, on the
    // default accent (measured, the same run's `controls-toolbar_states_sheet.toml`,
    // `aqua.{normal,hovered}.toolbar_toggle_on` `fill`)
    toolbar_checked_hover: Some(srgb8(0x006d_f2ff)),
    // `toolbar.button_label` CHECKED, at rest, HOVER and PRESSED: measured/macos-rows.md MAC-57.20:
    // #ffffff in
    // each (the same keys, `label`)
    toolbar_checked_label: (srgb8(0xffff_ffff), srgb8(0xffff_ffff), srgb8(0xffff_ffff)),
    // `toolbar.button_icon.color`, `(HOVER)`: the image-only button's glyph, #4d4d4d at rest,
    // #494949 hovered, its pixel farthest from the fill, the label's colours (measured, the same
    // run's `controls-toolbar_states_sheet.toml`, `aqua.{normal,hovered}.toolbar_image` `ink`)
    toolbar_icon: (srgb8(0x4d4d_4dff), srgb8(0x4949_49ff)),
    // `toolbar.button_icon` CHECKED, at rest, HOVER and PRESSED: the glyph of
    // the image-only and the titled button as an on `NSButtonTypePushOnPushOff` toggle, #ffffff in
    // each, on the accent as the checked label, under the default and the red accent alike
    // (measured, os-probe run 45663039135, macOS 26, toolbar states sheet,
    // `os-probe-macos-26-controls{,-accent}/controls-toolbar_states_sheet.toml`,
    // `aqua.{normal,hovered,pressed}.toolbar_{image_on,titled_image_on}` `icon`)
    toolbar_checked_icon: (srgb8(0xffff_ffff), srgb8(0xffff_ffff), srgb8(0xffff_ffff)),
    // `toolbar.button_icon` DISABLED: measured/macos-rows.md MAC-57.19:
    // #bfbfbf, the disabled label's colour, read on the
    // image-only button (the same run's `controls-toolbar_states_sheet.toml`,
    // `aqua.normal.toolbar_image_disabled` `icon`); the titled button's disabled icon was not
    // read, as it overflowed the toolbar into its overflow menu (`button-pass-controls/probe.toml`,
    // `targets.toolbar_titled_image_disabled.error`), and every other titled read equals the
    // image-only one
    toolbar_icon_disabled: srgb8(0xbfbf_bfff),
    // `card.container.fill`: NSBox (primary, untitled), black at alpha 8/255 (measured, os-probe
    // run 45252258079, macOS 26, `*.normal.box` `fill`)
    card_fill: srgb8(0x0000_0008),
    // `card.container.stroke`: none: NSBox's edge pixels are its fill (measured, os-probe run
    // 45198750893, macOS 26, `*.normal.box` `edge_*`)
    card_border: None,
    // `button.label.color`, `button.body.fill`, the destructive button's: #ff383c on #f5c3c4, the
    // fill opaque over the alert's panel with Reduce Transparency on (measured, measured/macos.md
    // R3, measured/macos-rows.md MAC-27.1)
    button_destructive_foreground: srgb8(0xff38_3cff),
    button_destructive: Some(srgb8(0xf5c3_c4ff)),
    // `input.field.stroke`: black at alpha 12/255, one pixel outside the frame (measured, macos.md
    // 105, measured/macos-rows.md MAC-CTL-4.3), the disabled field's alike
    input_edge: FieldEdge::all(srgb8(0x0000_000c)),
    input_disabled_edge: None,
    // `text_area.field.fill`: textBackgroundColor (measured/macos-rows.md TEXT-1.3)
    text_area_background: srgb8(0xffff_ffff),
    // `colors.find_highlight`: #ffff00 (measured, measured/macos-rows.md MAC-47.1)
    find_highlight: srgb8(0xffff_00ff),
    // `colors.spelling_error`: the dots' #ff736b (measured, macos.md E40)
    spelling_error: srgb8(0xff73_6bff),
    // `list.header` stroke, `list.header_separator.fill`: #e5e5e5 both (measured, macos.md E18,
    // measured/macos-rows.md MAC-CTL-11.1)
    list_header_line: srgb8(0xe5e5_e5ff),
    list_header_line_above: None,
    list_header_separator: srgb8(0xe5e5_e5ff),
    // `window.title.color` in a window that is not key: #b8b8b8 (measured, measured/macos-rows.md
    // MAC-66.21)
    title_inactive: Some(srgb8(0xb8b8_b8ff)),
    // `window.caption_button` fill and stroke: close, minimize and zoom, then all three in a
    // window that is not key (measured, macos.md E15, measured/macos-rows.md F2W-2.4)
    caption_buttons: [
        (srgb8(0xff5c_5fff), Some(srgb8(0xff33_37ff))),
        (srgb8(0xfac8_00ff), Some(srgb8(0xf8ba_00ff))),
        (srgb8(0x34c7_59ff), Some(srgb8(0x01b9_30ff))),
    ],
    caption_buttons_inactive: (srgb8(0xdcdc_dcff), Some(srgb8(0xd3d3_d3ff))),
    caption_held: None,
    // `window.caption_icon.color`: black at 0.5 in both schemes, held too (measured,
    // measured/macos-rows.md MAC-64.12, MAC-64.13)
    caption_marks: [srgb8(0x0000_0080); 3],
    // `progress_bar.track.fill`: black at alpha 15/255 (measured, macos.md 101,
    // measured/macos-rows.md MAC-CTL-9.2)
    progress_bar_track: srgb8(0x0000_000f),
    // `menu.panel.fill`: #f2f2f2, Reduce Transparency on (measured, macos.md E8,
    // measured/macos-rows.md MAC-23.5)
    menu_background: srgb8(0xf2f2_f2ff),
    // `segmented_control.track.fill`: black at alpha 19/255, no line (measured, macos.md 108)
    segmented_track: srgb8(0x0000_0013),
    segmented_rim: None,
    // `segmented_control.separator.fill`: black at alpha 42/255 with the track's 19/255 under it
    // (measured, macos.md 95, 108, E28)
    segment_separator: layer_above(srgb8(0x0000_002a), srgb8(0x0000_0013)),
    // `toolbar.button_icon(PRESSED).color`: not read on macOS 26
    toolbar_icon_pressed: None,
    // `dialog.panel.fill`, `popover.panel.fill`: #f2f2f2 both, Reduce Transparency on (measured,
    // macos.md E9, measured/macos-rows.md MAC-26.1)
    dialog_background: srgb8(0xf2f2_f2ff),
    popover_background: srgb8(0xf2f2_f2ff),
    // `colors.scrim`: #aaaaaa at alpha 0.6, over a window with a sheet (measured, macos.md E12,
    // measured/macos-rows.md MAC-18.7)
    scrim: srgb8(0xaaaa_aa99),
    // `tag.container.fill`: a token's (measured, measured/macos.md A17, measured/macos-rows.md
    // MAC-CTL-6.1)
    tag_fill: Some(srgb8(0xb2db_ffff)),
    // `window.frame`, `dialog.panel`, `menu.panel`, `popover.panel`, `tooltip.panel` shadows: the
    // line round the panel, then its shadow (fitted, fits.md S15, S16, S18 to S20)
    window_shadow: panel_shadow(0.15, 0.4, 40.0, 18.0),
    window_inactive_shadow: panel_shadow(0.14, 0.25, 24.0, 8.0),
    // `window.frame.stroke`, `tooltip.panel.stroke`: none that shows: the window's edge rows are
    // its fill (measured/macos-rows.md MAC-59.3), the tooltip's 1 of 255 above it (os-probe run
    // 53052267363, `tip-long`, Reduce Transparency on)
    window_rim: PanelRim::Absent,
    window_inactive_rim: PanelRim::Absent,
    tooltip_rim: PanelRim::Absent,
    // `menu.panel.stroke`, `popover.panel.stroke`, `dialog.panel.stroke`: #fcfcfc on every side,
    // the outer of two lines inside the edge (measured, measured/macos-rows.md MAC-58.5, MAC-58.14;
    // the lower edge in the same captures, os-probe run 52053201519, `menus-rt-on`,
    // `dialogs-rt-on`)
    menu_rim: PanelRim::Line(FieldEdge::all(srgb8(0xfcfc_fcff))),
    popover_rim: PanelRim::Line(FieldEdge::all(srgb8(0xfcfc_fcff))),
    dialog_rim: PanelRim::Line(FieldEdge::all(srgb8(0xfcfc_fcff))),
    // `menu.panel`, `popover.panel`, `tooltip.panel` shadows (fitted, fits.md S18, S19, S20)
    menu_shadow: panel_shadow(0.14, 0.25, 16.0, 4.0),
    popover_shadow: panel_shadow(0.27, 0.25, 16.0, 4.0),
    tooltip_shadow: panel_shadow(0.18, 0.2, 8.0, 2.0),
    // `button.body`, `combo_box.field` shadows: none (measured, macos.md 50)
    button_shadow: None,
    checkbox_shadow: None,
    segment_shadow: None,
    segment_shadow_unread: false,
    // `slider.thumb.shadows`, `switch.thumb.shadows`: the same on both, on macOS 27 too (measured,
    // measured/macos-rows.md MAC-60.42)
    slider_thumb_shadow: TAHOE_LIGHT_KNOB_SHADOW,
    switch_thumb_shadow: Some(&TAHOE_LIGHT_KNOB_SHADOW),
    dialog_shadow: None,
    contrast_outer_lines: None,
    popover_background_end: None,
    menu_separator: None,
    contrast_edges: ContrastEdges::NONE,
    tree_arrow: None,
    translucent: translucent::TAHOE_LIGHT,
    // `list.drop_indicator` (measured, measured/macos-rows.md MAC-63.35)
    list_drop_line: true,
    tab_edge: None,
    // `sidebar.container.stroke`: #ffffff, read with Reduce Transparency off and stated with it on
    // too (measured, measured/macos-rows.md MAC-62.13). That the source list is a panel 8 inside the
    // window, round and with a shadow, is not stated: the application lays it out
    sidebar_line: Some(srgb8(0xffff_ffff)),
    sidebar_pressed: None,
    // `switch.on_mark.fill`, `switch.off_mark.stroke` (measured, measured/macos-rows.md MAC-63.8)
    switch_on_mark: srgb8(0xffff_ffff),
    switch_off_mark: srgb8(0x0000_0042),
    // `segmented_control.label(DISABLED).color`: tertiaryLabelColor (measured,
    // measured/macos-rows.md MAC-62.7)
    segment_disabled_label: srgb8(0x0000_0042),
    toolbar_button_active_edges: None,
    toolbar_checked_edge: None,
    contrast_tooltip_line: None,
    control_disabled_text: None,
    placeholder_disabled: None,
};

/// `macos-tahoe`'s dark scheme.
const TAHOE_DARK: SchemeColors = SchemeColors {
    // `defaults.background_color`: platform-facts.md: windowBackgroundColor, probe
    background: srgb8(0x1e1e_1eff),
    // `defaults.text_color`: platform-facts.md: labelColor, probe; over background_color #dddddd
    foreground: srgb8(0xffff_ffd8),
    // `defaults.muted_color`: platform-facts.md: secondaryLabelColor, probe; over background_color
    // #9a9a9a
    muted: srgb8(0xffff_ff8c),
    // `defaults.border.color`: platform-facts.md (§2.1.3): separatorColor, probe; over
    // background_color #343434
    border: srgb8(0xffff_ff19),
    // `defaults.surface_color`: platform-facts.md: controlBackgroundColor, probe
    surface: srgb8(0x1e1e_1eff),
    // `defaults.accent_color`: platform-facts.md (§2.1.3): controlAccentColor, probe, the same as
    // in Aqua
    accent: srgb8(0x007a_ffff),
    // `defaults.accent_text_color`: platform-facts.md: alternateSelectedControlTextColor, probe
    accent_foreground: srgb8(0xffff_ffff),
    // `defaults.shadow_color`: platform-facts.md: NSShadow.shadowColor's default, black at 1/3
    // (85/255, the nearest 8-bit alpha)
    shadow: srgb8(0x0000_0055),
    // `defaults.link_color`: platform-facts.md: linkColor, probe
    link: srgb8(0x419c_ffff),
    // `defaults.selection_background`: platform-facts.md (§2.1.3): selection_background,
    // selection_text_color, selection_inactive_background, selection_inactive_text_color,
    // text_selection_background and text_selection_color: selectedContentBackgroundColor,
    // alternateSelectedControlTextColor, unemphasizedSelectedContentBackgroundColor and labelColor
    // on it, selectedTextBackgroundColor and selectedTextColor, probe; labelColor's measured on
    // macOS 26 (os-probe run 41195846264)
    selection_background: srgb8(0x0059_d1ff),
    // `defaults.selection_text_color`: alternateSelectedControlTextColor (measured, os-probe run
    // 40969040283, macOS 26.6.2, probe.toml
    // `macos.colors.darkAqua.alternateSelectedControlTextColor`; `docs/facts/macos/roles.toml` on
    // `v0.8.0-rc1` at `78ee0efd`, `role.selection.foreground` scheme:dark)
    selection_foreground: srgb8(0xffff_ffff),
    // `defaults.selection_inactive_background`: platform-facts.md (§2.1.3),
    // unemphasizedSelectedContentBackgroundColor, the drawn row measured on macOS 15 and 26
    selection_inactive_background: srgb8(0x4646_46ff),
    // `defaults.selection_inactive_text_color`: platform-facts.md (§2.1.3), labelColor, the
    // unemphasized row's label measured on macOS 15 and 26
    selection_inactive_foreground: srgb8(0xffff_ffd8),
    // `defaults.text_selection_background`: selectedTextBackgroundColor, which AppKit's
    // NSColor.h:233 in Xcode 26.6's macOS SDK (`xcode@26.6`) declares and
    // `role.global.selection_text_background` takes (measured, os-probe run 40969040283, macOS
    // 26.6.2, probe.toml `macos.colors.darkAqua.selectedTextBackgroundColor`;
    // `docs/facts/macos/roles.toml` on `v0.8.0-rc1` at `78ee0efd`, `input.highlight` scheme:dark)
    text_selection_background: srgb8(0x3f63_8bff),
    // `defaults.text_selection_color`: selectedTextColor (measured, os-probe run 40969040283, macOS
    // 26.6.2, probe.toml `macos.colors.darkAqua.selectedTextColor`; `docs/facts/macos/roles.toml`
    // on `v0.8.0-rc1` at `78ee0efd`, `role.global.selection_text_foreground` scheme:dark)
    text_selection_foreground: srgb8(0xffff_ffff),
    // `text_selection.unfocused_background` and `unfocused_foreground`: the named system colours
    // unemphasizedSelectedTextBackgroundColor and unemphasizedSelectedTextColor, probe (os-probe
    // run 41195846264, macOS 26, `[macos.colors.darkAqua]`; 0.7.2 states neither)
    text_selection_inactive_background: srgb8(0x4646_46ff),
    text_selection_inactive_foreground: srgb8(0xffff_ffff),
    // `defaults.disabled_text_color`: platform-facts.md: disabledControlTextColor, probe; over
    // background_color #565656
    disabled_text: srgb8(0xffff_ff3f),
    // `defaults.focus_ring_color`: platform-facts.md (§2.1.5): keyboardFocusIndicatorColor, probe;
    // over background_color #1c638e
    focus_ring: srgb8(0x1aa9_ff7f),
    // `defaults.danger_color`: platform-facts.md (§2.1.4): systemRedColor, systemOrangeColor,
    // systemGreenColor and systemBlueColor, probe; the text on the fill is stated by no source
    // (measured/macos.md R3)
    error: srgb8(0xff42_45ff),
    // `defaults.warning_color`: systemOrangeColor (measured, os-probe run 40969040283, macOS
    // 26.6.2, probe.toml `macos.colors.darkAqua.systemOrangeColor`; `docs/facts/macos/roles.toml`
    // on `v0.8.0-rc1` at `78ee0efd`, `role.@system_orange` scheme:dark)
    warning: srgb8(0xff92_30ff),
    // `defaults.success_color`: systemGreenColor (measured, os-probe run 40969040283, macOS 26.6.2,
    // probe.toml `macos.colors.darkAqua.systemGreenColor`; `docs/facts/macos/roles.toml` on
    // `v0.8.0-rc1` at `78ee0efd`, `role.@system_green` scheme:dark)
    success: srgb8(0x30d1_58ff),
    // `defaults.info_color`: systemBlueColor (measured, os-probe run 40969040283, macOS 26.6.2,
    // probe.toml `macos.colors.darkAqua.systemBlueColor`; `docs/facts/macos/roles.toml` on
    // `v0.8.0-rc1` at `78ee0efd`, `role.@system_blue` scheme:dark)
    info: srgb8(0x0091_ffff),
    // `button.background_color`: platform-facts.md (§2.3): drawn in secondarySystemFillColor's
    // value (measured; probe); over background_color #303030
    button_background: srgb8(0xffff_ff14),
    // `button.active_background`: platform-facts.md (§2.3); `docs/facts/macos/button.toml` on
    // `v0.8.0-rc1` at `78ee0efd`, `button.body.fill` states [pressed] (measured, os-probe run
    // 41006842699, macOS 26, layers-key-push.toml `key.push.darkAqua.pressed.regular-plain.fill`)
    button_pressed: Some(srgb8(0xffff_ff2a)),
    // `button.disabled_background`: platform-facts.md (§2.3): the bezel at half its alpha, white at
    // 10/255 (measured, os-probe run 40348854007,
    // renders/darkAqua/push_button-regular-disabled@2x.png, not key); over background_color #272727
    button_disabled: srgb8(0xffff_ff0a),
    // `button.font.color`: platform-facts.md (§2.3): controlTextColor, probe; over the button's
    // fill #dfdfdf
    button_foreground: srgb8(0xffff_ffd8),
    // `button.active_text_color`: as at rest: `docs/facts/macos/button.toml` on `v0.8.0-rc1` at
    // `78ee0efd` states one `button.label.text.fill` per scheme for every state but the disabled
    // and default ones (the pressed capture reads #ffffffd9; os-probe run 41006842699, macOS 26)
    button_pressed_foreground: None,
    // `button.label` CHECKED and DISABLED: #ffffff20, the parked facts' value for both schemes
    // (measured, os-probe run 41006842699, macOS 26.6.2, `os-probe-macos-26/layers-key-push.toml`,
    // `key.push.darkAqua.disabled.*-toggle_on.label`, read #fefffe20 or #fdfffe20, within the
    // facts' tolerance of 2 levels; under the red accent too, `tiebreak-derivations.toml`,
    // `derivation.checked_disabled_label_dark_*`)
    button_checked_disabled_foreground: Some(srgb8(0xffff_ff20)),
    // `button.label` `variant=Flat`: measured/macos-rows.md MAC-60.1:
    // the borderless button's labels: #ffffff8c at rest, labelColor pressed, its #ffffffd8 drawn as
    // #ffffffd9, #ffffff40 disabled (measured, os-probe run 41006842699, `os-probe-macos-26/layers-key-styles_b.toml`,
    // `key.styles_b.darkAqua.{normal,pressed,disabled}.*-flat.label`;
    // `docs/facts/macos/button.toml` on `v0.8.0-rc1` at `78ee0efd`, `button.label.text.fill`
    // preset:macos-tahoe scheme:dark variants [flat], row MAC-B01)
    button_flat_foreground: Some((
        srgb8(0xffff_ff8c),
        srgb8(0xffff_ffd8),
        Some(srgb8(0xffff_ff40)),
    )),
    // `checkbox.unchecked_background`: platform-facts.md (§2.5): macOS 26: the unchecked box is one
    // fill from its top, the stop 0, systemFillColor's value #ffffff19 (measured,
    // renders/darkAqua/checkbox-regular-off@2x.png; probe); the probe's window is never ordered
    // front, so this is the box of a window that is not key
    checkbox_unchecked: [srgb8(0xffff_ff19); 2],
    // `checkbox.unchecked_border_color`: platform-facts.md (§2.5): macOS 26: none (measured), no
    // edge pixel differs from the fill; the same caveat
    checkbox_unchecked_border: FieldEdge::NONE,
    // `checkbox.indicator(PRESSED).stroke`: as at rest: every pressed edge pixel is the fill
    // (measured, os-probe run 45198750893, macOS 26, `*.pressed.checkbox_*` `edge_*`)
    checkbox_pressed_border: None,
    // `radio.indicator(PRESSED).stroke`: as at rest: every pressed edge pixel is the fill
    // (measured, os-probe run 45345116763, macOS 26, `*.pressed.radio_*` `fill`, `edge_*`)
    radio_pressed_border: None,
    // `checkbox.indicator` PRESSED fill: white at alpha 48/255, at rest 25/255 (measured, os-probe
    // run 45198750893, macOS 26, `*.pressed.checkbox_off` `fill`)
    checkbox_pressed: srgb8(0xffff_ff30),
    // `checkbox.indicator`, `radio.indicator` DISABLED fill: measured/macos-rows.md MAC-CTL-2.3:
    // white at alpha 13/255, the box's and the circle's
    // (measured, os-probe run 45345116763, macOS 26, `*.normal.checkbox_disabled_off`,
    // `*.normal.radio_disabled_off` `fill`)
    checkbox_disabled: srgb8(0xffff_ff0d),
    // `checkbox.indicator(DISABLED).stroke`: none: every edge pixel is the fill, checked or not
    // (measured, the same run, `*.normal.{checkbox,radio}_disabled_{off,on}` `edge_*`)
    checkbox_disabled_border: FieldEdge::NONE,
    checkbox_checked_disabled: None,
    // `checkbox.checkmark`, `radio.dot` DISABLED and CHECKED: measured/macos-rows.md MAC-CTL-2.4:
    // #fdffff80
    // (measured, the same run, `*.normal.checkbox_disabled_on`, `*.normal.radio_disabled_on`
    // `label`)
    checkbox_disabled_mark: Some(srgb8(0xfdff_ff80)),
    on_accent: None,
    on_accent_pressed: None,
    // `input.background_color`: platform-facts.md (§2.4): textBackgroundColor, probe
    input_background: srgb8(0x1e1e_1eff),
    // `input.caret_color`: platform-facts.md (§2.4): textInsertionPointColor, probe
    caret: srgb8(0x007a_ffff),
    // `input.field(DISABLED).fill`: as at rest (measured, measured/macos-rows.md MAC-CTL-4.3)
    input_disabled: None,
    // `input.font.color`: platform-facts.md (§2.4): textColor, probe
    input_foreground: srgb8(0xffff_ffff),
    // `input.placeholder_color`: platform-facts.md: placeholderTextColor, probe; over the field's
    // background_color #9a9a9a
    placeholder: srgb8(0xffff_ff8c),
    // `list.alternate_row_background`: platform-facts.md (§2.15):
    // alternatingContentBackgroundColors[1], probe; over the list's background_color #292929
    list_alternate: srgb8(0xffff_ff0c),
    // `list.background_color`: platform-facts.md (§2.15): controlBackgroundColor, probe,
    // alternatingContentBackgroundColors[0]
    list_background: srgb8(0x1e1e_1eff),
    // `list.grid_color`: #ffffff19, what a shown grid line draws (gridColor itself is #1a1a1a),
    // on macOS 15 and 26 (measured, macos.md E3, measured/macos-rows.md MAC-CTL-11.2)
    list_grid: srgb8(0xffff_ff19),
    // `list.header_background`: platform-facts.md (§2.15): the table's own fill in a key window,
    // measured on macOS 26 and xcode-27's macOS 27, which agree (os-probe run 40320895749,
    // os-probe-macos-26/probe.toml)
    list_header_background: srgb8(0x1e1e_1eff),
    // `list.header_font.color`: platform-facts.md (§2.15): headerTextColor, probe
    list_header_foreground: srgb8(0xffff_ffff),
    // `scrollbar.thumb.fill`, legacy and overlay style, the same picture (measured,
    // measured/macos-rows.md MAC-60.46): white at 0.55, which over the translucent track #ffffff0c
    // gives the #ffffff91 read (derived, MAC-34.5, MAC-CTL-10.5), and is what shows at rest, over
    // no track (MAC-CTL-10.1). Hovered and held as at rest (measured, os-probe run 45252258079,
    // macOS 26, Reduce Transparency off: `*.hovered.scroller_knob_legacy`,
    // `*.pressed.scroller_knob_legacy` differ from the rest capture in 0 pixels, the press tracked)
    scrollbar_thumb_legacy: srgb8(0xffff_ff8c),
    scrollbar_thumb_legacy_active: srgb8(0xffff_ff8c),
    scrollbar_thumb_overlay: srgb8(0xffff_ff8c),
    scrollbar_thumb_overlay_active: None,
    // `scrollbar.thumb.shadows`, `scrollbar.track.stroke`: no line (measured,
    // measured/macos-rows.md MAC-60.46, MAC-60.47)
    scrollbar_thumb_lines: [None; 2],
    scrollbar_track_legacy_lines: None,
    scrollbar_track_overlay_lines: None,
    // `scrollbar.track_color`: no macOS 26 source (platform-facts.md): macos-monterey's value, the
    // overlay mode's transparent track; the inherited window background would be the wrong kind
    scrollbar_track: srgb8(0x0000_0000),
    // `scrollbar.track(HOVER_WITHIN).fill`: the legacy track's (measured, measured/macos-rows.md
    // MAC-CTL-10.5, MAC-60.47, MAC-60.52)
    scrollbar_track_overlay_active: srgb8(0xffff_ff0c),
    // `scrollbar.track` fill, legacy style: measured/macos-rows.md MAC-CTL-10.5:
    // #ffffff0c, the translucent track round the knob
    // (measured, os-probe run 45252258079, macOS 26, Reduce Transparency off,
    // `*.normal.scroller_knob_legacy` `common`, the commonest colour after the knob's)
    scrollbar_track_legacy: srgb8(0xffff_ff0c),
    // `tooltip.panel.fill`: #383838, opaque, Reduce Transparency on, as the menu, the dialog and
    // the popover are stated: the translucent fill with it off (#2b2b2b at alpha 0.82) shows its
    // blurred backdrop, which the model does not say (measured, measured/macos-rows.md MAC-52.1,
    // MAC-31.1)
    tooltip_background: srgb8(0x3838_38ff),
    // `tooltip.text.color`: #ffffffe5, as in light (measured, measured/macos-rows.md MAC-62.1)
    tooltip_foreground: Some(srgb8(0xffff_ffe5)),
    // `window.title_bar_background`: platform-facts.md (§2.2): a key window's title bar with Reduce
    // Transparency on, measured on macOS 26 and xcode-27's macOS 27, which agree (os-probe run
    // 40320895749, os-probe-macos-26/probe.toml)
    title_bar_background: srgb8(0x1e1e_1eff),
    title_bar_inactive_background: None,
    // `window.title_bar.stroke`, its lower side (measured, measured/macos-rows.md F2W-4.4,
    // MAC-60.12)
    title_bar_line: srgb8(0x2323_23ff),
    // `slider.track_color`: platform-facts.md (§2.9): systemFillColor's value (probe), white at
    // alpha 25/255 (measured, os-probe run 40348854007, renders/darkAqua/slider-regular@2x.png; a
    // key window draws #343434 over #1e1e1e, os-probe-macos-26/probe.toml), not muted_color; over
    // background_color #343434
    slider_track: srgb8(0xffff_ff19),
    // `slider.tick.fill` (measured, measured/macos-rows.md MAC-60.16)
    slider_tick: srgb8(0xffff_ff3f),
    // `slider.thumb_color`: platform-facts.md (§2.9): white at alpha 217/255 (measured,
    // renders/darkAqua/slider-regular@2x.png); over background_color #dddddd
    slider_thumb: Some(srgb8(0xffff_ffd9)),
    // `slider.thumb(PRESSED).fill`: the knob's own colour as at rest (measured, os-probe run
    // 45217592058, macOS 26, `*.pressed.slider_knob` `fill`)
    slider_thumb_pressed: None,
    // `slider.disabled_fill_color`: platform-facts.md (§2.9): no accent when disabled, the bar left
    // of the knob a grey lighter than the track: #393939 over the window's #1e1e1e in a key window
    // (os-probe run 40348854007, os-probe-macos-26/probe.toml), white at alpha 31/255 with the
    // groove's 25/255 under it
    slider_disabled_fill: layer_above(srgb8(0xffff_ff1f), srgb8(0xffff_ff19)),
    slider_disabled_track: None,
    slider_disabled_thumb: None,
    // `spinner.fill_color`: platform-facts.md (§2.23): white fins at a graded alpha, the leading
    // one 82/255 (the render equals macOS 14.8.9's byte for byte); over the window background
    // #666666
    spinner: srgb8(0xffff_ff52),
    // `menu.hover_text_color`: platform-facts.md: selectedMenuItemTextColor, probe
    menu_hover_foreground: srgb8(0xffff_ffff),
    menu_hover: None,
    menu_quiet_foreground: None,
    // `menu.item(HOVER).fill`: #0052d2, Reduce Transparency on, on the default accent (measured,
    // measured/macos-rows.md MAC-58.16)
    menu_row: Some(srgb8(0x0052_d2ff)),
    // `tab.tab.fill`: an unselected tab at rest, white at alpha 19/255 (measured, os-probe run
    // 45252258079, macOS 26, Reduce Transparency off, `*.normal.tab` `fill`)
    tab_fill: srgb8(0xffff_ff13),
    // `tab.tab` PRESSED fill: measured/macos-rows.md MAC-60.2:
    // an unselected tab pressed, white at alpha 63/255 (measured, os-probe
    // run 45198750893, macOS 26, `*.pressed.tab` `fill`)
    tab_pressed: srgb8(0xffff_ff3f),
    // `tab.active_background`: platform-facts.md (§2.11): measured/macos-rows.md MAC-57.9:
    // #077dff, on the default accent, lettered white (measured, os-probe
    // run 45252258079, macOS 26, Reduce Transparency off, `darkAqua.normal.tab_One` `fill`,
    // `label`)
    tab_selected: Some(srgb8(0x077d_ffff)),
    tab_selected_off_accent: None,
    tab_selected_edge: None,
    tab_selected_shadow: None,
    // `sidebar.background_color`: platform-facts.md (§2.12): the sidebar material, which blends
    // what lies behind the window (#424242 over the runners' black desktop, os-probe run
    // 45252258079, macOS 26, Reduce Transparency off, `*.normal.source_list_row` `fill`), stated
    // in its opaque rendering with Reduce Transparency on, #383838 (measured, os-probe run
    // 40320895749, macOS 26); its label over that rendering #ffffff (measured, os-probe run
    // 45231684209, macOS 26, Reduce Transparency on, `darkAqua.normal.source_list_row` `fill`
    // #383838, `label`, `ink`)
    sidebar_background: srgb8(0x3838_38ff),
    sidebar_foreground: srgb8(0xffff_ffff),
    // `sidebar.item` SELECTED and PRESSED fill: measured/macos-rows.md MAC-61.8, MAC-60.3:
    // #1c96ff, on the default accent, over the material's Reduce
    // Transparency rendering, as the sidebar's fill (measured, os-probe run 45231684209, macOS 26,
    // Reduce Transparency on, `darkAqua.pressed.source_list_row` `fill`)
    sidebar_selected: Some(srgb8(0x1c96_ffff)),
    // `sidebar.item`, `item_label`, `item_icon`, `section_header` (measured,
    // measured/macos-rows.md MAC-61.8, MAC-61.10)
    source_list: SourceList {
        unfocused: Some(srgb8(0x4545_45ff)),
        unfocused_label: Some(SourceInk::OfAccent(srgb8(0x007a_ffff))),
        icon: Some(SourceInk::Own(srgb8(0xf5f5_f5ff))),
        unfocused_icon: Some(SourceInk::OfAccent(srgb8(0x229d_ffff))),
        heading: Some(srgb8(0xb4b4_b4ff)),
    },
    // `switch.unchecked_background`: platform-facts.md (§2.21): white at alpha 25/255 (measured),
    // systemFillColor's value (probe); over background_color #343434
    switch_unchecked: srgb8(0xffff_ff19),
    // `switch.thumb_background`: platform-facts.md (§2.21): white at alpha 221/255 with the off
    // track under it (measured, renders/darkAqua/switch-regular-off@2x.png); over that track
    // #ffffffd9 gives it, and over the track that is on, #077cfd, the #daecff read there (derived,
    // measured/macos-rows.md MAC-60.29)
    switch_thumb: srgb8(0xffff_ffd9),
    switch_pressed_thumb: None,
    // `switch.track` PRESSED fill: the off track pressed, #fafafa at alpha 49/255, at rest #f5f5f5
    // at 26/255 (measured, os-probe run 45217592058, macOS 26, `*.pressed.switch_off` `common`)
    switch_pressed_unchecked: srgb8(0xfafa_fa31),
    // `switch.disabled_unchecked_background`: platform-facts.md (§2.21): white at alpha 13/255
    // (measured, os-probe run 40348854007, renders/darkAqua/switch-regular-disabled-off@2x.png);
    // over background_color #292929
    switch_disabled_unchecked: srgb8(0xffff_ff0d),
    // `switch.disabled_thumb_color`: platform-facts.md (§2.21): white at alpha 219/255 with the
    // disabled track under it (measured, the same render), which the enabled knob's #ffffffd9
    // gives (derived, measured/macos-rows.md MAC-60.29)
    switch_disabled_thumb: Some(srgb8(0xffff_ffd9)),
    // `combo_box.background_color`: platform-facts.md (§2.24): drawn in secondarySystemFillColor's
    // value (measured; probe); over background_color #303030
    combo_background: srgb8(0xffff_ff14),
    // `combo_box.font.color`: platform-facts.md (§2.24): labelColor = controlTextColor, probe; over
    // the fill #dfdfdf
    combo_foreground: srgb8(0xffff_ffd8),
    // `combo_box.field` PRESSED fill: white at alpha 42/255, at rest 19/255 (measured, os-probe
    // run 45198750893, macOS 26, `*.pressed.popup` `common`, on the part the open menu leaves
    // uncovered; run 45217592058's `*.highlighted.popup` `fill` the same)
    combo_pressed: srgb8(0xffff_ff2a),
    // `combo_box.field(DISABLED).fill`: white at alpha 10/255 (measured, measured/macos.md A26,
    // measured/macos-rows.md MAC-CTL-3.2)
    combo_disabled: srgb8(0xffff_ff0a),
    combo_edit_held: None,
    calendar: DARK_CALENDAR,
    segmented_active: None,
    segmented_active_foreground: None,
    // `segmented_control.segment` PRESSED fill: measured/macos-rows.md MAC-57.7:
    // an unselected segment pressed, white at alpha
    // 63/255 with the track's 19/255 under it (measured, os-probe run 45198750893, macOS 26,
    // `*.pressed.segment` `fill`)
    segment_pressed: layer_above(srgb8(0xffff_ff3f), srgb8(0xffff_ff13)),
    // `expander.arrow.color`: a DisclosureGroup's chevron, #ffffff, pressed alike (measured,
    // macos.md 16, 17)
    expander_arrow: srgb8(0xffff_ffff),
    expander_arrow_pressed: None,
    // `splitter.grip.fill`: white at alpha 26/255 (measured, macos.md 77, E27)
    splitter_grip: srgb8(0xffff_ff1a),
    // `toolbar.button_label.color`: #e9e9e9, hovered #ebebeb, pressed #ececec, opaque over the
    // opaque title bar of the real toolbar (measured, os-probe run 45252258079, macOS 26, Reduce
    // Transparency off, `*.normal.toolbar_button`, `*.hovered.toolbar_button`,
    // `*.pressed.toolbar_button` `label`)
    toolbar_label: srgb8(0xe9e9_e9ff),
    // `toolbar.button_label` HOVER: measured/macos-rows.md MAC-57.19:
    // the real toolbar's above; over the probe's backdrops not
    // settled, a material that adapts to what lies behind it (os-probe run 45242497701, toolbar
    // sheet, `*.toolbar_button` `label`, `fill`)
    toolbar_label_hover: Some(srgb8(0xebeb_ebff)),
    toolbar_label_pressed: srgb8(0xecec_ecff),
    // `toolbar.button` HOVER and PRESSED fill: measured/macos-rows.md MAC-34.1:
    // #393939 hovered, #484848
    // pressed, over the title bar's #252525, opaque over the opaque title bar of the real toolbar
    // (measured, os-probe run 45252258079, macOS 26, Reduce Transparency off,
    // `darkAqua.hovered.toolbar_button`, `darkAqua.pressed.toolbar_button`,
    // `darkAqua.normal.toolbar_button` `fill`)
    toolbar_button_hover: srgb8(0x3939_39ff),
    toolbar_button_pressed: srgb8(0x4848_48ff),
    toolbar_button_pressed_still: None,
    toolbar_button_held: None,
    // `toolbar.button.fill`, `(DISABLED)`: the rest capsule, #252525, opaque over the opaque title
    // bar, disabled unchanged, the image-only button's the same (measured, os-probe run
    // 45634379188, macOS 26, toolbar states sheet, `darkAqua.normal.toolbar_button`,
    // `darkAqua.normal.toolbar_button_disabled`, `darkAqua.normal.toolbar_image` `fill`); the
    // 1 px rim on its edge (#3e3e3e at rest) not stated, as it is no fixed layer: it follows what
    // lies under the glass (`toolbar_bezel_fitted-toolbar_states_sheet.toml`, `edge_*`;
    // measured/macos-rows.md MAC-51.3)
    toolbar_button_rest: Some(srgb8(0x2525_25ff)),
    toolbar_button_edge: None,
    // as in light
    toolbar_button_shape: None,
    // `toolbar.button_label` DISABLED: measured/macos-rows.md MAC-57.19:
    // #666666, opaque (measured, the same run's
    // `controls-toolbar_states_sheet.toml`, `darkAqua.normal.toolbar_button_disabled` `label`)
    toolbar_label_disabled: srgb8(0x6666_66ff),
    toolbar_checked_off_accent: None,
    // `toolbar.button` CHECKED and HOVER fill: measured/macos-rows.md MAC-57.20:
    // the toolbar-bezel button as an on
    // `NSButtonTypePushOnPushOff` toggle, #148eff hovered, at rest the accent #007aff, on the
    // default accent (measured, the same run's `controls-toolbar_states_sheet.toml`,
    // `darkAqua.{normal,hovered}.toolbar_toggle_on` `fill`)
    toolbar_checked_hover: Some(srgb8(0x148e_ffff)),
    // `toolbar.button_label` CHECKED, at rest, HOVER and PRESSED: measured/macos-rows.md MAC-57.20:
    // #ffffff in
    // each (the same keys, `label`)
    toolbar_checked_label: (srgb8(0xffff_ffff), srgb8(0xffff_ffff), srgb8(0xffff_ffff)),
    // `toolbar.button_icon.color`, `(HOVER)`: the image-only button's glyph, #e9e9e9 at rest,
    // #ebebeb hovered, its pixel farthest from the fill, the label's colours (measured, the same
    // run's `controls-toolbar_states_sheet.toml`, `darkAqua.{normal,hovered}.toolbar_image`
    // `ink`)
    toolbar_icon: (srgb8(0xe9e9_e9ff), srgb8(0xebeb_ebff)),
    // `toolbar.button_icon` CHECKED, at rest, HOVER and PRESSED: the glyph of
    // the image-only and the titled button as an on `NSButtonTypePushOnPushOff` toggle, #ffffff in
    // each, on the accent as the checked label, under the default and the red accent alike
    // (measured, os-probe run 45663039135, macOS 26, toolbar states sheet,
    // `os-probe-macos-26-controls{,-accent}/controls-toolbar_states_sheet.toml`,
    // `darkAqua.{normal,hovered,pressed}.toolbar_{image_on,titled_image_on}` `icon`)
    toolbar_checked_icon: (srgb8(0xffff_ffff), srgb8(0xffff_ffff), srgb8(0xffff_ffff)),
    // `toolbar.button_icon` DISABLED: measured/macos-rows.md MAC-57.19:
    // #666666, the disabled label's colour, read on the
    // image-only button (the same run's `controls-toolbar_states_sheet.toml`,
    // `darkAqua.normal.toolbar_image_disabled` `icon`); the titled button's disabled icon was not
    // read, as it overflowed the toolbar into its overflow menu (`button-pass-controls/probe.toml`,
    // `targets.toolbar_titled_image_disabled.error`), and every other titled read equals the
    // image-only one
    toolbar_icon_disabled: srgb8(0x6666_66ff),
    // `card.container.fill`: NSBox (primary, untitled), white at alpha 8/255 (measured, os-probe
    // run 45252258079, macOS 26, `*.normal.box` `fill`)
    card_fill: srgb8(0xffff_ff08),
    // `card.container.stroke`: none: NSBox's edge pixels are its fill (measured, os-probe run
    // 45198750893, macOS 26, `*.normal.box` `edge_*`)
    card_border: None,
    // `button.label.color`, `button.body.fill`, the destructive button's: #f01e14 on #4f2020, the
    // fill opaque over the alert's panel with Reduce Transparency on (measured, measured/macos.md
    // R3, measured/macos-rows.md MAC-27.1)
    button_destructive_foreground: srgb8(0xf01e_14ff),
    button_destructive: Some(srgb8(0x4f20_20ff)),
    // `input.field.stroke`: white at alpha 11/255, one pixel outside the frame (measured, macos.md
    // 105, measured/macos-rows.md MAC-CTL-4.3), the disabled field's alike
    input_edge: FieldEdge::all(srgb8(0xffff_ff0b)),
    input_disabled_edge: None,
    // `text_area.field.fill`: textBackgroundColor (measured/macos-rows.md TEXT-1.3)
    text_area_background: srgb8(0x1e1e_1eff),
    // `colors.find_highlight`: #ffff00 (measured, measured/macos-rows.md MAC-47.1)
    find_highlight: srgb8(0xffff_00ff),
    // `colors.spelling_error`: the dots' #d37676 (measured, macos.md E40)
    spelling_error: srgb8(0xd376_76ff),
    // `list.header` stroke: #383838, Reduce Transparency on, as the header's fill is stated, #353535
    // with it off (measured, measured/macos-rows.md MAC-58.52); `list.header_separator.fill`:
    // #3f3f3f, read with it off alone (measured, macos.md E18, measured/macos-rows.md MAC-CTL-11.1)
    list_header_line: srgb8(0x3838_38ff),
    list_header_line_above: None,
    list_header_separator: srgb8(0x3f3f_3fff),
    // `window.title.color` in a window that is not key: #5c5c5c as drawn in a plain window, #545454
    // beside a toolbar (measured, measured/macos-rows.md MAC-66.21)
    title_inactive: Some(srgb8(0x5c5c_5cff)),
    // `window.caption_button` fill and stroke: close, minimize and zoom, then all three in a
    // window that is not key (measured, macos.md E15, measured/macos-rows.md F2W-2.4)
    caption_buttons: [
        (srgb8(0xff5c_5fff), Some(srgb8(0xec21_24ff))),
        (srgb8(0xfac8_00ff), Some(srgb8(0xe6a8_00ff))),
        (srgb8(0x34c7_59ff), Some(srgb8(0x00a6_1dff))),
    ],
    caption_buttons_inactive: (srgb8(0x3e3e_3eff), Some(srgb8(0x4747_47ff))),
    caption_held: None,
    // `window.caption_icon.color`: black at 0.5 in both schemes, held too (measured,
    // measured/macos-rows.md MAC-64.12, MAC-64.13)
    caption_marks: [srgb8(0x0000_0080); 3],
    // `progress_bar.track.fill`: white at alpha 20/255 (measured, macos.md 101,
    // measured/macos-rows.md MAC-CTL-9.2)
    progress_bar_track: srgb8(0xffff_ff14),
    // `menu.panel.fill`: #141414, Reduce Transparency on (measured, macos.md E8,
    // measured/macos-rows.md MAC-23.5)
    menu_background: srgb8(0x1414_14ff),
    // `segmented_control.track.fill`: white at alpha 19/255, no line (measured, macos.md 108)
    segmented_track: srgb8(0xffff_ff13),
    segmented_rim: None,
    // `segmented_control.separator.fill`: white at alpha 42/255 with the track's 19/255 under it
    // (measured, macos.md 95, 108, os-probe run 45198750893, macOS 26, `darkAqua.normal.segment`
    // `edge_right`)
    segment_separator: layer_above(srgb8(0xffff_ff2a), srgb8(0xffff_ff13)),
    // `toolbar.button_icon(PRESSED).color`: not read on macOS 26
    toolbar_icon_pressed: None,
    // `dialog.panel.fill`, `popover.panel.fill`: #141414 both, Reduce Transparency on (measured,
    // macos.md E9, measured/macos-rows.md MAC-26.1)
    dialog_background: srgb8(0x1414_14ff),
    popover_background: srgb8(0x1414_14ff),
    // `colors.scrim`: about #141414 at alpha 0.61, over a window with a sheet (measured, macos.md
    // E12, measured/macos-rows.md MAC-18.7)
    scrim: srgb8(0x1414_149c),
    // `tag.container.fill`: a token's (measured, measured/macos.md A17, measured/macos-rows.md
    // MAC-CTL-6.1)
    tag_fill: Some(srgb8(0x133e_60ff)),
    // `window.frame`, `dialog.panel`, `menu.panel`, `popover.panel`, `tooltip.panel` shadows: the
    // line round the panel, then its shadow (fitted, fits.md S15, S16, S18 to S20)
    window_shadow: panel_shadow(0.93, 0.7, 40.0, 18.0),
    window_inactive_shadow: panel_shadow(0.83, 0.45, 24.0, 8.0),
    // `window.frame.stroke`: the light rim, its top lighter than its sides and its bottom, with
    // Reduce Transparency on, as the fills are stated (measured, measured/macos-rows.md MAC-58.29,
    // the right side and the bottom MAC-59.3)
    window_rim: PanelRim::Line(FieldEdge {
        top: srgb8(0x5d5d_5dff),
        side: srgb8(0x4b4b_4bff),
        bottom: srgb8(0x4b4b_4bff),
    }),
    window_inactive_rim: PanelRim::Line(FieldEdge {
        top: srgb8(0x5959_59ff),
        side: srgb8(0x4747_47ff),
        bottom: srgb8(0x4747_47ff),
    }),
    // `tooltip.panel.stroke`: the outer of the two lines inside its edge (measured,
    // measured/macos-rows.md MAC-52.1)
    tooltip_rim: PanelRim::Line(FieldEdge::all(srgb8(0x5656_56ff))),
    // `menu.panel.stroke`, `popover.panel.stroke`, `dialog.panel.stroke`: #545454, the alert's
    // #555555, on every side (measured, measured/macos-rows.md MAC-58.5, MAC-58.14; the lower edge
    // in the same captures, os-probe run 52053201519, `menus-rt-on`, `dialogs-rt-on`)
    menu_rim: PanelRim::Line(FieldEdge::all(srgb8(0x5454_54ff))),
    popover_rim: PanelRim::Line(FieldEdge::all(srgb8(0x5454_54ff))),
    dialog_rim: PanelRim::Line(FieldEdge::all(srgb8(0x5555_55ff))),
    // `menu.panel`, `popover.panel`, `tooltip.panel` shadows (fitted, fits.md S18, S19, S20)
    menu_shadow: panel_shadow(0.83, 0.31, 16.0, 4.0),
    popover_shadow: panel_shadow(0.85, 0.3, 16.0, 4.0),
    tooltip_shadow: panel_shadow(0.45, 0.25, 8.0, 2.0),
    // `button.body`, `combo_box.field` shadows: none (measured, macos.md 50)
    button_shadow: None,
    checkbox_shadow: None,
    segment_shadow: None,
    segment_shadow_unread: false,
    // `slider.thumb.shadows`, `switch.thumb.shadows`: the same on both (measured,
    // measured/macos-rows.md MAC-60.42)
    slider_thumb_shadow: TAHOE_DARK_KNOB_SHADOW,
    switch_thumb_shadow: Some(&TAHOE_DARK_KNOB_SHADOW),
    dialog_shadow: None,
    contrast_outer_lines: None,
    popover_background_end: None,
    menu_separator: None,
    contrast_edges: ContrastEdges::NONE,
    tree_arrow: None,
    translucent: translucent::TAHOE_DARK,
    // `list.drop_indicator` (measured, measured/macos-rows.md MAC-63.35)
    list_drop_line: true,
    tab_edge: None,
    // `sidebar.container.stroke`: #363636, as in light (measured, measured/macos-rows.md MAC-62.13)
    sidebar_line: Some(srgb8(0x3636_36ff)),
    sidebar_pressed: None,
    // `switch.on_mark.fill`, `switch.off_mark.stroke` (measured, measured/macos-rows.md MAC-63.8)
    switch_on_mark: srgb8(0xfefe_feff),
    switch_off_mark: srgb8(0xffff_ff3f),
    // `segmented_control.label(DISABLED).color`: about #ffffff40, read from #ffffff3f to #ffffff42
    // (measured, measured/macos-rows.md MAC-62.7)
    segment_disabled_label: srgb8(0xffff_ff40),
    toolbar_button_active_edges: None,
    toolbar_checked_edge: None,
    contrast_tooltip_line: None,
    control_disabled_text: None,
    placeholder_disabled: None,
};

/// `macos-golden-gate`'s light scheme: `macos-tahoe`'s but for what macOS 27
/// was read to draw otherwise (measured/macos-rows.md, MAC-56.1 to MAC-59.5).
/// What was not read on macOS 27 keeps `macos-tahoe`'s value.
const GOLDEN_GATE_LIGHT: SchemeColors = SchemeColors {
    // `checkbox.indicator(DISABLED|CHECKED).fill`, `radio.indicator(DISABLED|CHECKED).fill`:
    // #00000013 under every accent (measured, measured/macos-rows.md MAC-56.2, MAC-57.38)
    checkbox_checked_disabled: Some(srgb8(0x0000_0013)),
    // `checkbox.checkmark(DISABLED|CHECKED).color`, `radio.dot(DISABLED|CHECKED).fill`: black at
    // alpha 66/255, which over the fill gives the #00000050 read (derived,
    // measured/macos-rows.md MAC-57.38)
    checkbox_disabled_mark: Some(srgb8(0x0000_0042)),
    // `window.title_bar.stroke`, its lower side (measured, measured/macos-rows.md MAC-58.27)
    title_bar_line: srgb8(0xe5e5_e5ff),
    // `input.field.fill`: #fffffff9, Reduce Transparency on (measured, measured/macos-rows.md
    // MAC-58.42); disabled the same (measured, measured/macos-rows.md MAC-57.2)
    input_background: srgb8(0xffff_fff9),
    input_disabled: None,
    // `input.field.stroke`: black at alpha 20/255, one pixel outside the frame (measured,
    // measured/macos-rows.md MAC-57.3); a field drawn offscreen shows #00000026 (MAC-58.43)
    input_edge: FieldEdge::all(srgb8(0x0000_0014)),
    // `button.body.fill`, the destructive button's: #ff383c at alpha 64/255, which over the alert's
    // panel gives the #ffcdce and the #fbc9ca read (derived, measured/macos-rows.md MAC-58.11)
    button_destructive: Some(srgb8(0xff38_3c40)),
    // `slider.active_track(DISABLED).fill`: #d8d8d8 over the window's #ffffff, black at alpha 39/255
    // (measured, measured/macos-rows.md MAC-58.51) with the groove's 25/255 under it
    slider_disabled_fill: layer_above(srgb8(0x0000_0027), srgb8(0x0000_0019)),
    // `segmented_control.segment(PRESSED).fill`: #0000003a with the track's #00000013 under it
    // (measured, measured/macos-rows.md MAC-57.7, macos.md 108)
    segment_pressed: layer_above(srgb8(0x0000_003a), srgb8(0x0000_0013)),
    // `segmented_control.separator.fill`: #0000004a with the track's #00000013 under it (measured,
    // measured/macos-rows.md MAC-57.6)
    segment_separator: layer_above(srgb8(0x0000_004a), srgb8(0x0000_0013)),
    // `tab.tab(PRESSED).fill`: #0000001d, the inside of the lens a held tab is, which is larger
    // than the tab (measured, measured/macos-rows.md MAC-57.10)
    tab_pressed: srgb8(0x0000_001d),
    tab_selected: None,
    // `tab.tab(SELECTED).fill`, `tab.label(SELECTED).color`: #ededed90 under every accent, the
    // label labelColor, which over the body gives the #181818ec read (measured and derived,
    // measured/macos-rows.md MAC-57.9)
    tab_selected_off_accent: Some((srgb8(0xeded_ed90), srgb8(0x0000_00d8))),
    // `tab.tab(SELECTED).stroke`: the line outside it, strong at the sides and faint above and
    // below (measured, measured/macos-rows.md MAC-57.9, MAC-60.24)
    tab_selected_edge: Some(FieldEdge {
        top: srgb8(0x0000_000b),
        side: srgb8(0x0000_0057),
        bottom: srgb8(0x0000_000e),
    }),
    // `tab.tab(SELECTED).shadows` (fitted, measured/macos-rows.md MAC-60.24)
    tab_selected_shadow: Some(shadow_layer(3.0 / 255.0, 5.0, 0.0, 6.25)),
    // `sidebar.item`, `item_label`, `item_icon`, `section_header` (measured,
    // measured/macos-rows.md MAC-61.8, MAC-61.10)
    sidebar_selected: Some(srgb8(0x0070_f5ff)),
    source_list: SourceList {
        unfocused: Some(srgb8(0xdfdf_dfff)),
        unfocused_label: Some(SourceInk::Own(srgb8(0x0000_00ff))),
        icon: Some(SourceInk::OfAccent(srgb8(0x006e_f2ff))),
        unfocused_icon: Some(SourceInk::OfAccent(srgb8(0x0068_eaff))),
        heading: Some(srgb8(0x7777_77ff)),
    },
    // `toolbar.button.fill`, `(HOVER)`, `(PRESSED)`: the middle of the body, #f9f9f9, #efefef and
    // #e5e5e5, up to 8 levels lighter at its top and its bottom, opaque over the opaque title bar,
    // Reduce Transparency off as `macos-tahoe`'s (measured, measured/macos-rows.md MAC-57.17,
    // MAC-57.18)
    toolbar_button_rest: Some(srgb8(0xf9f9_f9ff)),
    toolbar_button_hover: srgb8(0xefef_efff),
    toolbar_button_pressed: srgb8(0xe5e5_e5ff),
    // `toolbar.button(PRESSED).transition`: 200, the middle of the 160 to 240 read, from the press
    // on, a delay of 0; its curve was not read and is the one that fits in dark
    // (measured/macos-rows.md MAC-67.5)
    toolbar_button_held: Some(Transition {
        duration_ms: 200,
        delay_ms: 0,
        timing: DEFAULT_CURVE,
    }),
    // `toolbar.button.stroke`: the line outside it (measured, measured/macos-rows.md MAC-57.17)
    toolbar_button_edge: Some(FieldEdge {
        top: srgb8(0xeded_edff),
        side: srgb8(0xc1c1_c1ff),
        bottom: srgb8(0xeaea_eaff),
    }),
    // `toolbar.button_label.color`, `toolbar.button_icon.color` at rest, hovered and pressed:
    // #000000; disabled #aeaeae and #adadad (measured, measured/macos-rows.md MAC-57.19)
    toolbar_label: srgb8(0x0000_00ff),
    toolbar_label_hover: None,
    toolbar_label_pressed: srgb8(0x0000_00ff),
    toolbar_label_disabled: srgb8(0xaeae_aeff),
    toolbar_icon: (srgb8(0x0000_00ff), srgb8(0x0000_00ff)),
    toolbar_icon_pressed: Some(srgb8(0x0000_00ff)),
    toolbar_icon_disabled: srgb8(0xadad_adff),
    // `toolbar.button(CHECKED|HOVER).fill`: #0070f5, on the default accent (measured,
    // measured/macos-rows.md MAC-57.20)
    toolbar_checked_hover: Some(srgb8(0x0070_f5ff)),
    // `window.caption_button` fill and stroke: close, minimize and zoom at the middle of the disc
    // and at its side, the disc shaded from its top to its bottom, then all three in a window that
    // is not key (measured, measured/macos-rows.md MAC-58.31, MAC-58.32)
    caption_buttons: [
        (srgb8(0xfa7f_78ff), Some(srgb8(0xde4f_48ff))),
        (srgb8(0xfeca_3aff), Some(srgb8(0xd08d_06ff))),
        (srgb8(0x86d9_60ff), Some(srgb8(0x509f_32ff))),
    ],
    caption_buttons_inactive: (srgb8(0xf3f4_f5ff), Some(srgb8(0xc9c9_cdff))),
    // `window.caption_button(PRESSED).fill`: lighter, each at its bright end beside the mark, by
    // film (measured, measured/macos-rows.md MAC-67.15)
    caption_held: Some([srgb8(0xff97_8fff), srgb8(0xfdf6_2dff)]),
    // `window.caption_icon.color` (measured, measured/macos-rows.md MAC-67.14)
    caption_marks: [srgb8(0xa300_00ff), srgb8(0xc145_00ff), srgb8(0x3688_00ff)],
    // `menu.panel.fill`, `dialog.panel.fill`, `popover.panel.fill`: #fffffffa, Reduce Transparency
    // on (measured, measured/macos-rows.md MAC-58.14, MAC-58.5)
    menu_background: srgb8(0xffff_fffa),
    dialog_background: srgb8(0xffff_fffa),
    popover_background: srgb8(0xffff_fffa),
    // `menu.panel.stroke`, `dialog.panel.stroke`, `popover.panel.stroke`: none that shows: #ffffff
    // at the top and the bottom alone, 5 of 255 from the fill (measured, measured/macos-rows.md
    // MAC-59.4)
    menu_rim: PanelRim::Absent,
    popover_rim: PanelRim::Absent,
    dialog_rim: PanelRim::Absent,
    // the highlighted row is the accent under every setting (measured/macos-rows.md MAC-58.16)
    menu_row: None,
    // the line between two rows where a drag would drop was read in dark alone
    // (measured/macos-rows.md MAC-63.35)
    list_drop_line: false,
    // `sidebar.container.stroke`: the source list is flat and has no line (measured,
    // measured/macos-rows.md MAC-66.17)
    sidebar_line: None,
    // `switch.on_mark.fill`: #fcfcfc (measured, measured/macos-rows.md MAC-53.2, MAC-56.3)
    switch_on_mark: srgb8(0xfcfc_fcff),
    // `segmented_control.label(DISABLED).color`: black at 0.25 (measured, measured/macos-rows.md
    // MAC-65.12)
    segment_disabled_label: srgb8(0x0000_003f),
    translucent: translucent::GOLDEN_GATE_LIGHT,
    // `tag.container.fill`: #aad6ffe5, on the default accent (measured, measured/macos-rows.md
    // MAC-57.4)
    tag_fill: Some(srgb8(0xaad6_ffe5)),
    // `window.frame` shadow in a window that is not key (fitted, measured/macos-rows.md MAC-59.5)
    window_inactive_shadow: panel_shadow(0.14, 0.214, 15.5, 7.0),
    ..TAHOE_LIGHT
};

/// `macos-golden-gate`'s dark scheme, as [`GOLDEN_GATE_LIGHT`].
const GOLDEN_GATE_DARK: SchemeColors = SchemeColors {
    // `checkbox.indicator(DISABLED|CHECKED).fill`, `radio.indicator(DISABLED|CHECKED).fill`:
    // #ffffff13 under every accent (measured, measured/macos-rows.md MAC-56.2, MAC-57.38)
    checkbox_checked_disabled: Some(srgb8(0xffff_ff13)),
    // `checkbox.checkmark(DISABLED|CHECKED).color`, `radio.dot(DISABLED|CHECKED).fill`: white at
    // alpha 63/255, which over the fill gives the #ffffff4d read (derived,
    // measured/macos-rows.md MAC-57.38)
    checkbox_disabled_mark: Some(srgb8(0xffff_ff3f)),
    // `window.title_bar.stroke`, its lower side: with Reduce Transparency on (measured,
    // measured/macos-rows.md MAC-58.27)
    title_bar_line: srgb8(0x2e2e_2eff),
    // `list.header` stroke, and its shadow for the row above: two rows, #383838 and #2e2e2e below
    // it, Reduce Transparency on (measured, measured/macos-rows.md MAC-58.52)
    list_header_line: srgb8(0x2e2e_2eff),
    list_header_line_above: Some(srgb8(0x3838_38ff)),
    // `input.field.fill`: #171717f9, Reduce Transparency on (measured, measured/macos-rows.md
    // MAC-58.42), disabled the same (measured, measured/macos-rows.md MAC-57.2)
    input_background: srgb8(0x1717_17f9),
    // `input.field.stroke`: white at alpha 12/255, one pixel outside the frame (measured,
    // measured/macos-rows.md MAC-57.3); a field drawn offscreen shows #ffffff17 (MAC-58.43)
    input_edge: FieldEdge::all(srgb8(0xffff_ff0c)),
    // `slider.active_track(DISABLED).fill`: #3c3c3c over the window's #1e1e1e, white at alpha 34/255
    // (measured, measured/macos-rows.md MAC-58.51) with the groove's 25/255 under it
    slider_disabled_fill: layer_above(srgb8(0xffff_ff22), srgb8(0xffff_ff19)),
    // `segmented_control.segment(PRESSED).fill`: #ffffff3a with the track's #ffffff13 under it
    // (measured, measured/macos-rows.md MAC-57.7, macos.md 108)
    segment_pressed: layer_above(srgb8(0xffff_ff3a), srgb8(0xffff_ff13)),
    // `segmented_control.separator.fill`: #ffffff4a with the track's #ffffff13 under it (measured,
    // measured/macos-rows.md MAC-57.6)
    segment_separator: layer_above(srgb8(0xffff_ff4a), srgb8(0xffff_ff13)),
    // `tab.tab(PRESSED).fill`: #a4a4a41c, the inside of the lens a held tab is, which is larger
    // than the tab (measured, measured/macos-rows.md MAC-57.10)
    tab_pressed: srgb8(0xa4a4_a41c),
    tab_selected: None,
    // `tab.tab(SELECTED).fill`, `tab.label(SELECTED).color`: #6c6c6c78 under every accent, the
    // label labelColor, which over the body gives the #f3f3f3eb read (measured and derived,
    // measured/macos-rows.md MAC-57.9)
    tab_selected_off_accent: Some((srgb8(0x6c6c_6c78), srgb8(0xffff_ffd8))),
    // `tab.tab(SELECTED).stroke`: the line outside it at the sides, none above or below (measured,
    // measured/macos-rows.md MAC-57.9)
    tab_selected_edge: Some(FieldEdge {
        top: srgb8(0x0000_0000),
        side: srgb8(0x0909_0993),
        bottom: srgb8(0x0000_0000),
    }),
    // `tab.tab(SELECTED).shadows`, as in light (fitted, measured/macos-rows.md MAC-60.24)
    tab_selected_shadow: Some(shadow_layer(3.0 / 255.0, 5.0, 0.0, 6.25)),
    // `sidebar.item`, `item_label`, `item_icon`, `section_header` (measured,
    // measured/macos-rows.md MAC-61.8, MAC-61.10)
    sidebar_selected: Some(srgb8(0x007a_ffff)),
    source_list: SourceList {
        unfocused: Some(srgb8(0x5454_54ff)),
        unfocused_label: Some(SourceInk::Own(srgb8(0xffff_ffff))),
        icon: Some(SourceInk::OfAccent(srgb8(0x229c_ffff))),
        unfocused_icon: Some(SourceInk::OfAccent(srgb8(0x33ad_ffff))),
        heading: Some(srgb8(0xb4b4_b4ff)),
    },
    // `toolbar.button.fill`, `(HOVER)`, `(PRESSED)`: the middle of the body, #404040, #545454 and
    // #545454, lighter in its first and last rows, opaque over the opaque title bar, Reduce
    // Transparency off as `macos-tahoe`'s (measured, measured/macos-rows.md MAC-57.17, MAC-57.18)
    toolbar_button_rest: Some(srgb8(0x4040_40ff)),
    toolbar_button_hover: srgb8(0x5454_54ff),
    // held: derived, not read over this bar. By film, over another, the held button is #585858
    // where the hovered one is #454545, a share of 0.10 of white, laid here over the hovered
    // #545454 (measured/macos-rows.md MAC-67.5); under Reduce Motion it is the hovered one, read
    // (MAC-57.18)
    toolbar_button_pressed: srgb8(0x6565_65ff),
    toolbar_button_pressed_still: Some(srgb8(0x5454_54ff)),
    // 307 on the default function with a delay of 0 fits both presses (measured,
    // measured/macos-rows.md MAC-67.5)
    toolbar_button_held: Some(Transition {
        duration_ms: 307,
        delay_ms: 0,
        timing: DEFAULT_CURVE,
    }),
    // `toolbar.button.stroke`: the line outside it at the sides alone (measured,
    // measured/macos-rows.md MAC-57.17)
    toolbar_button_edge: Some(FieldEdge {
        top: srgb8(0x0000_0000),
        side: srgb8(0x0d0d_0dff),
        bottom: srgb8(0x0000_0000),
    }),
    // `toolbar.button_label.color`, `toolbar.button_icon.color` at rest, hovered and pressed:
    // #ffffff; disabled #747474 both (measured, measured/macos-rows.md MAC-57.19)
    toolbar_label: srgb8(0xffff_ffff),
    toolbar_label_hover: None,
    toolbar_label_pressed: srgb8(0xffff_ffff),
    toolbar_label_disabled: srgb8(0x7474_74ff),
    toolbar_icon: (srgb8(0xffff_ffff), srgb8(0xffff_ffff)),
    toolbar_icon_pressed: Some(srgb8(0xffff_ffff)),
    toolbar_icon_disabled: srgb8(0x7474_74ff),
    // `window.caption_button` fill and stroke: close, minimize and zoom at the middle of the disc
    // and at its side, the disc shaded from its top to its bottom, then all three in a window that
    // is not key, whose edge was read at its top and its bottom alone, not the same there
    // (measured, measured/macos-rows.md MAC-58.31, MAC-58.32)
    caption_buttons: [
        (srgb8(0xf260_56ff), Some(srgb8(0xee54_4aff))),
        (srgb8(0xfdc1_01ff), Some(srgb8(0xf9b9_01ff))),
        (srgb8(0x39c1_01ff), Some(srgb8(0x01b9_01ff))),
    ],
    caption_buttons_inactive: (srgb8(0x4848_48ff), None),
    // `window.caption_button(PRESSED).fill`, `window.caption_icon.color` (measured,
    // measured/macos-rows.md MAC-67.15, MAC-67.14)
    caption_held: Some([srgb8(0xff60_56ff), srgb8(0xfdec_00ff)]),
    caption_marks: [srgb8(0x8c00_00ff), srgb8(0xa63a_00ff), srgb8(0x2e73_00ff)],
    // `menu.panel.stroke`, `dialog.panel.stroke`, `popover.panel.stroke`: #515151, the popover's
    // #4f4f4f, at the top and the bottom, whose next rows run out into the fill, #2b2b2b at the
    // sides (measured, measured/macos-rows.md MAC-59.4)
    menu_rim: PanelRim::Line(FieldEdge {
        top: srgb8(0x5151_51ff),
        side: srgb8(0x2b2b_2bff),
        bottom: srgb8(0x5151_51ff),
    }),
    popover_rim: PanelRim::Line(FieldEdge {
        top: srgb8(0x4f4f_4fff),
        side: srgb8(0x2b2b_2bff),
        bottom: srgb8(0x4f4f_4fff),
    }),
    dialog_rim: PanelRim::Line(FieldEdge {
        top: srgb8(0x5151_51ff),
        side: srgb8(0x2b2b_2bff),
        bottom: srgb8(0x5151_51ff),
    }),
    // as in light
    menu_row: None,
    sidebar_line: None,
    // `tooltip.panel.stroke`: #484848, within it another of #3b3b3b (measured,
    // measured/macos-rows.md MAC-66.2)
    tooltip_rim: PanelRim::Line(FieldEdge::all(srgb8(0x4848_48ff))),
    // `switch.on_mark.fill`: #fcfcfc (measured, measured/macos-rows.md MAC-53.2, MAC-56.3)
    switch_on_mark: srgb8(0xfcfc_fcff),
    // `segmented_control.label(DISABLED).color`: white at 0.25 (measured, measured/macos-rows.md
    // MAC-65.12)
    segment_disabled_label: srgb8(0xffff_ff3f),
    // `window.title.color` in a window that is not key: #646464 as drawn in a plain window
    // (measured, measured/macos-rows.md MAC-66.21)
    title_inactive: Some(srgb8(0x6464_64ff)),
    translucent: translucent::GOLDEN_GATE_DARK,
    // `window.frame.stroke`: #353535 on every side, #303030 in a window that is not key (measured,
    // measured/macos-rows.md MAC-58.29, MAC-59.3)
    window_rim: PanelRim::Line(FieldEdge::all(srgb8(0x3535_35ff))),
    window_inactive_rim: PanelRim::Line(FieldEdge::all(srgb8(0x3030_30ff))),
    // `tag.container.fill`: #0f3f65e4, on the default accent (measured, measured/macos-rows.md
    // MAC-57.4)
    tag_fill: Some(srgb8(0x0f3f_65e4)),
    // `window.frame` shadow in a window that is not key (fitted, measured/macos-rows.md MAC-59.5)
    window_inactive_shadow: panel_shadow(0.83, 0.465, 15.7, 6.6),
    // `slider.thumb.shadows`, `switch.thumb.shadows`: the same on both (measured,
    // measured/macos-rows.md MAC-60.42)
    slider_thumb_shadow: GOLDEN_GATE_DARK_KNOB_SHADOW,
    switch_thumb_shadow: Some(&GOLDEN_GATE_DARK_KNOB_SHADOW),
    ..TAHOE_DARK
};

/// The accent square behind a pop-up button's chevron.
#[derive(Clone, Copy)]
struct ArrowSquare {
    radius: f32,
    /// In each other control size its side, its corners and, where the
    /// chevron was read, as large as the square, the chevron's stroke.
    sizes: [(ControlSize, f32, f32, Option<f32>); 3],
}

/// The check box and the radio button in one control size.
#[derive(Clone, Copy)]
struct CheckSize {
    size: ControlSize,
    /// The box's and the circle's side.
    width: f32,
    /// The box's corners; `None` where they were not fitted in this size.
    corner_radius: Option<f32>,
    /// The check mark's stroke; `None` where it was not read in this size.
    mark_stroke: Option<f32>,
    /// The chosen radio button's dot, as the stroke.
    radio_dot: Option<f32>,
}

/// The bar AppKit draws in an on switch where the user's setting
/// differentiates without colour, as it was read on the regular size.
#[derive(Clone, Copy)]
struct SwitchBar {
    size: [f32; 2],
    corner_radius: f32,
    /// Its distance from the track's start.
    left: f32,
    /// Whether a disabled switch shows it.
    when_disabled: bool,
}

/// The ring AppKit draws in an off switch then, on the regular size too.
#[derive(Clone, Copy)]
struct SwitchRing {
    /// Its line's width, inside it.
    line: f32,
    /// Its distance from the track's end.
    right: f32,
    /// Whether a disabled switch shows it.
    when_disabled: bool,
}

/// The changes over a time a recording of the controls was read to show; every
/// other change of theirs is at once ([`at_once`]).
#[derive(Clone, Copy)]
struct Motions {
    /// How long an overlay-style scroller stays after the last event.
    scrollbar_auto_hide_ms: u32,
    /// An overlay-style scroller as it goes; it comes at once.
    scrollbar_hides: Transition,
    /// A legacy-style scroller's knob as the pointer comes onto it and leaves.
    scrollbar_legacy_thumb: Transition,
    /// A toolbar button as the pointer comes onto it, where that is not at
    /// once.
    toolbar_button_hovered: Option<Transition>,
    /// The slider's filled part as its knob is held and let go.
    slider_fills: Transition,
    /// The slider's knob as it is held and let go; `None` where it turns into
    /// a lens, which has no part in the model.
    slider_knob: Option<Transition>,
    /// A window's button as it is held and let go.
    caption_button: Transition,
    /// The progress bar's fill on its way to a new value.
    progress_advances: Transition,
    /// How long the tooltip stays after the pointer has left, and its going.
    tooltip_linger_ms: u32,
    tooltip_goes: Transition,
}

/// The image that leads a row's text.
#[derive(Clone, Copy)]
struct RowIcon {
    /// Its box's width.
    size: f32,
    /// From the box to the text.
    text_gap: f32,
    /// From the row's side to the box; `None` where it stands at the row's
    /// padding.
    inset: Option<f32>,
}

/// One preset's constants that do not change with the scheme: its metrics,
/// fonts and flags, each as the preset's TOML states it (the light and the
/// dark variant state the same value); `None` where that preset's TOML
/// does not state it.
#[derive(Clone, Copy)]
struct Generation {
    preset: Preset,
    light: SchemeColors,
    dark: SchemeColors,
    /// The same under Increase Contrast.
    light_increased: SchemeColors,
    dark_increased: SchemeColors,
    /// What it paints from an accent in a scheme, at a contrast level.
    accents: fn(Color, Scheme, Contrast) -> AccentPaints,
    /// Whether `ThemeContext::button_shapes` is its "Show borders"
    /// ([`borders`]), which draws in every control.
    shows_borders: bool,
    icon_set: IconSet,
    icon_theme: &'static str,
    icon_toolbar: f32,
    icon_small: f32,
    font_family: &'static str,
    font_size_pt: f32,
    font_weight: u16,
    mono_family: &'static str,
    mono_size_pt: f32,
    mono_weight: u16,
    corner_radius: f32,
    /// The plain window's corners.
    corner_radius_lg: f32,
    /// The curve of the corners fitted both as circles and as the continuous
    /// curve, and nearer to the latter on macOS 26: the push button's and the
    /// pop-up button's, the check box's, the text field's and the editable
    /// combo box's, the segmented control's with its segments', the list
    /// highlight's, the card's and the group box's, the slider's groove's with
    /// its filled part's, the plain window's, the menu's, the alert's with its
    /// buttons' and the popover's ([`fitted_corners`]). The search field's, the
    /// tab's and the toolbar button's corners state their own; every other
    /// part's are circles.
    fitted_curve: CornerCurve,
    border_width: f32,
    border_opacity: f32,
    shadow_enabled: bool,
    disabled_opacity: f32,
    focus_ring_width: f32,
    focus_ring_offset: f32,
    widget_gap: f32,
    window_margin: f32,
    caption_size_pt: f32,
    caption_weight: u16,
    section_heading_size_pt: f32,
    section_heading_weight: u16,
    dialog_title_size_pt: f32,
    dialog_title_weight: u16,
    display_size_pt: f32,
    display_weight: u16,
    button_min_width: f32,
    button_min_height: f32,
    /// The push button's and the pop-up button's least height in each other
    /// control size, and their corners where they are not the regular one's.
    button_sizes: &'static [(ControlSize, f32, Option<f32>)],
    /// The push button's room on either side of its title in each other
    /// control size where it was read and is another than the regular one's.
    button_side_sizes: &'static [(ControlSize, f32)],
    /// The pop-up button's room before its title, as
    /// [`button_side_sizes`](Self::button_side_sizes).
    combo_side_sizes: &'static [(ControlSize, f32)],
    /// The label's size in each other control size where it was read and is
    /// another than the UI font's: a push button's, a check box's, a radio
    /// button's, a pop-up button's, a segment's and a text field's.
    label_sizes_pt: &'static [(ControlSize, f32)],
    button_padding_top: f32,
    button_padding_bottom: f32,
    button_padding_horizontal: f32,
    button_icon_text_gap: f32,
    /// From the bezel's side to an icon that leads the label or stands alone;
    /// `None` where it stands at the padding, as the label does.
    button_icon_inset: Option<f32>,
    /// Whether the checked box and circle cast a shadow of their own, whose
    /// layers were not fitted.
    checked_shadow_unfitted: bool,
    checkbox_indicator_width: f32,
    /// The check box's corners.
    checkbox_corner_radius: f32,
    checkbox_label_gap: f32,
    radio_dot_diameter: f32,
    /// The check box and the radio button in each other control size.
    check_sizes: &'static [CheckSize],
    /// The check mark's points, in the check box's square.
    check_mark: [[f32; 2]; 3],
    /// The half-checked box's bar, in the same square, and its corners.
    mixed_mark: [f32; 4],
    mixed_mark_radius: f32,
    /// The arrow's points, pointing down in the square its ink fills.
    arrow_mark: [[f32; 2]; 3],
    input_corner_radius: f32,
    input_focus_ring_width: f32,
    input_focus_ring_offset: f32,
    input_padding_vertical: f32,
    input_padding_horizontal: f32,
    input_shadow_enabled: bool,
    input_min_height: f32,
    /// The text field's least height in each other control size, and its
    /// corners where they are not the regular one's.
    input_sizes: &'static [(ControlSize, f32, Option<f32>)],
    /// The search field's least height.
    search_min_height: f32,
    /// The search field's corners.
    search_corners: Corners,
    link_underline: bool,
    /// The selected row's corners.
    list_highlight_radius: f32,
    list_header_height: f32,
    /// The line under the table's header.
    list_header_line_width: f32,
    /// Whether a list's and a sidebar's row is selected, and so drawn, while
    /// it is pressed; where not, it is at the release.
    row_selected_at_press: bool,
    list_row_height: f32,
    list_icon: RowIcon,
    sidebar_row_height: f32,
    sidebar_icon: RowIcon,
    scrollbar_groove_width: f32,
    scrollbar_overlay: bool,
    /// The legacy-style scroller's knob, in every state.
    scrollbar_legacy_thumb_width: f32,
    /// The overlay-style scroller's knob at rest.
    scrollbar_overlay_thumb_width: f32,
    /// The overlay-style scroller's knob hovered and held.
    scrollbar_overlay_active_thumb_width: f32,
    /// The space between the legacy-style and the overlay-style scroller's
    /// knob and the edge of its view, in every state.
    scrollbar_thumb_margins: [f32; 2],
    /// The width of the track that is painted, in the middle of the
    /// scroller's; `None` where it is the whole.
    scrollbar_track_painted_width: Option<f32>,
    scrollbar_track_corners: Corners,
    /// The space between either end of the track and the end of its view;
    /// `None` where it reaches it.
    scrollbar_track_end_margin: Option<f32>,
    /// The part of the scroller's knob at either of its ends that is not
    /// drawn; `None` where the whole knob is.
    scrollbar_thumb_end_margin: Option<f32>,
    /// The tooltip's corners.
    tooltip_corner_radius: f32,
    /// The space above and below the tooltip's text.
    tooltip_padding_vertical: f32,
    /// The space left and right of the tooltip's text.
    tooltip_padding_horizontal: f32,
    /// The tooltip's greatest width, the padding beside its text included.
    tooltip_max_width: f32,
    tooltip_font_size_pt: f32,
    title_bar_font_weight: u16,
    /// How far below the middle of a segment, a tab, a toolbar button and the
    /// title bar the baseline of its text lies.
    bar_baseline: f32,
    /// How far below the middle of a text field the baseline of its text
    /// lies.
    input_baseline: f32,
    /// How far below the middle of its row the baseline of a menu's heading
    /// lies.
    menu_heading_baseline: f32,
    /// The plain window's title bar, the line under it included: the part's
    /// last row is the line's.
    title_bar_height: f32,
    /// Where the bar's fill ends: under the line where AppKit draws it in the
    /// bar's last row, above the line where it draws it in the first row below
    /// the bar.
    title_bar_line_align: StrokeAlign,
    /// Where the title stands in the plain window's title bar.
    title_align: TitleAlign,
    /// A caption button's diameter.
    caption_button_diameter: f32,
    /// The space between two caption buttons, and before and above the first.
    caption_button_gap: f32,
    /// Whether the source list's line ([`SchemeColors::sidebar_line`]) runs
    /// round it, as a panel's, or stands at its side towards the content.
    sidebar_line_all_round: bool,
    /// The marks of the close, the minimize and the zoom button, each as large
    /// as its longer side.
    caption_marks: [f32; 3],
    slider_track_height: f32,
    /// The slider's knob, along the groove and across it.
    slider_thumb: [f32; 2],
    /// The slider's knob and its groove's height in each other control size
    /// where they were read and are others than the regular ones.
    slider_sizes: &'static [(ControlSize, [f32; 2], f32)],
    /// Whether a disabled slider's and a disabled switch's knob cast the
    /// enabled one's shadow at half its strength; where not, whole.
    disabled_knobs_halved: bool,
    slider_tick_length: f32,
    /// From the groove to a tick mark beside it; `None` where the marks run
    /// through the groove.
    slider_tick_margin: Option<f32>,
    progress_bar_track_height: f32,
    /// The progress bar's height in each other control size where it was read
    /// and is another than the regular one's.
    progress_bar_sizes: &'static [(ControlSize, f32)],
    /// The accent's cap that a bar at the value 0 shows.
    progress_bar_cap_width: f32,
    /// One run of the indeterminate bar.
    progress_bar_period_ms: u32,
    /// The indeterminate bar's sliding segment, as a part of the bar; `None`
    /// where the fill grows from one end and shrinks into the other.
    progress_bar_slide: Option<f32>,
    /// How long the indeterminate bar's fill rests at each end.
    progress_bar_rest_ms: u32,
    progress_bar_padding_vertical: f32,
    progress_bar_padding_horizontal: f32,
    progress_bar_shadow_enabled: bool,
    splitter_divider: Color,
    splitter_divider_width: f32,
    spinner_diameter: f32,
    spinner_min_diameter: f32,
    menu_row_height: f32,
    menu_icon_text_gap: f32,
    menu_icon_size: f32,
    /// The menu panel's corners.
    menu_corner_radius: f32,
    /// The hovered item's corners.
    menu_item_radius: f32,
    menu_padding_vertical: f32,
    /// The space left and right of an item's label inside the item's box.
    menu_padding_horizontal: f32,
    /// Where a check mark's square begins in the item's box, and the room a
    /// menu with one adds before every label.
    menu_check_column: [f32; 2],
    /// A separator's distance from the panel's sides.
    menu_separator_inset: f32,
    /// The line of a submenu's arrow.
    menu_submenu_arrow_stroke: f32,
    /// A submenu's opening after the pointer comes onto its item.
    menu_hover_open_ms: u32,
    /// A menu's stay after a click on one of its items.
    menu_linger_ms: u32,
    tab_min_height: f32,
    tab_padding_vertical: f32,
    tab_padding_horizontal: f32,
    /// Where the focus ring round the chosen tab begins, from the tab's edge.
    tab_ring_offset: f32,
    /// The selected tab's corners.
    tab_corners: Corners,
    /// Whether a selected tab is drawn on the accent, lettered in the
    /// accent's text.
    tab_selected_on_accent: bool,
    /// A toolbar button's corners.
    toolbar_button_corners: Corners,
    toolbar_button_min_height: f32,
    /// A toolbar button's room on either side of its title.
    toolbar_button_padding_horizontal: f32,
    /// The width of a toolbar button that holds an image alone, where its
    /// room is not a title's.
    toolbar_image_button_width: Option<f32>,
    toolbar_item_gap: f32,
    toolbar_padding_vertical: f32,
    /// The room from the window's leading edge to the first button.
    toolbar_padding_start: f32,
    /// The room from the last button to the window's trailing edge.
    toolbar_padding_end: f32,
    switch_track_width: f32,
    switch_track_height: f32,
    switch_track_radius: f32,
    /// The switch's knob, along the track and across it.
    switch_thumb: [f32; 2],
    /// The switch's track and its knob, each along and across, in each other
    /// control size where both were read; the large one is the regular one
    /// where it is missing.
    switch_sizes: &'static [(ControlSize, [f32; 2], [f32; 2])],
    /// The bar that tells an on switch without colour.
    switch_on_mark: SwitchBar,
    /// The ring that tells an off one.
    switch_off_mark: SwitchRing,
    /// The way of the switch's knob from one side to the other.
    switch_thumb_transition: Transition,
    /// The switch's track on its way to off and to on.
    switch_track_transitions: [Transition; 2],
    /// The sheet's corners.
    dialog_corner_radius: f32,
    /// The popover's corners.
    popover_corner_radius: f32,
    /// The popover's arrow: its base and its depth.
    popover_arrow: [f32; 2],
    /// The popover's coming and its going under Reduce Motion, at its full
    /// size.
    popover_reduced_motion: Transition,
    /// The alert's buttons' corners; `None` where they are the large push
    /// button's ([`button_sizes`](Self::button_sizes)).
    dialog_button_radius: Option<f32>,
    dialog_icon_size: f32,
    dialog_button_order: DialogButtonOrder,
    /// Where an alert's icon and texts stand.
    dialog_text_align: DialogTextAlign,
    /// The space before an alert's Cancel in a column of buttons; `None`: the
    /// others' gap.
    dialog_button_stack_cancel_gap: Option<f32>,
    /// A box's title on top of its frame: its distance from the frame's side
    /// and from the title's line down to the frame.
    group_box_title: [f32; 2],
    /// How long the dimming behind a sheet takes to come, linear and without
    /// a delay.
    dialog_scrim_ms: u32,
    alert_title_size_pt: f32,
    alert_title_weight: u16,
    /// The alert's informative text.
    alert_body_size_pt: f32,
    combo_min_height: f32,
    combo_padding_top: f32,
    combo_padding_bottom: f32,
    combo_padding_left: f32,
    /// The least space between a title and the arrow's square.
    combo_padding_right: f32,
    /// From the arrow's square, [`COMBO_ARROW_SIZE`] wide, to the trailing
    /// edge.
    combo_arrow_inset: f32,
    /// From the widest row's text to the trailing edge.
    combo_text_end_room: f32,
    /// From the arrow's square to the trailing edge of an editable one.
    combo_edit_arrow_inset: f32,
    /// The two lines of the pop-up button's double chevron, whether they are
    /// round at their ends and corners, and their stroke.
    combo_chevron: [[[f32; 2]; 3]; 2],
    combo_chevron_round: bool,
    combo_chevron_stroke: f32,
    /// The accent square behind it; `None` where the chevron lies on the
    /// bezel.
    combo_arrow_square: Option<ArrowSquare>,
    /// An editable combo box's arrow, its size and stroke.
    combo_edit_chevron: [f32; 2],
    /// An editable combo box's corners: mini, small, regular and large.
    combo_edit_radii: [f32; 4],
    segment_height: f32,
    /// A segment's least height in each other control size, and the track's
    /// corners there where they were read.
    segment_sizes: &'static [(ControlSize, f32, Option<f32>)],
    segment_separator_width: f32,
    /// The height of the line between two segments.
    segment_separator_height: f32,
    segment_padding_vertical: f32,
    segment_padding_horizontal: f32,
    segmented_shadow_enabled: bool,
    card_padding_vertical: f32,
    card_padding_horizontal: f32,
    /// The box's corner radius.
    card_corner_radius: f32,
    /// The box's outline width; `None` where it draws none.
    card_border_width: Option<f32>,
    expander_arrow_side: ArrowSide,
    expander_shadow_enabled: bool,
    /// The corners of the panel a date field opens the calendar in.
    calendar_panel_radius: f32,
    /// The farthest a press may move and start no drag.
    drag_threshold_px: f32,
    /// How that move is counted; `None` where it was not read.
    drag_rule: Option<DragRule>,
    /// `None` where no recording was read.
    motions: Motions,
}

/// `macos-monterey`'s constants.
const MONTEREY: Generation = Generation {
    preset: Preset::MacosMonterey,
    light: MONTEREY_LIGHT,
    dark: MONTEREY_DARK,
    light_increased: contrast::MONTEREY_LIGHT,
    dark_increased: contrast::MONTEREY_DARK,
    accents: accents::monterey,
    shows_borders: false,
    // `Resolved.icon_set`: SF Symbols, AppKit's NSImage.h:80 in Xcode 16.4's macOS 15.5 SDK
    // (`xcode@16.4`), whose system images are named from the SF Symbols catalog;
    // `docs/facts/macos/tokens.toml` on `v0.8.0-rc1` at `78ee0efd`, `token.icons.set`
    icon_set: IconSet::SfSymbols,
    // `Resolved.icon_theme`: the crate's own name for the system's one symbol set: macOS has no
    // icon themes (platform-facts.md (§2.1.9), macos.md 6, 99)
    icon_theme: "sf-symbols",
    // `defaults.icon_sizes.toolbar`: a toolbar item's symbol fills 20 (measured, macos.md E6,
    // measured/macos-rows.md MAC-6.1)
    icon_toolbar: 20.0,
    // `defaults.icon_sizes.small`: macos.md 55: no source gives a number of its own; 16, the least
    // of a sidebar's 16 to 20 (platform-facts.md (§2.1.8))
    icon_small: 16.0,
    // `defaults.font.family`: platform-facts.md (§2.1.1), macos.md 51: the system font
    font_family: "SF Pro",
    // `defaults.font.size`: `systemFontOfSize:` with size 0, 13 (probe, os-probe run 40348854007,
    // `macos.fonts.named.systemFontOfSize`; macos.md 51)
    font_size_pt: 13.0,
    // `defaults.font.weight`: weight trait 0, regular (the same read; macos.md 51)
    font_weight: 400,
    // `defaults.mono_font.family`: platform-facts.md (§2.1.2), macos.md 52: the system's
    // monospaced font
    mono_family: "SF Mono",
    // `defaults.mono_font.size`: `monospacedSystemFontOfSize:weight:` with size 0, 13 (probe,
    // os-probe run 40348854007, `macos.fonts.named.monospacedSystemFontOfSize_weight`; macos.md 52)
    mono_size_pt: 13.0,
    // `defaults.mono_font.weight`: weight trait 0, regular (the same read; macos.md 52)
    mono_weight: 400,
    // `defaults.border.corner_radius`: the push button's and the pop-up button's corners, 5
    // (measured, macos.md 44)
    corner_radius: 5.0,
    // `defaults.border.corner_radius_lg`: the plain window's corners, 10 (measured, macos.md 48,
    // measured/macos-rows.md F2W-6.1)
    corner_radius_lg: 10.0,
    // `button.body.corners`, `checkbox.indicator.corners`, `window.frame.corners`,
    // `dialog.button.corners`: circles (measured, macos.md 1, 44, 48, measured/macos-rows.md
    // MAC-43.2, MAC-60.49)
    fitted_curve: CornerCurve::Circular,
    // `defaults.border.line_width`: one pixel (measured, macos.md 41)
    border_width: 1.0,
    // `defaults.border.opacity`: platform-facts.md (§2.1.6): separatorColor's alpha, 25/255
    // (probe), already in color
    border_opacity: 0.098,
    // `defaults.border.shadow_enabled`: the push button, the pop-up button and the selected segment
    // cast a shadow (measured, macos.md 50)
    shadow_enabled: true,
    // `defaults.disabled_opacity`: platform-facts.md (§2.1.6): 1.0, macOS dims a disabled control
    // by colour (disabled_text_color)
    disabled_opacity: 1.0,
    // `defaults.focus_ring_width`: 4, from 1 px inside the control's edge to 3 px outside it
    // (measured, measured/macos.md R2, measured/macos-rows.md MAC-3.1, F2F-3.3)
    focus_ring_width: 4.0,
    // `defaults.focus_ring_offset`: platform-facts.md (§2.1.5): focus_ring_offset: -1px (measured),
    // inset
    focus_ring_offset: -1.0,
    // `layout.widget_gap`: platform-facts.md (§2.20): NSStackView's default spacing 8 (macos.md 56)
    widget_gap: 8.0,
    // `layout.window_margin`: platform-facts.md (§2.20): 20, the content's margin (macos.md 57)
    window_margin: 20.0,
    // `text_scale.caption.size`: `.caption1`, the style platform-facts.md (§2.19) names, 10pt
    // (measured, os-probe run 41006842699, macOS 15.7.9, probe.toml
    // `macos.fonts.preferredFontForTextStyle.caption1.pointSize`; `docs/facts/macos/tokens.toml` on
    // `v0.8.0-rc1` at `78ee0efd`, `token.text.keyed.caption_1.font.size`)
    caption_size_pt: 10.0,
    // `text_scale.caption.weight`: `.caption1`'s weight, 400 (measured, os-probe run 42215651196,
    // macOS 15, probe.toml `macos.fonts.preferredFontForTextStyle.caption1.descriptor`, its
    // `CTFontCopyVariationAxes.3.NSCTVariationAxisDefaultValue`, the `wght` axis's default;
    // `docs/facts/macos/tokens.toml` on `v0.8.0-rc1` at `78ee0efd`,
    // `token.text.keyed.caption_1.font.weight`)
    caption_weight: 400,
    // `text_scale.section_heading.size`: `.headline`, the style platform-facts.md (§2.19) names,
    // 13pt (measured, os-probe run 41006842699, macOS 15.7.9, probe.toml
    // `macos.fonts.preferredFontForTextStyle.headline.pointSize`; `docs/facts/macos/tokens.toml` on
    // `v0.8.0-rc1` at `78ee0efd`, `token.text.keyed.headline.font.size`)
    section_heading_size_pt: 13.0,
    // `text_scale.section_heading.weight`: `.headline`'s weight, 700 (measured, os-probe run
    // 42215651196, macOS 15, probe.toml
    // `macos.fonts.preferredFontForTextStyle.headline.descriptor.CTFontCopyVariation.2003265652`,
    // the face's `wght` coordinate; `docs/facts/macos/tokens.toml` on `v0.8.0-rc1` at `78ee0efd`,
    // `token.text.keyed.headline.font.weight`)
    section_heading_weight: 700,
    // `text_scale.dialog_title.size`: `.title1`, the style platform-facts.md (§2.19) names, 22pt
    // (measured, os-probe run 41006842699, macOS 15.7.9, probe.toml
    // `macos.fonts.preferredFontForTextStyle.title1.pointSize`; `docs/facts/macos/tokens.toml` on
    // `v0.8.0-rc1` at `78ee0efd`, `token.text.keyed.title_1.font.size`)
    dialog_title_size_pt: 22.0,
    // `text_scale.dialog_title.weight`: `.title1`'s weight, 400 (measured, os-probe run
    // 42215651196, macOS 15, probe.toml `macos.fonts.preferredFontForTextStyle.title1.descriptor`,
    // its `CTFontCopyVariationAxes.3.NSCTVariationAxisDefaultValue`, the `wght` axis's default;
    // `docs/facts/macos/tokens.toml` on `v0.8.0-rc1` at `78ee0efd`,
    // `token.text.keyed.title_1.font.weight`)
    dialog_title_weight: 400,
    // `text_scale.display.size`: `.largeTitle`, the style platform-facts.md (§2.19) names, 26pt
    // (measured, os-probe run 41006842699, macOS 15.7.9, probe.toml
    // `macos.fonts.preferredFontForTextStyle.largeTitle.pointSize`; `docs/facts/macos/tokens.toml`
    // on `v0.8.0-rc1` at `78ee0efd`, `token.text.keyed.large_title.font.size`)
    display_size_pt: 26.0,
    // `text_scale.display.weight`: `.largeTitle`'s weight, 400 (measured, os-probe run 42215651196,
    // macOS 15, probe.toml `macos.fonts.preferredFontForTextStyle.largeTitle.descriptor`, its
    // `CTFontCopyVariationAxes.3.NSCTVariationAxisDefaultValue`, the `wght` axis's default;
    // `docs/facts/macos/tokens.toml` on `v0.8.0-rc1` at `78ee0efd`,
    // `token.text.keyed.large_title.font.weight`)
    display_weight: 400,
    // `button.min_width`: a push button's intrinsic width with an empty title, 16 (measured,
    // macos.md 3)
    button_min_width: 16.0,
    // `button.min_height`: platform-facts.md (§2.3): NSButton intrinsicContentSize 20 (macOS 14.8.9
    // probe)
    button_min_height: 20.0,
    // `button.body.min_size`, `combo_box.field.min_size` in the other control sizes: 13, 16 and 28
    // (measured, macos.md E48, measured/macos-rows.md MAC-RDS-1.1, MAC-RDS-1.3); their corners rise
    // with the size but were read 0.4 low (MAC-RDS-2.5), and at scale 1 alone (MAC-64.26), so none
    // is stated
    button_sizes: &[
        (ControlSize::Mini, 13.0, None),
        (ControlSize::Small, 16.0, None),
        (ControlSize::Large, 28.0, None),
    ],
    // `button.body.padding`, left and right: 7 and 8 to the title, the large one's 10 as the
    // regular one's (measured, measured/macos-rows.md MAC-64.26)
    button_side_sizes: &[(ControlSize::Mini, 7.0), (ControlSize::Small, 8.0)],
    // `combo_box.field.padding`, before the title: 5 and 6 to its rectangle, which the regular
    // one's 8 counts to, as the large one's (measured, measured/macos-rows.md MAC-64.26)
    combo_side_sizes: &[(ControlSize::Mini, 5.0), (ControlSize::Small, 6.0)],
    // the controls' labels: 9 and 11, the large ones' 13 as the regular ones' (measured,
    // measured/macos-rows.md MAC-64.26)
    label_sizes_pt: &[(ControlSize::Mini, 9.0), (ControlSize::Small, 11.0)],
    // `button.border.padding.top`: 1, the regular push button's alignment rect to its title rect
    // (measured, os-probe run 41006842699, macOS 15.7.9, geometry.toml
    // `geometry.push.regular-plain.padding_top`; `docs/facts/macos/button.toml` on `v0.8.0-rc1` at
    // `78ee0efd`, `button.body.padding.top` sizes [regular])
    button_padding_top: 1.0,
    // `button.border.padding.bottom`: 3, the same (measured, the same run, geometry.toml
    // `geometry.push.regular-plain.padding_bottom`; `docs/facts/macos/button.toml` on `v0.8.0-rc1`
    // at `78ee0efd`, `button.body.padding.bottom` sizes [regular])
    button_padding_bottom: 3.0,
    // `button.body.padding.left`, `button.body.padding.right`: 10, from the body's edge to a title
    // (measured, measured/macos-rows.md MAC-61.1)
    button_padding_horizontal: 10.0,
    // `button.icon_inset`: 8, to an image's box, beside a title or alone (measured,
    // measured/macos-rows.md MAC-61.1)
    button_icon_inset: Some(8.0),
    // `button.icon_text_gap`: 4, from the image's box to the title (measured,
    // measured/macos-rows.md MAC-61.1)
    button_icon_text_gap: 4.0,
    // `checkbox.indicator(CHECKED)` shadows: a glow, blue in light and black in dark (measured,
    // measured/macos-rows.md MAC-CTL-2.1)
    checked_shadow_unfitted: true,
    // `checkbox.indicator_width`: platform-facts.md (§2.5): imageRectForBounds 14 x 14 (probe); the
    // title rect starts 6 after it (probe)
    checkbox_indicator_width: 14.0,
    // `checkbox.indicator.corners`: 3.5, the box's edge fitted (measured, macos.md 1)
    checkbox_corner_radius: 3.5,
    // `checkbox.label_gap`: platform-facts.md (§2.5): the title rect starts 6 after the image rect
    // (probe; macos.md 7)
    checkbox_label_gap: 6.0,
    // `checkbox.radio_dot_diameter`: platform-facts.md (§2.5): the selected radio's dot, 6
    // (measured, os-probe run 40348854007, os-probe-macos-14/renders/aqua/radio-regular-on@2x.png,
    // in a window that is not key)
    radio_dot_diameter: 6.0,
    // `checkbox.indicator`, `checkbox.checkmark`, `radio.dot` in the other control sizes: boxes of
    // 10, 12 and 16, the mark's stroke 1.5, 1.7 and 2.4, the dot 4, 4.5 and 6 (measured,
    // macos.md E48, measured/macos-rows.md MAC-RDS-1.8); their corners were not fitted
    check_sizes: &[
        CheckSize {
            size: ControlSize::Mini,
            width: 10.0,
            corner_radius: None,
            mark_stroke: Some(1.5),
            radio_dot: Some(4.0),
        },
        CheckSize {
            size: ControlSize::Small,
            width: 12.0,
            corner_radius: None,
            mark_stroke: Some(1.7),
            radio_dot: Some(4.5),
        },
        CheckSize {
            size: ControlSize::Large,
            width: 16.0,
            corner_radius: None,
            mark_stroke: Some(2.4),
            radio_dot: Some(6.0),
        },
    ],
    // `marks.check`: fits.md M9
    check_mark: [[0.233, 0.56], [0.429, 0.787], [0.76, 0.291]],
    // `marks.mixed`: fits.md M10
    mixed_mark: [0.157, 0.411, 0.695, 0.179],
    mixed_mark_radius: 0.089,
    // `marks.arrow`: the combo box's arrow (measured, measured/macos-rows.md MAC-60.50), in the
    // square its ink fills in place of the row's 16: (0.679 - 0.328) × 16 + the stroke's 1.55 =
    // 7.17; so x at 0.775 / 7.17 = 0.108, 0.501 and 0.892, y at 0.301 and 0.699, half of
    // 0.178 × 16 to each side of the middle
    arrow_mark: [[0.108, 0.301], [0.501, 0.699], [0.892, 0.301]],
    // `input.field.corners`: square (measured, macos.md 45)
    input_corner_radius: 0.0,
    // `input.field` focus ring width: measured/macos-rows.md F2F-3.1, its outer edge:
    // the text field's own focus ring, which its mouse-down brings: 4 px wide, from 2 px inside
    // the field's frame to 2 px outside it (offsets -2 … 1), on every side (measured, os-probe run
    // 45231684209, macOS 15, `*.pressed.text_field` `around_*`)
    input_focus_ring_width: 4.0,
    input_focus_ring_offset: -2.0,
    // `input.border.padding.top`, `input.border.padding.bottom`: 1, the title rect [2, 2, 156, 17]
    // in the 160 x 21 field (probe) less the 1 pt line (macos.md 36)
    input_padding_vertical: 1.0,
    // `input.border.padding.left`, `input.border.padding.right`: platform-facts.md (§2.4): 1, the
    // same (macos.md 36)
    input_padding_horizontal: 1.0,
    // `input.border.shadow_enabled`: platform-facts.md (§2.4): no shadow
    input_shadow_enabled: false,
    // `input.min_height`: platform-facts.md (§2.4): NSTextField intrinsicContentSize 21 (probe)
    input_min_height: 21.0,
    // `input.field.min_size` in the other control sizes: 15, 19 and 21 (measured, macos.md E48,
    // measured/macos-rows.md MAC-RDS-1.6)
    input_sizes: &[
        (ControlSize::Mini, 15.0, None),
        (ControlSize::Small, 19.0, None),
        (ControlSize::Large, 21.0, None),
    ],
    // `input.field.min_size`, `input.field.corners`, the search field's: 22 high, corners 5
    // (measured, measured/macos-rows.md MAC-CTL-5.1)
    search_min_height: 22.0,
    search_corners: Corners::uniform(5.0),
    // `link.underline_enabled`: underlined (measured, macos.md 64, measured/macos-rows.md
    // TEXT-2.2)
    link_underline: true,
    // `list.highlight.corners`: 5 (measured, macos.md 110)
    list_highlight_radius: 5.0,
    // `list.header_height`: platform-facts.md (§2.15): NSTableHeaderView height 28, .fullWidth,
    // macOS 14.8.9 and 15.7.9 (probe)
    list_header_height: 28.0,
    // `list.header` stroke: 1 (macos.md E18; measured/macos-rows.md MAC-CTL-11.1)
    list_header_line_width: 1.0,
    // `*.pressed.table_row`, `*.pressed.source_list_row` (os-probe run 45198750893, macOS 15)
    row_selected_at_press: true,
    // `list.row_height`: platform-facts.md (§2.15): NSTableView rowHeight 24 (probe; macos.md 61)
    list_row_height: 24.0,
    // `list.icon_size`, `list.icon_text_gap`, `list.icon_inset`: a box 16 wide, where the text
    // stands without one, 6 before the text (measured, measured/macos-rows.md MAC-61.8)
    list_icon: RowIcon {
        size: 16.0,
        text_gap: 6.0,
        inset: None,
    },
    // `sidebar.item` min_size: rows 28 high, AppKit's default row size (measured,
    // measured/macos-rows.md MAC-61.8)
    sidebar_row_height: 28.0,
    // `sidebar.item_icon` size, `sidebar.icon_text_gap`, `sidebar.icon_inset`: as the list's, 16
    // wide, 6 before the text (measured, measured/macos-rows.md MAC-61.8)
    sidebar_icon: RowIcon {
        size: 16.0,
        text_gap: 6.0,
        inset: None,
    },
    // `scrollbar.groove_width`: platform-facts.md (§2.8): scrollerWidth overlay 16 (legacy 15),
    // macOS 14.8.9; overlay_mode below
    scrollbar_groove_width: 16.0,
    // `scrollbar.overlay_mode`: platform-facts.md (§2.8): NSScroller.preferredScrollerStyle,
    // overlay (probe; macos.md 20)
    scrollbar_overlay: true,
    // `scrollbar.thumb.min_size`, legacy style: 8 in the 15 px track, hovered alike (measured,
    // macos.md 22)
    scrollbar_legacy_thumb_width: 8.0,
    // `scrollbar.thumb.min_size`, overlay style: 7 at rest, 11 hovered and held (measured, macos.md
    // 23, measured/macos-rows.md MAC-CTL-10.1); a recording shows it stay 7 under a resting
    // pointer (MAC-65.34)
    scrollbar_overlay_thumb_width: 7.0,
    scrollbar_overlay_active_thumb_width: 11.0,
    // `scrollbar.thumb.margin`, towards the view's edge: legacy style 3, in the columns 209 to 216
    // of a track that ends at 219 (measured, macos.md 22); overlay style 2, at rest in the columns
    // 7 to 13 of 16 and hovered in 427 to 437 of a view that ends at 439 (measured,
    // measured/macos-rows.md MAC-CTL-10.1, macos.md 23)
    scrollbar_thumb_margins: [3.0, 2.0],
    // `scrollbar.track.corners`: none: its columns run straight from end to end of the view, the
    // lines at its sides too (measured, measured/macos-rows.md TEXT-1.2, MAC-60.47, MAC-60.51)
    scrollbar_track_painted_width: None,
    scrollbar_track_corners: Corners::uniform(0.0),
    scrollbar_track_end_margin: None,
    // `scrollbar.thumb.margin`, at the knob's ends: 1: of a legacy knob's rect of 20 the 18 in the
    // middle are drawn (measured, measured/macos-rows.md MAC-CTL-10.3), and 30 of an overlay one's
    // 32 (the same run, MAC-CTL-10.1)
    scrollbar_thumb_end_margin: Some(1.0),
    // `tooltip.panel.corners`: square (measured, measured/macos.md A29, measured/macos-rows.md
    // MAC-31.1)
    tooltip_corner_radius: 0.0,
    // `tooltip.panel.padding`, above and below the text: 2 (macos.md 68; EVENTS-2.2)
    tooltip_padding_vertical: 2.0,
    // `tooltip.border.padding.left`, `tooltip.border.padding.right`: platform-facts.md (§2.7):
    // NSToolTipManager 4; 4
    tooltip_padding_horizontal: 4.0,
    // `tooltip.max_width`: the text wraps at 247 (measured, measured/macos.md R12,
    // measured/macos-rows.md MAC-42.1), with the padding of 4 on each side 255
    tooltip_max_width: 255.0,
    // `tooltip.font.size`: platform-facts.md (§1.1.1) (§2.7): toolTipsFontOfSize: 11, probe
    tooltip_font_size_pt: 11.0,
    // `window.title_bar_font.weight`: platform-facts.md (§2.2): titleBarFontOfSize:, bold (probe;
    // macos.md 72)
    title_bar_font_weight: 700,
    // `segmented_control.label`, `tab.label`, `toolbar.button_label`, `window.title`, baseline: 4,
    // one pixel above the font's 5; `input.text`: 4.5, in a field 21 high; `menu.section_label`: 5
    // (measured, measured/macos-rows.md MAC-60.7)
    bar_baseline: 4.0,
    input_baseline: 4.5,
    menu_heading_baseline: 5.0,
    // `window.title_bar.min_size`: 29, the bar's 28 and the line's 1 (measured,
    // measured/macos-rows.md F2W-1.1, F2W-4.4)
    title_bar_height: 29.0,
    // `window.title_bar.stroke`: the line is the first row below the 28 (measured,
    // measured/macos-rows.md F2W-4.4, MAC-60.12)
    title_bar_line_align: StrokeAlign::Outside,
    // `window.title_align`: centred (measured, macos.md E14, measured/macos-rows.md F2W-3.1)
    title_align: TitleAlign::Center,
    // `window.caption_button` min_size, margin: circles 12 across and 20 apart, the first 8 from
    // the window's leading edge and from its top (measured, macos.md E15, measured/macos-rows.md
    // F2W-2.1)
    caption_button_diameter: 12.0,
    caption_button_gap: 8.0,
    // `window.caption_icon.size`: a cross about 6.5 across, a bar of 8 x 2 and two triangles in a
    // box of 6 x 6 (measured, measured/macos-rows.md MAC-65.36)
    caption_marks: [6.5, 8.0, 6.0],
    // (measured, measured/macos-rows.md MAC-66.18)
    sidebar_line_all_round: false,
    // `slider.track_height`: platform-facts.md (§2.9): barRectFlipped 4 high (probe)
    slider_track_height: 4.0,
    // `slider.thumb_diameter`: platform-facts.md (§2.9): NSSlider knob 20 (measured, macOS 14.8.9
    // probe render)
    slider_thumb: [20.0; 2],
    // `slider.thumb`, `slider.track` in the other control sizes: 13 and 16 in grooves of 3 and 4,
    // the large one the regular one (measured, measured/macos-rows.md MAC-64.27)
    slider_sizes: &[
        (ControlSize::Mini, [13.0; 2], 3.0),
        (ControlSize::Small, [16.0; 2], 4.0),
    ],
    // `slider.thumb(DISABLED).shadows`, `switch.thumb(DISABLED).shadows` (measured,
    // measured/macos-rows.md MAC-65.46)
    disabled_knobs_halved: true,
    // `slider.tick_mark_length`: 8 (measured, macos.md 73)
    slider_tick_length: 8.0,
    slider_tick_margin: None,
    // `progress_bar.track_height`: 6 (measured, macos.md 74, measured/macos-rows.md MAC-CTL-9.1)
    progress_bar_track_height: 6.0,
    // `progress_bar.track`, `progress_bar.fill` in the other control sizes: 3, the large one's 6 as
    // the regular one's (measured, measured/macos-rows.md MAC-64.27)
    progress_bar_sizes: &[(ControlSize::Mini, 3.0), (ControlSize::Small, 3.0)],
    // `progress_bar.fill.min_size`: 6 wide at the value 0 (measured, measured/macos-rows.md
    // MAC-CTL-9.4)
    progress_bar_cap_width: 6.0,
    // `progress_bar.indeterminate_period_ms`: 2670 (measured, measured/macos.md R4,
    // measured/macos-rows.md MAC-49.1)
    progress_bar_period_ms: 2670,
    // `progress_bar.indeterminate_motion`: a segment about 40 of the bar's 150 long goes to and fro
    // (measured, macos.md E50, measured/macos-rows.md MAC-49.1)
    progress_bar_slide: Some(40.0 / 150.0),
    // `progress_bar.indeterminate_rest_ms`: 175 (measured, measured/macos-rows.md MAC-49.1): 6
    // long at each end for about 150 to 200 ms, here the middle
    progress_bar_rest_ms: 175,
    // `progress_bar.border.padding.top`, `progress_bar.border.padding.bottom`: the fill covers the
    // track (measured, macos.md 76)
    progress_bar_padding_vertical: 0.0,
    // `progress_bar.border.padding.left`, `progress_bar.border.padding.right`: platform-facts.md
    // (§2.10): 0; 0 (measured), the fill starts in the track's first column and covers its rows
    progress_bar_padding_horizontal: 0.0,
    // `progress_bar.border.shadow_enabled`: platform-facts.md (§2.10): no shadow
    progress_bar_shadow_enabled: false,
    // `splitter.divider_color`: NSSplitView.dividerColor: clear with the thick style (macos.md 77)
    splitter_divider: srgb8(0x0000_0000),
    // `splitter.divider_width`: platform-facts.md (§2.17): NSSplitView's default .thick divider,
    // dividerThickness 9 (macOS 14.8.9 probe), dividerColor clear
    splitter_divider_width: 9.0,
    // `spinner.diameter`: platform-facts.md (§2.23): sizeToFit 32 regular, 10 mini (probe;
    // macos.md 78)
    spinner_diameter: 32.0,
    // `spinner.min_diameter`: platform-facts.md (§2.23): the mini one's 10 (probe)
    spinner_min_diameter: 10.0,
    // `menu.row_height`: 22 (measured, measured/macos.md A28, measured/macos-rows.md MENUS-2.1)
    menu_row_height: 22.0,
    // `menu.icon_text_gap`: 4 (measured, measured/macos.md R18, measured/macos-rows.md MAC-46.1)
    menu_icon_text_gap: 4.0,
    // `menu.icon_size`: 16 (measured, macos.md E22, measured/macos-rows.md MAC-46.1)
    menu_icon_size: 16.0,
    // `menu.panel.corners`: 5 (measured, macos.md E11, measured/macos-rows.md MENUS-1.3)
    menu_corner_radius: 5.0,
    // `menu.item.corners`: 4 (measured, measured/macos.md A28, measured/macos-rows.md MENUS-3.1)
    menu_item_radius: 4.0,
    // `menu.border.padding.top`, `menu.border.padding.bottom`: 3, the row's 22 about the text's 16
    // (macos.md 81)
    menu_padding_vertical: 3.0,
    // `menu.border.padding.left`, `menu.border.padding.right`: 7: the label stands 12 from the
    // panel's edge (measured, measured/macos-rows.md MAC-46.1), the item's box 5
    menu_padding_horizontal: 7.0,
    // `menu.check_column`: the mark's ink 10 from the panel's edge, so 5 inside the item's box,
    // and every label 8 further in (measured, measured/macos.md A4, measured/macos-rows.md
    // MENUS-4.2); derived: in the square of 14 the ink begins at 0.233 * 14 - 1 = 2.26 (fits.md
    // M9), so the square 2.74 inside the item's box
    menu_check_column: [2.74, 8.0],
    // `menu.separator.margin`: 14 (measured, measured/macos-rows.md MENUS-4.8)
    menu_separator_inset: 14.0,
    // `menu.submenu_arrow.stroke_width`: 1.7, its ends round (measured, measured/macos-rows.md
    // MAC-65.24)
    menu_submenu_arrow_stroke: 1.7,
    // `timings.menu_hover_open_ms`: 213, the earliest of the openings read (measured, macos.md
    // E16, measured/macos-rows.md MENUS-6.1)
    menu_hover_open_ms: 213,
    // `timings.menu_linger_ms`: 118 after the button goes up (measured, measured/macos-rows.md
    // MAC-60.32)
    menu_linger_ms: 118,
    // `tab.min_height`: 22 (measured, macos.md 83)
    tab_min_height: 22.0,
    // `tab.tab.corners`: 5, the selected segment's, the two drawn alike (measured,
    // measured/macos-rows.md MAC-60.19)
    tab_corners: Corners::uniform(5.0),
    // `tab.tab.focus`: the ring, 4 wide, 1 outside the tab view's 24 high tab, so 2 outside the 22
    // that are filled (measured and derived, measured/macos-rows.md MAC-65.48, MAC-63.11)
    tab_ring_offset: -2.0,
    // `tab.border.padding.top`, `tab.border.padding.bottom`: 3, the tab's 22 about the text's 16
    // (macos.md 85)
    tab_padding_vertical: 3.0,
    // `tab.border.padding.left`, `tab.border.padding.right`: 12 (measured, macos.md 85)
    tab_padding_horizontal: 12.0,
    // `tab.tab(SELECTED).fill`: not on the accent, #ffffff / #ffffff49 (measured, os-probe run
    // 45252258079, macOS 15, `*.normal.tab_One` `fill`)
    tab_selected_on_accent: false,
    // `toolbar.button.corners`: 5 px, the hovered, pressed and checked fills' box (fit
    // 4.75–5.0 px at every corner, measured, os-probe run 45634379188, macOS 15,
    // `toolbar_bezel_fitted-toolbar_states_sheet.toml`, `*.{hovered,pressed}.toolbar_button`,
    // `*.toolbar_toggle_on`, `*.hovered.toolbar_image` `corner_*`). The 1 px rest ring on those
    // corners (#dfdfdf / #414141) is stated with "Show toolbar button shapes" alone: the titled
    // buttons draw it without the setting too, the image-only one does not
    // (measured/macos-rows.md MAC-54.2)
    toolbar_button_corners: Corners::uniform(5.0),
    // `toolbar.button.min_size`: 22 (measured, macos.md E21, measured/macos-rows.md MAC-17.1)
    toolbar_button_min_height: 22.0,
    // `toolbar.button.padding`, left and right: 7, beside a title; an image alone has 12 and 11
    // (measured, measured/macos-rows.md MAC-60.59)
    toolbar_button_padding_horizontal: 7.0,
    // `toolbar.image_button_width`: 40, read round one image, 17 wide (measured,
    // measured/macos-rows.md MAC-60.59)
    toolbar_image_button_width: Some(40.0),
    // `toolbar.item_gap`: 8 between two bodies (measured, measured/macos-rows.md MAC-61.11)
    toolbar_item_gap: 8.0,
    // `toolbar.border.padding.top`, `toolbar.border.padding.bottom`: platform-facts.md (§2.13): 0,
    // the bar centres its items in its stated height (macos.md 86)
    toolbar_padding_vertical: 0.0,
    // `toolbar.bar.padding.left`, `toolbar.bar.padding.right`: 6, an expanded window's, whose bar
    // stands under its title bar (measured, measured/macos-rows.md MAC-61.11); a unified one's, 18
    // after the window's last button and 12 before its end, belong to the title bar
    toolbar_padding_start: 6.0,
    toolbar_padding_end: 6.0,
    // `switch.track_width`: platform-facts.md (§2.21): NSSwitch intrinsicContentSize 38 x 22 (probe)
    switch_track_width: 38.0,
    // `switch.track_height`: NSSwitch intrinsicContentSize 38 x 22 (probe; macos.md 87)
    switch_track_height: 22.0,
    // `switch.track_radius`: half the track's height, its ends round (measured, macos.md 87)
    switch_track_radius: 11.0,
    // `switch.thumb_diameter`: platform-facts.md (§2.21): the knob's fill, 20 (measured)
    switch_thumb: [20.0; 2],
    // `switch.track`, `switch.thumb` in the other control sizes: 26 x 15 with a knob of 13,
    // 32 x 18 with one of 16, the large one the regular one (measured, macos.md E48,
    // measured/macos-rows.md MAC-RDS-1.9)
    switch_sizes: &[
        (ControlSize::Mini, [26.0, 15.0], [13.0; 2]),
        (ControlSize::Small, [32.0, 18.0], [16.0; 2]),
    ],
    // `switch.on_mark`: measured/macos-rows.md MAC-53.2 (measured): 1 x 6 at x 12 of the switch's
    // frame of 42, which reaches 2 beyond the track of 38 at each side, so 10 from the track's
    // start; none on a disabled switch
    switch_on_mark: SwitchBar {
        size: [1.0, 6.0],
        corner_radius: 0.0,
        left: 10.0,
        when_disabled: false,
    },
    // `switch.off_mark`: a line of 1, 8 from the track's end, none on a disabled switch (measured,
    // measured/macos-rows.md MAC-65.44)
    switch_off_mark: SwitchRing {
        line: 1.0,
        right: 8.0,
        when_disabled: false,
    },
    // `switch.thumb.transition`, without a delay (measured, measured/macos-rows.md MAC-60.39)
    switch_thumb_transition: Transition {
        duration_ms: 311,
        delay_ms: 0,
        timing: DEFAULT_CURVE,
    },
    // `switch.track.transition`: one both ways, without a delay (measured, measured/macos-rows.md
    // MAC-60.39)
    switch_track_transitions: [Transition {
        duration_ms: 296,
        delay_ms: 0,
        timing: Timing::Linear,
    }; 2],
    // `dialog.panel.corners`: 10 (measured, measured/macos.md R1, measured/macos-rows.md MAC-18.3)
    dialog_corner_radius: 10.0,
    // `popover.panel.corners`: 10 (measured, measured/macos.md R1, measured/macos-rows.md MAC-18.4)
    popover_corner_radius: 10.0,
    // `popover.arrow.min_size`: base 28, depth 12 (measured, measured/macos.md A30,
    // measured/macos-rows.md MAC-18.5)
    popover_arrow: [28.0, 12.0],
    // `popover.panel.transition`, `popover.exit_transition` under Reduce Motion: a fade alone
    // (measured, measured/macos-rows.md MAC-60.34)
    popover_reduced_motion: Transition {
        duration_ms: 250,
        delay_ms: 0,
        timing: Timing::Linear,
    },
    // `dialog.button.corners`: 5.8, a circle's (measured, measured/macos-rows.md MAC-60.49)
    dialog_button_radius: Some(5.8),
    // `dialog.icon_size`: 64 (measured, macos.md 28, measured/macos-rows.md MAC-1.1)
    dialog_icon_size: 64.0,
    // `dialog.button_order`: platform-facts.md (§2.22): the default button rightmost (measured,
    // macos.md 92, measured/macos-rows.md F2D-2.1)
    dialog_button_order: DialogButtonOrder::PrimaryRight,
    // `dialog.text_align`: centred in every alert (measured, macos.md E13,
    // measured/macos-rows.md F2D-3.3)
    dialog_text_align: DialogTextAlign::Center,
    // `dialog.button_stack_cancel_gap`: 16 (measured, measured/macos-rows.md F2D-2.4)
    dialog_button_stack_cancel_gap: Some(16.0),
    // `group_box.title_padding`: 12 from the body's left edge (measured, measured/macos-rows.md
    // MAC-61.2); the title's line, 14 high, from the box's top, 278, to the body, 292, so 0 between
    // the two (derived, MAC-CTL-13.1)
    group_box_title: [12.0, 0.0],
    // `dialog.scrim_transition`: linear in 241 (measured, measured/macos-rows.md MAC-60.37)
    dialog_scrim_ms: 241,
    // `dialog.title_font.size`: platform-facts.md (§2.22): the emphasized system font, 13pt Bold
    alert_title_size_pt: 13.0,
    // `dialog.title_font.weight`: 700 (measured, macos.md 93, measured/macos-rows.md F2D-3.1)
    alert_title_weight: 700,
    // `dialog.body_font.size`: 11 (measured, macos.md E2, measured/macos-rows.md F2D-3.2)
    alert_body_size_pt: 11.0,
    // `combo_box.min_height`: platform-facts.md (§2.24): NSPopUpButton intrinsicContentSize 20
    // (probe)
    combo_min_height: 20.0,
    // `combo_box.border.padding.top`: 1, the regular bordered pop-up's alignment rect to its title
    // rect (measured, os-probe run 42215651196, macOS 15, controls.toml
    // `controls.main.aqua.regular.pop_up_button.padding_top`, darkAqua the same;
    // `docs/facts/macos/combo_box.toml` on `v0.8.0-rc1` at `78ee0efd`, `combo_box.body.padding.top`
    // sizes [regular])
    combo_padding_top: 1.0,
    // `combo_box.border.padding.bottom`: 3, the same (measured, the same run, controls.toml
    // `controls.main.aqua.regular.pop_up_button.padding_bottom`, darkAqua the same;
    // `docs/facts/macos/combo_box.toml` on `v0.8.0-rc1` at `78ee0efd`,
    // `combo_box.body.padding.bottom` sizes [regular])
    combo_padding_bottom: 3.0,
    // `combo_box.border.padding.left`: platform-facts.md (§2.24): 8 left, 1 top / 3 bottom (API,
    // the title rect, probe), from the bezel's outer edge; the right side holds the arrow
    combo_padding_left: 8.0,
    // `combo_box.field.padding.right`, `arrow_inset`, `text_end_room`: a title too long is cut 1
    // before the square, which ends 2 from the edge, the button 24 wider than its text at that end
    // (measured, measured/macos-rows.md MAC-61.3); `combo_box.edit_arrow_inset`: 2 too (MAC-61.4)
    combo_padding_right: 1.0,
    combo_arrow_inset: 2.0,
    combo_text_end_room: 24.0,
    combo_edit_arrow_inset: 2.0,
    // `combo_box.chevron_shape`, `combo_box.chevron.stroke_width`: fits.md M15
    combo_chevron: [
        [[0.327, 0.379], [0.501, 0.202], [0.676, 0.379]],
        [[0.327, 0.624], [0.501, 0.802], [0.676, 0.624]],
    ],
    combo_chevron_round: false,
    combo_chevron_stroke: 1.48,
    // `combo_box.arrow_button`: the accent square, 16 with corners of 4, in the other control sizes
    // 9, 12 and 24 with corners of 2, 3 and 5; the chevron's stroke there 1 and 1.1, the large
    // one's chevron not the regular one's shape (measured, macos.md 112,
    // measured/macos-rows.md MAC-RDS-1.3)
    combo_arrow_square: Some(ArrowSquare {
        radius: 4.0,
        sizes: [
            (ControlSize::Mini, 9.0, 2.0, Some(1.0)),
            (ControlSize::Small, 12.0, 3.0, Some(1.1)),
            (ControlSize::Large, 24.0, 5.0, None),
        ],
    }),
    // `combo_box.edit_chevron`: its ink's width, (0.679 - 0.328) × 16 + 1.55 = 7.17, and its stroke
    // (measured, measured/macos-rows.md MAC-60.50)
    combo_edit_chevron: [7.17, 1.55],
    // `combo_box.edit_field.corners`: 3, 4, 5 and 5, circles (measured, measured/macos-rows.md
    // MAC-RDS-2.6), the light reading in both schemes: dark reads 2.75, 3.625, 4.75 and 4.75, less
    // by a quarter and, the small one, by three eighths
    combo_edit_radii: [3.0, 4.0, 5.0, 5.0],
    // `segmented_control.segment_height`: platform-facts.md (§2.25): intrinsicContentSize 22 high,
    // the alignment rect (probe)
    segment_height: 22.0,
    // `segmented_control.segment.min_size` in the other control sizes: 15, 18 and 30 (measured,
    // macos.md E48, measured/macos-rows.md MAC-RDS-1.5); their corners: 3.5, 4.25 and 6 (fitted at
    // scale 1, measured/macos-rows.md MAC-64.27)
    segment_sizes: &[
        (ControlSize::Mini, 15.0, Some(3.5)),
        (ControlSize::Small, 18.0, Some(4.25)),
        (ControlSize::Large, 30.0, Some(6.0)),
    ],
    // `segmented_control.separator_width`: 1 (measured, macos.md 95)
    segment_separator_width: 1.0,
    // `segmented_control.separator.min_size`: 12 high (measured, macos.md 95, E28)
    segment_separator_height: 12.0,
    // `segmented_control.border.padding.top`, `segmented_control.border.padding.bottom`:
    // platform-facts.md (§2.25): ~3 (measured); `segmented_control.segment.padding.left`, `.right`:
    // 6 (measured, measured/macos-rows.md MAC-61.6)
    segment_padding_vertical: 3.0,
    segment_padding_horizontal: 6.0,
    // `segmented_control.border.shadow_enabled`: platform-facts.md (§2.25): no shadow
    segmented_shadow_enabled: false,
    // `card.border.padding.top`, `card.border.padding.bottom`: NSBox.contentViewMargins: "By
    // default, these are both 5.0" (macos.md 96)
    card_padding_vertical: 5.0,
    // `card.border.padding.left`, `card.border.padding.right`: platform-facts.md (§2.26):
    // NSBox.contentViewMargins, "By default, these are both 5.0" (API); the box's fill and border
    // are not published (§2.26 background_color, ❓), so the card's fill stays inherited
    card_padding_horizontal: 5.0,
    // `card.container.corners`: NSBox's corners, 4.75–5.0 px by the half-coverage edge fit on all
    // four corners (measured, os-probe runs 45198750893 and 45208260830, macOS 15, `*.normal.box`
    // `corner_edge_*`)
    card_corner_radius: 5.0,
    // `card.container.stroke.width`: 1 px (measured, os-probe run 45198750893, macOS 15,
    // `*.normal.box` `edge_*`)
    card_border_width: Some(1.0),
    // `expander.arrow_side`: platform-facts.md (§2.27): the HIG's disclosure triangle points in
    // from the leading edge
    expander_arrow_side: ArrowSide::Leading,
    // `expander.border.shadow_enabled`: platform-facts.md (§2.27): no shadow
    expander_shadow_enabled: false,
    // `calendar.popup.corners`: 5.5 (measured, measured/macos-rows.md MAC-65.43)
    calendar_panel_radius: 5.5,
    // `timings.drag_threshold_px`, `timings.drag_rule`: 3, as a move of 4 starts the drag, along
    // either axis: (3, 3) starts none (measured, measured/macos-rows.md MAC-66.4, EVENTS-3.1)
    drag_threshold_px: 3.0,
    drag_rule: Some(DragRule::PerAxis),
    motions: Motions {
        // `timings.scrollbar_auto_hide_ms`, `scrollbar.hide_transition`: 490, read from 483 to 494
        // after the last event, and from then 250 with a delay of 0 (measured,
        // measured/macos-rows.md MAC-65.34)
        scrollbar_auto_hide_ms: 490,
        scrollbar_hides: Transition {
            duration_ms: 250,
            delay_ms: 0,
            timing: EASE_IN_EASE_OUT,
        },
        // `scrollbar.thumb.transition` of the legacy style: 115, linear, the middle of the 100 to
        // 130 read as the pointer comes and leaves, with a delay of 0 (measured,
        // measured/macos-rows.md MAC-65.35)
        scrollbar_legacy_thumb: Transition {
            duration_ms: 115,
            delay_ms: 0,
            timing: Timing::Linear,
        },
        // `progress_bar.fill.transition`: of a value that grows (measured,
        // measured/macos-rows.md MAC-65.27); one that falls is there at once, which the field
        // does not tell apart
        progress_advances: Transition {
            duration_ms: 500,
            delay_ms: 0,
            timing: EASE_IN_EASE_OUT,
        },
        // `timings.tooltip_linger_ms`, `tooltip.exit_transition`: 265, as the going begins 250 to
        // 280 after the pointer left a tip that had stood for 3.9 s, and ten steps of 0.1 in 500
        // (measured, measured/macos-rows.md MAC-65.32)
        tooltip_linger_ms: 265,
        tooltip_goes: Transition {
            duration_ms: 500,
            delay_ms: 0,
            timing: Timing::Linear,
        },
        // `toolbar.button.transition` as the pointer comes: linear, after 498 to 514; the press, the
        // release and the pointer's leaving at once (measured, measured/macos-rows.md MAC-65.29)
        toolbar_button_hovered: Some(Transition {
            duration_ms: 250,
            delay_ms: 500,
            timing: Timing::Linear,
        }),
        // (measured, measured/macos-rows.md MAC-65.26, MAC-65.36)
        slider_fills: AT_ONCE,
        slider_knob: Some(AT_ONCE),
        caption_button: AT_ONCE,
    },
};

/// `macos-tahoe`'s constants.
const TAHOE: Generation = Generation {
    preset: Preset::MacosTahoe,
    light: TAHOE_LIGHT,
    dark: TAHOE_DARK,
    light_increased: contrast::TAHOE_LIGHT,
    dark_increased: contrast::TAHOE_DARK,
    accents: accents::tahoe,
    shows_borders: false,
    // `Resolved.icon_set`: SF Symbols, AppKit's NSImage.h:80 in Xcode 26.6's macOS SDK
    // (`xcode@26.6`), whose system images are named from the SF Symbols catalog;
    // `docs/facts/macos/tokens.toml` on `v0.8.0-rc1` at `78ee0efd`, `token.icons.set`
    icon_set: IconSet::SfSymbols,
    // `Resolved.icon_theme`: the crate's own name for the system's one symbol set: macOS has no
    // icon themes (platform-facts.md (§2.1.9), macos.md 6, 99)
    icon_theme: "sf-symbols",
    // `defaults.icon_sizes.toolbar`: a toolbar item's symbol fills 20 (measured, macos.md E6,
    // measured/macos-rows.md MAC-6.1)
    icon_toolbar: 20.0,
    // `defaults.icon_sizes.small`: no macOS 26 source (platform-facts.md (§2.1.8)):
    // macos-monterey's 16
    icon_small: 16.0,
    // `defaults.font.family`: platform-facts.md (§2.1.1): the system font, 13pt, weight trait 0
    // (probe)
    font_family: "SF Pro",
    // `defaults.font.size`: `systemFontOfSize:` with size 0, 13 (probe, os-probe run 40348854007,
    // `macos.fonts.named.systemFontOfSize`; macos.md 51)
    font_size_pt: 13.0,
    // `defaults.font.weight`: weight trait 0, regular (the same read; macos.md 51)
    font_weight: 400,
    // `defaults.mono_font.family`: platform-facts.md (§2.1.2): 13pt, weight trait 0 (probe); the
    // family name is the same open question as macos-monterey's (platform-facts.md)
    mono_family: "SF Mono",
    // `defaults.mono_font.size`: `monospacedSystemFontOfSize:weight:` with size 0, 13 (probe,
    // os-probe run 40348854007, `macos.fonts.named.monospacedSystemFontOfSize_weight`; macos.md 52)
    mono_size_pt: 13.0,
    // `defaults.mono_font.weight`: weight trait 0, regular (the same read; macos.md 52)
    mono_weight: 400,
    // `defaults.border.corner_radius`: platform-facts.md (§2.1.6): 6, the push button's and
    // pop-up's (WebKit's vector drawing; macos.md 44; fits.md C2)
    corner_radius: 6.0,
    // `defaults.border.corner_radius_lg`: the plain window's corners, 16 (fitted to the capture,
    // fits.md C4)
    corner_radius_lg: 16.0,
    // `button.body.corners`, `combo_box.field.corners`, `checkbox.indicator.corners`,
    // `window.frame.corners`, `menu.panel.corners`, `dialog.panel.corners`,
    // `popover.panel.corners`: the continuous curve, which fits each of them better than a circle
    // (fits.md C1, C2, C4, C5, C6, C7). macOS 27's are the same shapes: the window's contour line
    // by line (measured/macos-rows.md MAC-58.24), the others' within their fits (there, "What
    // stayed the same").
    // `input.field.corners`, `combo_box.edit_field.corners`, `segmented_control.track.corners`,
    // `segmented_control.segment.corners`, `list.highlight.corners`, `card.container.corners`,
    // `group_box.container.corners`, `slider.track.corners`, `slider.active_track.corners`: the
    // same curve, fitted on macOS 26 and 27 (fits.md C8, C9, C10, C14, C16, C22)
    fitted_curve: CornerCurve::Continuous,
    // `defaults.border.line_width`: one pixel (measured, macos.md 42)
    border_width: 1.0,
    // `defaults.border.opacity`: platform-facts.md (§2.1.6): separatorColor's alpha, 25/255
    // (probe), already in color
    border_opacity: 0.098,
    // `defaults.border.shadow_enabled`: no macOS 26 source (platform-facts.md): macos-monterey's
    // value
    shadow_enabled: true,
    // `defaults.disabled_opacity`: platform-facts.md (§2.1.6): 1.0, macOS dims a disabled control
    // by colour (disabled_text_color)
    disabled_opacity: 1.0,
    // `defaults.focus_ring_width`, `defaults.focus_ring_offset`: 4, from 1 px inside the control's
    // edge to 3 px outside it (measured, measured/macos.md R2, measured/macos-rows.md MAC-3.1,
    // F2F-3.3)
    focus_ring_width: 4.0,
    focus_ring_offset: -1.0,
    // `layout.widget_gap`: platform-facts.md (§2.20): NSStackView's default spacing 8
    widget_gap: 8.0,
    // `layout.window_margin`: platform-facts.md (§2.20): 20, §1.1.5's content margin (the Auto
    // Layout Guide)
    window_margin: 20.0,
    // `text_scale.caption.size`: platform-facts.md (§2.19): the HIG's macOS text styles (probe)
    caption_size_pt: 10.0,
    // `text_scale.caption.weight`: `.caption1`'s weight, 400 (measured, os-probe run 41195846264,
    // macOS 26, probe.toml `macos.fonts.preferredFontForTextStyle.caption1.descriptor`, its
    // `CTFontCopyVariationAxes.3.NSCTVariationAxisDefaultValue`, the `wght` axis's default;
    // `docs/facts/macos/tokens.toml` on `v0.8.0-rc1` at `78ee0efd`,
    // `token.text.keyed.caption_1.font.weight`)
    caption_weight: 400,
    // `text_scale.section_heading.size`: `.headline`, the style platform-facts.md (§2.19) names,
    // 13pt (measured, os-probe run 40969040283, macOS 26.6.2, probe.toml
    // `macos.fonts.preferredFontForTextStyle.headline.pointSize`; `docs/facts/macos/tokens.toml` on
    // `v0.8.0-rc1` at `78ee0efd`, `token.text.keyed.headline.font.size`)
    section_heading_size_pt: 13.0,
    // `text_scale.section_heading.weight`: `.headline`'s weight, 700 (measured, os-probe run
    // 41195846264, macOS 26, probe.toml
    // `macos.fonts.preferredFontForTextStyle.headline.descriptor.CTFontCopyVariation.2003265652`,
    // the face's `wght` coordinate; `docs/facts/macos/tokens.toml` on `v0.8.0-rc1` at `78ee0efd`,
    // `token.text.keyed.headline.font.weight`)
    section_heading_weight: 700,
    // `text_scale.dialog_title.size`: `.title1`, the style platform-facts.md (§2.19) names, 22pt
    // (measured, os-probe run 40969040283, macOS 26.6.2, probe.toml
    // `macos.fonts.preferredFontForTextStyle.title1.pointSize`; `docs/facts/macos/tokens.toml` on
    // `v0.8.0-rc1` at `78ee0efd`, `token.text.keyed.title_1.font.size`)
    dialog_title_size_pt: 22.0,
    // `text_scale.dialog_title.weight`: `.title1`'s weight, 400 (measured, os-probe run
    // 41195846264, macOS 26, probe.toml `macos.fonts.preferredFontForTextStyle.title1.descriptor`,
    // its `CTFontCopyVariationAxes.3.NSCTVariationAxisDefaultValue`, the `wght` axis's default;
    // `docs/facts/macos/tokens.toml` on `v0.8.0-rc1` at `78ee0efd`,
    // `token.text.keyed.title_1.font.weight`)
    dialog_title_weight: 400,
    // `text_scale.display.size`: `.largeTitle`, the style platform-facts.md (§2.19) names, 26pt
    // (measured, os-probe run 40969040283, macOS 26.6.2, probe.toml
    // `macos.fonts.preferredFontForTextStyle.largeTitle.pointSize`; `docs/facts/macos/tokens.toml`
    // on `v0.8.0-rc1` at `78ee0efd`, `token.text.keyed.large_title.font.size`)
    display_size_pt: 26.0,
    // `text_scale.display.weight`: `.largeTitle`'s weight, 400 (measured, os-probe run 41195846264,
    // macOS 26, probe.toml `macos.fonts.preferredFontForTextStyle.largeTitle.descriptor`, its
    // `CTFontCopyVariationAxes.3.NSCTVariationAxisDefaultValue`, the `wght` axis's default;
    // `docs/facts/macos/tokens.toml` on `v0.8.0-rc1` at `78ee0efd`,
    // `token.text.keyed.large_title.font.weight`)
    display_weight: 400,
    // `button.min_width`: a push button's intrinsic width with an empty title, 34 (measured,
    // macos.md 4)
    button_min_width: 34.0,
    // `button.min_height`: platform-facts.md (§2.3): NSButton intrinsicContentSize 24 (probe)
    button_min_height: 24.0,
    // `button.body`, `combo_box.field` min_size, corners in the other control sizes: 16, 20, 28 and
    // 36 high (measured, macos.md E48, measured/macos-rows.md MAC-RDS-1.2, MAC-RDS-1.4, MAC-62.9),
    // corners 4, 5 and 14 (fitted to the capture, fits.md C2) and half the 36, 18 (MAC-62.9)
    button_sizes: &[
        (ControlSize::Mini, 16.0, Some(4.0)),
        (ControlSize::Small, 20.0, Some(5.0)),
        (ControlSize::Large, 28.0, Some(14.0)),
        (ControlSize::ExtraLarge, 36.0, Some(18.0)),
    ],
    // `button.body.padding`, left and right, `combo_box.field.padding`, before the title: 8, 10, 14
    // and 18 (measured, measured/macos-rows.md MAC-62.9)
    button_side_sizes: &[
        (ControlSize::Mini, 8.0),
        (ControlSize::Small, 10.0),
        (ControlSize::Large, 14.0),
        (ControlSize::ExtraLarge, 18.0),
    ],
    combo_side_sizes: &[
        (ControlSize::Mini, 8.0),
        (ControlSize::Small, 10.0),
        (ControlSize::Large, 14.0),
        (ControlSize::ExtraLarge, 18.0),
    ],
    // the controls' labels: 9 and 11, the large ones' 13 as the regular ones' (measured,
    // measured/macos-rows.md MAC-62.9)
    label_sizes_pt: &[(ControlSize::Mini, 9.0), (ControlSize::Small, 11.0)],
    // `button.border.padding.top`: 4, the regular push button's alignment rect to its title rect
    // (measured, os-probe run 41006842699, macOS 26.6.2, geometry.toml
    // `geometry.push.regular-plain.padding_top`; `docs/facts/macos/button.toml` on `v0.8.0-rc1` at
    // `78ee0efd`, `button.body.padding.top` sizes [regular])
    button_padding_top: 4.0,
    // `button.border.padding.bottom`: 4, the same (measured, the same run, geometry.toml
    // `geometry.push.regular-plain.padding_bottom`; `docs/facts/macos/button.toml` on `v0.8.0-rc1`
    // at `78ee0efd`, `button.body.padding.bottom` sizes [regular])
    button_padding_bottom: 4.0,
    // `button.border.padding.left`, `button.border.padding.right`: platform-facts.md (§2.3): the
    // title rect [12, 4, 41, 16] in the 65 x 24 bezel (probe), from its outer edge, an image's box
    // too (measured, measured/macos-rows.md MAC-61.1)
    button_padding_horizontal: 12.0,
    button_icon_inset: None,
    // `button.icon_text_gap`: 2 (measured, macos.md 5, measured/macos-rows.md MAC-61.1)
    button_icon_text_gap: 2.0,
    // `checkbox.indicator` shadows: platform-facts.md (§2.5): none (measured), checked too
    checked_shadow_unfitted: false,
    // `checkbox.indicator_width`: platform-facts.md (§2.5): imageRectForBounds 16 x 16 (probe)
    checkbox_indicator_width: 16.0,
    // `checkbox.indicator.corners`: 5.5, the box's edge fitted (measured, macos.md 2, fits.md C2)
    checkbox_corner_radius: 5.5,
    // `checkbox.label_gap`: platform-facts.md (§2.5): the title rect starts 6 after the image rect
    // (probe)
    checkbox_label_gap: 6.0,
    // `checkbox.radio_dot_diameter`: platform-facts.md (§2.5): macOS 26: the selected radio's dot,
    // 5 (measured, os-probe run 40348854007,
    // os-probe-macos-26/renders/aqua/radio-regular-on@2x.png, in a window that is not key)
    radio_dot_diameter: 5.0,
    // `checkbox.indicator`, `checkbox.checkmark`, `radio.dot` in the other control sizes: boxes of
    // 12, 14 and 18, the mark's stroke 1.55, 1.85 and 2.25, the dot 4, 5 and 5 (measured,
    // macos.md E48, measured/macos-rows.md MAC-RDS-1.8), the box's corners 3.5, 4.5 and 6.5
    // (fits.md C2)
    // The extra large box is 18 too (measured, measured/macos-rows.md MAC-62.10); its corners and
    // its mark were not read
    check_sizes: &[
        CheckSize {
            size: ControlSize::Mini,
            width: 12.0,
            corner_radius: Some(3.5),
            mark_stroke: Some(1.55),
            radio_dot: Some(4.0),
        },
        CheckSize {
            size: ControlSize::Small,
            width: 14.0,
            corner_radius: Some(4.5),
            mark_stroke: Some(1.85),
            radio_dot: Some(5.0),
        },
        CheckSize {
            size: ControlSize::Large,
            width: 18.0,
            corner_radius: Some(6.5),
            mark_stroke: Some(2.25),
            radio_dot: Some(5.0),
        },
        CheckSize {
            size: ControlSize::ExtraLarge,
            width: 18.0,
            corner_radius: None,
            mark_stroke: None,
            radio_dot: None,
        },
    ],
    // `marks.check`: fits.md M12, the points that fit with round corners
    check_mark: [[0.25, 0.545], [0.432, 0.755], [0.736, 0.293]],
    // `marks.mixed`: fits.md M13
    mixed_mark: [0.298, 0.438, 0.404, 0.125],
    mixed_mark_radius: 0.062,
    // `marks.arrow`: the combo box's arrow, fits.md M14, the points that fit with round corners,
    // in the square its ink fills in place of the fit's 16: (0.631 - 0.266) × 16 + the stroke's 1.5
    // = 7.34; so x at 0.75 / 7.34 = 0.102, 0.501 and 0.898, y at 0.298 and 0.702, half of
    // 0.185 × 16 to each side of the middle
    arrow_mark: [[0.102, 0.298], [0.501, 0.702], [0.898, 0.298]],
    // `input.field.corners`: 6 (measured, macos.md 106; fits.md C8)
    input_corner_radius: 6.0,
    // `input.field` focus ring width: measured/macos-rows.md F2F-3.2, its outer edge:
    // the text field's own focus ring, which its mouse-down brings: 4 px wide, from 1 px inside
    // the field's frame to 3 px outside it (offsets -1 … 2), on every side (measured, os-probe runs
    // 45231684209 and 45252258079, macOS 26, `*.pressed.text_field` `around_*`)
    input_focus_ring_width: 4.0,
    input_focus_ring_offset: -1.0,
    // `input.border.padding.top`, `input.border.padding.bottom`: 4, the title rect of the next
    // field's citation (probe; macos.md 37)
    input_padding_vertical: 4.0,
    // `input.border.padding.left`, `input.border.padding.right`: platform-facts.md (§2.4): the
    // title rect [4, 4, 152, 16] in the 160 x 24 field (probe), from its outer edge
    input_padding_horizontal: 4.0,
    // `input.border.shadow_enabled`: platform-facts.md (§2.4): no drop shadow (measured)
    input_shadow_enabled: false,
    // `input.min_height`: platform-facts.md (§2.4): NSTextField intrinsicContentSize 24 (probe)
    input_min_height: 24.0,
    // `input.field.min_size` in the other control sizes: 19, 22, 24 and 24 (measured, macos.md E48,
    // measured/macos-rows.md MAC-RDS-1.6, MAC-62.10); `input.field.corners` there: 4, 5 and the
    // regular one's 6 (fits.md C8), the extra large one's not read
    input_sizes: &[
        (ControlSize::Mini, 19.0, Some(4.0)),
        (ControlSize::Small, 22.0, Some(5.0)),
        (ControlSize::Large, 24.0, None),
        (ControlSize::ExtraLarge, 24.0, None),
    ],
    // `input.field.min_size`, `input.field.corners`, the search field's: 24 high, a capsule
    // (measured, measured/macos-rows.md MAC-CTL-5.1) in the continuous curve, cut at half the
    // height (fits.md C21)
    search_min_height: 24.0,
    search_corners: Corners {
        radius: CornerRadius::Pill,
        curve: CornerCurve::Continuous,
    },
    // `link.underline_enabled`: underlined (measured, macos.md 64, measured/macos-rows.md
    // TEXT-2.2)
    link_underline: true,
    // `list.highlight.corners`: 8 (measured, macos.md 110; fits.md C14); `sidebar.item.corners`:
    // the same radius, a circle's on macOS 26 (fits.md C15)
    list_highlight_radius: 8.0,
    // `list.header_height`: platform-facts.md (§2.15): NSTableHeaderView height 28, .fullWidth,
    // macOS 26 (probe 26)
    list_header_height: 28.0,
    // `list.header` stroke: 1 (macos.md E18; measured/macos-rows.md MAC-CTL-11.1)
    list_header_line_width: 1.0,
    // `*.pressed.table_row`, `*.pressed.source_list_row` (os-probe run 45198750893, macOS 26)
    row_selected_at_press: true,
    // `list.row_height`: platform-facts.md (§2.15): NSTableView rowHeight 24 (probe)
    list_row_height: 24.0,
    // `list.icon_size`, `list.icon_text_gap`, `list.icon_inset`: a box 16 wide, 21 from the list's
    // side, the text at 46, so 9 after it (measured, measured/macos-rows.md MAC-61.8)
    list_icon: RowIcon {
        size: 16.0,
        text_gap: 9.0,
        inset: Some(21.0),
    },
    // `sidebar.item` min_size: rows 32 high, AppKit's default row size (measured,
    // measured/macos-rows.md MAC-61.8)
    sidebar_row_height: 32.0,
    // `sidebar.item_icon` size, `sidebar.icon_text_gap`, `sidebar.icon_inset`: a box 20 wide, 19
    // from the list's side, which is 10 outside the item's, so 9 in, the text 7 after it
    // (measured, measured/macos-rows.md MAC-61.8)
    sidebar_icon: RowIcon {
        size: 20.0,
        text_gap: 7.0,
        inset: Some(9.0),
    },
    // `scrollbar.groove_width`: platform-facts.md (§2.8): scrollerWidth 17 in both modes (probe)
    scrollbar_groove_width: 17.0,
    // `scrollbar.overlay_mode`: platform-facts.md (§2.8): NSScroller.preferredScrollerStyle,
    // overlay on the probe's runner (probe)
    scrollbar_overlay: true,
    // `scrollbar.thumb.min_size`, legacy style: 11 in every state (measured, macos.md 24)
    scrollbar_legacy_thumb_width: 11.0,
    // `scrollbar.thumb.min_size`, overlay style: 6 at rest, 11 hovered and held (measured, macos.md
    // 24, measured/macos-rows.md MAC-CTL-10.1); a recording shows it stay 6 under a resting pointer,
    // for a cause not known (MAC-64.10)
    scrollbar_overlay_thumb_width: 6.0,
    scrollbar_overlay_active_thumb_width: 11.0,
    // `scrollbar.thumb.margin`, towards the view's edge: 3: the columns 8 to 13 of 17 at rest
    // (measured, measured/macos-rows.md MAC-CTL-10.1), the track's own place hovered and in the
    // legacy style (MAC-60.46), which is 3 to 13 of 17 (MAC-CTL-10.3)
    scrollbar_thumb_margins: [3.0; 2],
    // `scrollbar.track_painted_width`, `scrollbar.track.corners`, `scrollbar.track.margin`: 11 wide
    // with rounded ends, each 3 from its end of the view, in the overlay style too (measured,
    // measured/macos-rows.md TEXT-1.2, MAC-60.52)
    scrollbar_track_painted_width: Some(11.0),
    scrollbar_track_corners: Corners::pill(),
    scrollbar_track_end_margin: Some(3.0),
    // the knob's whole rect is drawn, 20 of 20 (measured, measured/macos-rows.md MAC-CTL-10.3)
    scrollbar_thumb_end_margin: None,
    // `tooltip.panel.corners`: square (measured, measured/macos.md A29, measured/macos-rows.md
    // MAC-31.1; fits.md C17)
    tooltip_corner_radius: 0.0,
    // `tooltip.panel.padding`, above and below the text: 2 (macos.md 68; EVENTS-2.2)
    tooltip_padding_vertical: 2.0,
    // `tooltip.panel.padding`, left and right: 4, the panel as wide as macOS 15's about the same
    // texts (derived, measured/macos-rows.md MAC-60.13)
    tooltip_padding_horizontal: 4.0,
    // `tooltip.max_width`: the text wraps at 247 (measured, measured/macos.md R12,
    // measured/macos-rows.md MAC-42.1), with the padding of 4 on each side 255
    tooltip_max_width: 255.0,
    // `tooltip.font.size`: platform-facts.md (§2.7): toolTipsFontOfSize: 11, probe
    tooltip_font_size_pt: 11.0,
    // `window.title_bar_font.weight`: platform-facts.md (§2.2): titleBarFontOfSize:, weight trait
    // 0.4 (probe)
    title_bar_font_weight: 700,
    // `segmented_control.label`, `tab.label`, `toolbar.button_label`, `window.title`, `input.text`,
    // baseline: 5, the font's own; `menu.section_label`: 6 (measured, measured/macos-rows.md
    // MAC-60.7)
    bar_baseline: 5.0,
    input_baseline: 5.0,
    menu_heading_baseline: 6.0,
    // `window.title_bar.min_size`: 32 (measured, measured/macos-rows.md F2W-1.2)
    title_bar_height: 32.0,
    // `window.title_bar.stroke`: the line is the bar's last row (measured,
    // measured/macos-rows.md MAC-58.26, MAC-60.12)
    title_bar_line_align: StrokeAlign::Inside,
    // `window.title_align`: after the three buttons (measured, macos.md E14,
    // measured/macos-rows.md F2W-3.2)
    title_align: TitleAlign::Start,
    // `window.caption_button` min_size, margin: circles 14 across and 23 apart, the first 9 from
    // the window's leading edge and from its top (measured, macos.md E15, measured/macos-rows.md
    // F2W-2.2)
    caption_button_diameter: 14.0,
    caption_button_gap: 9.0,
    // `window.caption_icon.size`: a cross of 8 x 8, a bar of 8 x 2 and two triangles in a box of
    // 6 x 6 (measured, measured/macos-rows.md MAC-64.12)
    caption_marks: [8.0, 8.0, 6.0],
    // (measured, measured/macos-rows.md MAC-62.13)
    sidebar_line_all_round: true,
    // `slider.track_height`: platform-facts.md (§2.9): barRectFlipped 6 high (probe)
    slider_track_height: 6.0,
    // `slider.thumb.min_size`: platform-facts.md (§2.9): the knob is a 20 x 16 capsule (probe)
    slider_thumb: [20.0, 16.0],
    // held it turns into a clear lens of 25 x 20, which the model has no part for: it stays as at
    // rest (measured, measured/macos-rows.md MAC-64.1);
    // `slider.thumb`, `slider.track` in the other control sizes (measured, measured/macos-rows.md
    // MAC-64.28)
    slider_sizes: &[
        (ControlSize::Mini, [16.0, 12.0], 4.0),
        (ControlSize::Small, [18.0, 14.0], 4.0),
        (ControlSize::Large, [24.0, 20.0], 6.0),
        (ControlSize::ExtraLarge, [24.0, 20.0], 6.0),
    ],
    // `slider.thumb(DISABLED).shadows`, `switch.thumb(DISABLED).shadows` (measured,
    // measured/macos-rows.md MAC-63.9)
    disabled_knobs_halved: false,
    // `slider.tick_mark_length`: platform-facts.md (§2.9): rectOfTickMarkAtIndex 2 x 2 (probe)
    slider_tick_length: 2.0,
    // `slider.tick.margin`: 3 from the groove (measured, measured/macos-rows.md MAC-61.13)
    slider_tick_margin: Some(3.0),
    // `progress_bar.fill.min_size`: 4 wide at the value 0 (measured, measured/macos-rows.md
    // MAC-CTL-9.4)
    progress_bar_cap_width: 4.0,
    // `progress_bar.track_height`: platform-facts.md (§2.10): 8 (measured,
    // renders/aqua/progress_bar-regular@2x.png in light, renders/darkAqua/progress_bar-regular@2x.png
    // in dark)
    progress_bar_track_height: 8.0,
    // `progress_bar.track`, `progress_bar.fill` in the other control sizes: 6, the large ones' 8 as
    // the regular one's (measured, measured/macos-rows.md MAC-64.28)
    progress_bar_sizes: &[(ControlSize::Mini, 6.0), (ControlSize::Small, 6.0)],
    // `progress_bar.indeterminate_period_ms`: 1900 (measured, measured/macos.md R4,
    // measured/macos-rows.md MAC-49.1)
    progress_bar_period_ms: 1900,
    // `progress_bar.indeterminate_motion`: the fill grows from one end and shrinks into the other
    // (measured, macos.md E50, measured/macos-rows.md MAC-49.1)
    progress_bar_slide: None,
    // `progress_bar.indeterminate_rest_ms`: 122 (measured, measured/macos-rows.md MAC-49.1): a dot
    // of 4 at each end for about 95 to 150 ms, here the middle
    progress_bar_rest_ms: 122,
    // `progress_bar.border.padding.top`, `progress_bar.border.padding.bottom`: the fill covers the
    // track (measured, macos.md 76)
    progress_bar_padding_vertical: 0.0,
    // `progress_bar.border.padding.left`, `progress_bar.border.padding.right`: platform-facts.md
    // (§2.10): 0; 0 (measured, macOS 26.6.2), the fill starts in the track's first column and
    // covers its rows
    progress_bar_padding_horizontal: 0.0,
    // `progress_bar.border.shadow_enabled`: platform-facts.md (§2.10): no shadow (measured)
    progress_bar_shadow_enabled: false,
    // `splitter.divider_color`: NSSplitView.dividerColor: clear with the thick style (macos.md 77)
    splitter_divider: srgb8(0x0000_0000),
    // `splitter.divider_width`: platform-facts.md (§2.17): NSSplitView's default .thick divider,
    // dividerThickness 9 (probe), dividerColor clear
    splitter_divider_width: 9.0,
    // `spinner.diameter`: platform-facts.md (§2.23): sizeToFit 32 regular, 10 mini (probe)
    spinner_diameter: 32.0,
    // `spinner.min_diameter`: platform-facts.md (§2.23): the mini one's 10 (probe)
    spinner_min_diameter: 10.0,
    // `menu.row_height`: 24 (measured, measured/macos.md A28, measured/macos-rows.md MENUS-2.1)
    menu_row_height: 24.0,
    // `menu.icon_text_gap`: 4 (measured, measured/macos.md R18, measured/macos-rows.md MAC-46.1)
    menu_icon_text_gap: 4.0,
    // `menu.icon_size`: 14 (measured, macos.md E22, measured/macos-rows.md MAC-46.1)
    menu_icon_size: 14.0,
    // `menu.panel.corners`: 12 (measured, measured/macos.md R1, measured/macos-rows.md MENUS-1.3;
    // fits.md C6)
    menu_corner_radius: 12.0,
    // `menu.item.corners`: 7, a circle's (measured, measured/macos.md A28,
    // measured/macos-rows.md MENUS-3.1; fits.md C13)
    menu_item_radius: 7.0,
    // `menu.border.padding.top`, `menu.border.padding.bottom`: 4, the row's 24 about the text's 16
    // (macos.md 81)
    menu_padding_vertical: 4.0,
    // `menu.border.padding.left`, `menu.border.padding.right`: 9: the label's ink begins 2 further
    // from the panel's edge than macOS 15's (measured, measured/macos-rows.md MENUS-2.4), whose
    // label stands at 12, and the item's box at 5
    menu_padding_horizontal: 9.0,
    // `menu.check_column`: the mark's ink 10 from the panel's edge, so 5 inside the item's box,
    // and every label 6 further in (measured, measured/macos.md A4, measured/macos-rows.md
    // MENUS-4.2); derived: in the square of 16 the ink begins at 0.25 * 16 - 1 = 3 (fits.md M12),
    // so the square 2 inside the item's box
    menu_check_column: [2.0, 6.0],
    // `menu.separator.margin`: 16 (measured, measured/macos-rows.md MENUS-4.8)
    menu_separator_inset: 16.0,
    // `menu.submenu_arrow.stroke_width`: 1.8, its ends round (measured, measured/macos-rows.md
    // MAC-65.24; on macOS 27 too, MAC-68.11)
    menu_submenu_arrow_stroke: 1.8,
    // `timings.menu_hover_open_ms`: 221, the earliest of the openings read (measured, macos.md
    // E16, measured/macos-rows.md MENUS-6.1)
    menu_hover_open_ms: 221,
    // `timings.menu_linger_ms`: 116 after the button goes up (measured, measured/macos-rows.md
    // MAC-60.32)
    menu_linger_ms: 116,
    // `tab.min_height`: 24 (measured, macos.md 83)
    tab_min_height: 24.0,
    // `tab.tab.corners`: 6 in the continuous curve, the selected segment's, the two drawn alike
    // (measured, measured/macos-rows.md MAC-60.19, MAC-RDS-2.2; fits.md C10, C11)
    tab_corners: Corners::continuous(6.0),
    // `tab.tab.focus`: the ring, 4 wide, 1 outside the tab, so from 3 inside it (measured,
    // measured/macos-rows.md MAC-63.11)
    tab_ring_offset: -3.0,
    // `tab.border.padding.top`, `tab.border.padding.bottom`: 4, the tab's 24 about the text's 16
    // (macos.md 85)
    tab_padding_vertical: 4.0,
    // `tab.border.padding.left`, `tab.border.padding.right`: 12 (measured, macos.md 85)
    tab_padding_horizontal: 12.0,
    // `tab.tab(SELECTED)`: on the accent, lettered white: #0077f9 / #077dff on the default accent
    // (`*.normal.tab_One`, os-probe run 45252258079, macOS 26), #db373c / #ff575b on the red one,
    // the checked check box's fill under each (`*.normal.tab_One`, `*.normal.checkbox_on` `fill`,
    // `label`, os-probe run 45345116763, macOS 26, `controls-accent`)
    tab_selected_on_accent: true,
    // `toolbar.button.corners`: a capsule, half the 36 px height (the on toggle's box fits
    // 17.75–18.0 px at every corner; the image-only button draws a capsule too, 39 x 36 px;
    // measured, os-probe run 45634379188, macOS 26,
    // `toolbar_bezel_fitted-toolbar_states_sheet.toml`, `*.normal.toolbar_toggle_on` `box`,
    // `corner_*`, `*.normal.toolbar_image` `box`), in the continuous curve, which is nearer over
    // the whole corner, rms 1.97 to the circle's 2.46 of 52; the corner's short side alone is
    // nearer to the circle (fits.md C20)
    toolbar_button_corners: Corners {
        radius: CornerRadius::Pill,
        curve: CornerCurve::Continuous,
    },
    // `toolbar.button.min_size`: 36 (measured, macos.md E21, measured/macos-rows.md MAC-17.1)
    toolbar_button_min_height: 36.0,
    // `toolbar.button.padding`, left and right: 8, beside a title and beside an image alone
    // (measured, measured/macos-rows.md MAC-60.59)
    toolbar_button_padding_horizontal: 8.0,
    // `toolbar.image_button_width`: at least 36; above it macOS 26 takes the image and 8 on either
    // side, which the preset's image of 20 makes the 36 (measured, measured/macos-rows.md MAC-63.4,
    // MAC-60.59)
    toolbar_image_button_width: Some(36.0),
    // `toolbar.item_gap`: 8 between two bodies; `toolbar.bar.padding.left`, `.top`, `.bottom`: 8
    // each, the button of 36 in the bar of 52 (measured, measured/macos-rows.md MAC-61.11)
    toolbar_item_gap: 8.0,
    toolbar_padding_vertical: 8.0,
    toolbar_padding_start: 8.0,
    // `toolbar.bar.padding.right`: 8, on macOS 27 too (measured, measured/macos-rows.md MAC-60.60)
    toolbar_padding_end: 8.0,
    // `switch.track_width`: platform-facts.md (§2.21): NSSwitch intrinsicContentSize 54 x 24 (probe)
    switch_track_width: 54.0,
    // `switch.track_height`: NSSwitch intrinsicContentSize 54 x 24 (probe; macos.md 87)
    switch_track_height: 24.0,
    // `switch.track_radius`: platform-facts.md (§2.21): half the track's height, a pill (the
    // render's ends are round)
    switch_track_radius: 12.0,
    // `switch.thumb.min_size`: platform-facts.md (§2.21): a capsule of 32 x 20 (measured,
    // measured/macos-rows.md MAC-62.11)
    switch_thumb: [32.0, 20.0],
    // `switch.track`, `switch.thumb` in the other control sizes: 36 x 16, 44 x 20, 64 x 28 and
    // 80 x 36 with knobs of 21 x 14, 26 x 16, 38 x 24 and 47 x 30 (measured,
    // measured/macos-rows.md MAC-62.11, MAC-RDS-1.9)
    switch_sizes: &[
        (ControlSize::Mini, [36.0, 16.0], [21.0, 14.0]),
        (ControlSize::Small, [44.0, 20.0], [26.0, 16.0]),
        (ControlSize::Large, [64.0, 28.0], [38.0, 24.0]),
        (ControlSize::ExtraLarge, [80.0, 36.0], [47.0, 30.0]),
    ],
    // `switch.on_mark`: measured/macos-rows.md MAC-53.2, MAC-56.3, MAC-63.8 (measured): 2 x 8 with
    // round ends, at x 11 of the switch's frame, which is the track; on a disabled switch too
    switch_on_mark: SwitchBar {
        size: [2.0, 8.0],
        corner_radius: 1.0,
        left: 11.0,
        when_disabled: true,
    },
    // `switch.off_mark`, macOS 27's too: a line of 1.5, 9 from the track's end, on a disabled
    // switch too (measured, measured/macos-rows.md MAC-63.8, MAC-65.44)
    switch_off_mark: SwitchRing {
        line: 1.5,
        right: 9.0,
        when_disabled: true,
    },
    // `switch.thumb.transition`: a spring without a delay that passes its rest and is set on it in
    // one frame, 278 to 294 ms after it began (measured, measured/macos-rows.md MAC-60.40)
    switch_thumb_transition: Transition {
        duration_ms: 283,
        delay_ms: 0,
        timing: Timing::Spring {
            mass: 1.0,
            stiffness: 194.96,
            damping: 20.11,
        },
    },
    // `switch.track.transition`: easeInEaseOut to off, the default function to on, each without a
    // delay (measured, measured/macos-rows.md MAC-60.55: the recordings show no difference between
    // macOS 26 and 27)
    switch_track_transitions: [
        Transition {
            duration_ms: 268,
            delay_ms: 0,
            timing: EASE_IN_EASE_OUT,
        },
        Transition {
            duration_ms: 248,
            delay_ms: 0,
            timing: DEFAULT_CURVE,
        },
    ],
    // `dialog.panel.corners`: 26 (measured, measured/macos.md R1, measured/macos-rows.md MAC-18.8;
    // fits.md C5)
    dialog_corner_radius: 26.0,
    // `popover.panel.corners`: 21 (measured, measured/macos.md R1, measured/macos-rows.md MAC-18.9;
    // fits.md C7)
    popover_corner_radius: 21.0,
    // `popover.arrow.min_size`: base 24 along one edge and 25 along the other, depth 10 (measured,
    // measured/macos.md A30, measured/macos-rows.md MAC-18.10)
    popover_arrow: [24.0, 10.0],
    // `popover.panel.transition`, `popover.exit_transition` under Reduce Motion: there and gone at
    // once (measured, measured/macos-rows.md MAC-60.34)
    popover_reduced_motion: AT_ONCE,
    dialog_button_radius: None,
    // `dialog.icon_size`: 64 (measured, macos.md 28, measured/macos-rows.md F2D-2.1)
    dialog_icon_size: 64.0,
    // `dialog.button_order`: platform-facts.md (§2.22): the default button rightmost
    dialog_button_order: DialogButtonOrder::PrimaryRight,
    // `dialog.text_align`: leading with an informative text, centred with the message alone
    // (measured, macos.md E13, measured/macos-rows.md F2D-3.3)
    dialog_text_align: DialogTextAlign::StartWithBody,
    // `dialog.button_stack_cancel_gap`: Cancel 6 after the others, as they are among themselves
    // (measured, measured/macos-rows.md F2D-2.4)
    dialog_button_stack_cancel_gap: None,
    // `group_box.title_padding`, macOS 27's too: 11 from the body's left edge, the title's line
    // ending 2 below the body's top, -2 (measured, measured/macos-rows.md MAC-61.2, MAC-CTL-13.2)
    group_box_title: [11.0, -2.0],
    // `dialog.scrim_transition`: linear in 271 (measured, measured/macos-rows.md MAC-60.37)
    dialog_scrim_ms: 271,
    // `dialog.title_font` size and weight: 13 at 700 (measured, macos.md 93, measured/macos-rows.md
    // F2D-3.1)
    alert_title_size_pt: 13.0,
    alert_title_weight: 700,
    // `dialog.body_font.size`: 13 (measured, macos.md E2, measured/macos-rows.md F2D-3.2)
    alert_body_size_pt: 13.0,
    // `combo_box.min_height`: platform-facts.md (§2.24): NSPopUpButton intrinsicContentSize 24
    // (probe)
    combo_min_height: 24.0,
    // `combo_box.border.padding.top`: 4, the regular bordered pop-up's alignment rect to its title
    // rect (measured, os-probe run 41195846264, macOS 26, controls.toml
    // `controls.main.aqua.regular.pop_up_button.padding_top`, darkAqua the same;
    // `docs/facts/macos/combo_box.toml` on `v0.8.0-rc1` at `78ee0efd`, `combo_box.body.padding.top`
    // sizes [regular])
    combo_padding_top: 4.0,
    // `combo_box.border.padding.bottom`: 4, the same (measured, the same run, controls.toml
    // `controls.main.aqua.regular.pop_up_button.padding_bottom`, darkAqua the same;
    // `docs/facts/macos/combo_box.toml` on `v0.8.0-rc1` at `78ee0efd`,
    // `combo_box.body.padding.bottom` sizes [regular])
    combo_padding_bottom: 4.0,
    // `combo_box.border.padding.left`: platform-facts.md (§2.24): the title rect [12, 4, 41, 16] in
    // the 89 x 24 frame (probe), from its outer edge; the right side holds the arrow
    combo_padding_left: 12.0,
    // `combo_box.field.padding.right`, `arrow_inset`, `text_end_room`: a title too long ends 15
    // before the arrows' square, which ends 5 from the edge, the button 36 wider than its text at
    // that end (measured, measured/macos-rows.md MAC-61.3); `combo_box.edit_arrow_inset`: 8, the
    // arrow in the middle of its button, 24 wide and 4 from the edge (derived, MAC-61.4)
    combo_padding_right: 15.0,
    combo_arrow_inset: 5.0,
    combo_text_end_room: 36.0,
    combo_edit_arrow_inset: 8.0,
    // `combo_box.chevron_shape`, `combo_box.chevron.stroke_width`: fits.md M16, the points that
    // fit with round corners
    combo_chevron: [
        [[0.298, 0.441], [0.478, 0.268], [0.658, 0.441]],
        [[0.298, 0.656], [0.478, 0.828], [0.658, 0.656]],
    ],
    combo_chevron_round: true,
    combo_chevron_stroke: 1.44,
    combo_arrow_square: None,
    // `combo_box.edit_chevron`: fits.md M14, its ink's width, (0.631 - 0.266) × 16 + 1.5 = 7.34,
    // and its stroke
    combo_edit_chevron: [7.34, 1.5],
    // `combo_box.edit_field.corners`: 6, 6, 6 and 7, as the mini and the small one are drawn 24 high
    // (fits.md C8)
    combo_edit_radii: [6.0, 6.0, 6.0, 7.0],
    // `segmented_control.segment_height`: platform-facts.md (§2.25): intrinsicContentSize 24 high,
    // the alignment rect (probe)
    segment_height: 24.0,
    // `segmented_control.segment.min_size`, `segmented_control.track.corners` in the other control
    // sizes: 16, 20, 28 and 36 high (measured, macos.md E48, measured/macos-rows.md MAC-RDS-1.4,
    // MAC-62.10), the continuous curve of 4, 5 and 14 (fits.md C9, C10), which stands over the
    // circles of 3.875 and 4.875 in macos.md E48 and MAC-RDS-2.2, and half the 36, 18 (MAC-62.10)
    segment_sizes: &[
        (ControlSize::Mini, 16.0, Some(4.0)),
        (ControlSize::Small, 20.0, Some(5.0)),
        (ControlSize::Large, 28.0, Some(14.0)),
        (ControlSize::ExtraLarge, 36.0, Some(18.0)),
    ],
    // `segmented_control.separator_width`: 1 (measured, macos.md 95)
    segment_separator_width: 1.0,
    // `segmented_control.separator.min_size`: 14 high (measured, macos.md 95, E28)
    segment_separator_height: 14.0,
    // `segmented_control.segment.padding`: 4 above and below the line of 16, 10 at the sides
    // (measured, measured/macos-rows.md MAC-61.6)
    segment_padding_vertical: 4.0,
    segment_padding_horizontal: 10.0,
    // `segmented_control.border.shadow_enabled`: platform-facts.md (§2.25): no shadow (measured)
    segmented_shadow_enabled: false,
    // `card.border.padding.top`, `card.border.padding.bottom`: NSBox.contentViewMargins: "By
    // default, these are both 5.0" (macos.md 96)
    card_padding_vertical: 5.0,
    // `card.border.padding.left`, `card.border.padding.right`: platform-facts.md (§2.26):
    // NSBox.contentViewMargins, "By default, these are both 5.0" (API); on macOS 26 the same,
    // inferred from the current page, which is not versioned and makes no macOS 26 statement; the
    // box's fill and border are not published (§2.26 background_color, ❓), so the card's fill
    // stays inherited
    card_padding_horizontal: 5.0,
    // `card.container.corners`: NSBox's corners, 12.0–12.25 px by the half-coverage edge fit on
    // all four corners (measured, os-probe runs 45198750893 and 45217592058, macOS 26,
    // `*.normal.box` `corner_edge_*`; no stroke, so the fit's reference is the fill's alpha 8/255),
    // and 12 as the continuous curve (fits.md C16)
    card_corner_radius: 12.0,
    // `card.container.stroke`: none drawn (`card_border`)
    card_border_width: None,
    // `expander.arrow_side`: platform-facts.md (§2.27): the HIG's disclosure triangle points in
    // from the leading edge
    expander_arrow_side: ArrowSide::Leading,
    // `expander.border.shadow_enabled`: no macOS 26 source (platform-facts.md): macos-monterey's
    // value; the inherited defaults.border.shadow_enabled would be the wrong kind
    expander_shadow_enabled: false,
    // `calendar.popup.corners`, macOS 27's too: 5, fitted to its body (measured,
    // measured/macos-rows.md MAC-63.2, MAC-65.43)
    calendar_panel_radius: 5.0,
    // `timings.drag_threshold_px`, `timings.drag_rule`: 3, as a move of 4 starts the drag, along
    // either axis: (3, 3) starts none (measured, measured/macos-rows.md MAC-62.5)
    drag_threshold_px: 3.0,
    drag_rule: Some(DragRule::PerAxis),
    motions: Motions {
        // `timings.scrollbar_auto_hide_ms`, `scrollbar.hide_transition`: 500, read from 489 to 503
        // after the last event, and 250 (measured, measured/macos-rows.md MAC-64.10)
        scrollbar_auto_hide_ms: 500,
        scrollbar_hides: Transition {
            duration_ms: 250,
            delay_ms: 0,
            timing: EASE_IN_EASE_OUT,
        },
        // `scrollbar.thumb.transition`, `toolbar.button.transition`: at once (measured,
        // measured/macos-rows.md MAC-64.11, MAC-64.5)
        scrollbar_legacy_thumb: AT_ONCE,
        toolbar_button_hovered: None,
        // `slider.active_track.transition`, `window.caption_button.transition`: at once (measured,
        // measured/macos-rows.md MAC-64.3, MAC-64.13); the knob is a lens (MAC-64.1)
        slider_fills: AT_ONCE,
        slider_knob: None,
        caption_button: AT_ONCE,
        // `progress_bar.fill.transition` (measured, measured/macos-rows.md MAC-64.2)
        progress_advances: Transition {
            duration_ms: 500,
            delay_ms: 0,
            timing: EASE_IN_EASE_OUT,
        },
        // `timings.tooltip_linger_ms`, `tooltip.exit_transition`: 265, read from 260 to 270 after
        // the pointer left a tip that had stood for 3.4 s, 540 to 600 one of half a second, and ten
        // steps of 0.1 in 500 (measured, measured/macos-rows.md MAC-64.7)
        tooltip_linger_ms: 265,
        tooltip_goes: Transition {
            duration_ms: 500,
            delay_ms: 0,
            timing: Timing::Linear,
        },
    },
};

/// `macos-golden-gate`'s constants: `macos-tahoe`'s but for what macOS 27 was
/// read to draw otherwise (measured/macos-rows.md, MAC-56.1 to MAC-59.5).
const GOLDEN_GATE: Generation = Generation {
    preset: Preset::MacosGoldenGate,
    light: GOLDEN_GATE_LIGHT,
    dark: GOLDEN_GATE_DARK,
    light_increased: contrast::GOLDEN_GATE_LIGHT,
    dark_increased: contrast::GOLDEN_GATE_DARK,
    accents: accents::golden_gate,
    shows_borders: true,
    // macOS 26's, read alike: every control size, the knobs (measured/macos-rows.md MAC-65.13,
    // MAC-66.11) and their shadow on a disabled control (MAC-65.46), a disabled list (MAC-66.8)
    // and legacy scroller (MAC-65.12, MAC-66.9), an outline view (MAC-65.49 to MAC-65.52)
    //
    // `tab.tab.focus`: round the chosen tab's raised shape and centred on its edge, 2 out and 2 in
    // (measured, measured/macos-rows.md MAC-65.48)
    tab_ring_offset: -2.0,
    // `timings.drag_threshold_px`: 4, where a drag starts on macOS 15 and 26 along one axis
    // (macos.md E16); on 27 neither that nor how a move along both counts was read
    // (measured/macos-rows.md MAC-66.5)
    drag_threshold_px: 4.0,
    drag_rule: None,
    // `window.caption_icon.size`: a cross of 8 x 8, a bar of 9 x 3 and two triangles in a box of
    // 7 x 7 (measured, measured/macos-rows.md MAC-67.14)
    caption_marks: [8.0, 9.0, 7.0],
    motions: Motions {
        // `timings.scrollbar_auto_hide_ms`, `scrollbar.hide_transition`: 493 in the mean, read from
        // 489 to 497 after the last event, and 250 (measured, measured/macos-rows.md MAC-67.12)
        scrollbar_auto_hide_ms: 493,
        scrollbar_hides: Transition {
            duration_ms: 250,
            delay_ms: 0,
            timing: EASE_IN_EASE_OUT,
        },
        // `scrollbar.thumb.transition`, `toolbar.button.transition` as the pointer comes: at once
        // (measured, measured/macos-rows.md MAC-67.13, MAC-67.5); as it is held,
        // `SchemeColors::toolbar_button_held`
        scrollbar_legacy_thumb: AT_ONCE,
        toolbar_button_hovered: None,
        // `slider.active_track.transition`: 90, the middle of the 50 to 130 read both ways by film,
        // which no one curve fitted; the line is chosen (measured/macos-rows.md MAC-67.3)
        slider_fills: Transition {
            duration_ms: 90,
            delay_ms: 0,
            timing: Timing::Linear,
        },
        // (measured, measured/macos-rows.md MAC-67.1)
        slider_knob: None,
        // `window.caption_button.transition`: 130, the middle of the 100 to 160 read as it is held,
        // of which a part is there at once; it goes within 100 to 350. Its curve was not read, the
        // line is chosen (measured/macos-rows.md MAC-67.15)
        caption_button: Transition {
            duration_ms: 130,
            delay_ms: 0,
            timing: Timing::Linear,
        },
        // `progress_bar.fill.transition`: to a greater and to a smaller value (measured,
        // measured/macos-rows.md MAC-67.2)
        progress_advances: Transition {
            duration_ms: 500,
            delay_ms: 0,
            timing: EASE_IN_EASE_OUT,
        },
        // `timings.tooltip_linger_ms`, `tooltip.exit_transition`: 250 in the mean, read from 230 to
        // 260 after the pointer left a tip that had stood for 3.5 s, and ten steps of 0.1 in 500
        // (measured, measured/macos-rows.md MAC-67.9)
        tooltip_linger_ms: 250,
        tooltip_goes: Transition {
            duration_ms: 500,
            delay_ms: 0,
            timing: Timing::Linear,
        },
    },
    // `list.header` stroke: two rows, in light both #e5e5e5 (measured, measured/macos-rows.md
    // MAC-58.52); in dark each has its colour, `SchemeColors::list_header_line_above`
    list_header_line_width: 2.0,
    // `list.selects_at_press`, `sidebar.selects_at_press`: a held row is drawn as at rest and is
    // selected after the click (measured, measured/macos-rows.md MAC-57.22)
    row_selected_at_press: false,
    // `tooltip.panel.corners`: 5, read in light (measured, measured/macos-rows.md MAC-58.40;
    // MAC-56.6 with Reduce Transparency on); circle and curve are not told apart (fits.md C18)
    tooltip_corner_radius: 5.0,
    // `tooltip.panel.padding`, above and below the text: 3, one more on each side than macOS 26's
    // 2 (measured, measured/macos-rows.md MAC-58.39, MAC-56.6, EVENTS-2.2)
    tooltip_padding_vertical: 3.0,
    // `menu.check_column`: the mark's ink 13 from the panel's edge, so 8 inside the item's box,
    // and every label 12 further in (measured, measured/macos-rows.md MAC-58.20); the mark is
    // macOS 26's (MAC-58.49), so its square begins 3 before the ink, at 5
    menu_check_column: [5.0, 12.0],
    // `dialog.text_align`: centred with the message alone and with an informative text of one
    // line, leading with one of two or more and with an accessory field or the suppression box
    // (measured, measured/macos-rows.md MAC-65.40, MAC-58.8)
    dialog_text_align: DialogTextAlign::StartWithContent { body_lines: 2 },
    // `segmented_control.segment.padding.left`, `.right`: 12 (measured, measured/macos-rows.md
    // MAC-61.6)
    segment_padding_horizontal: 12.0,
    // `dialog.scrim_transition`: linear in 251 (measured, measured/macos-rows.md MAC-60.37)
    dialog_scrim_ms: 251,
    // `timings.menu_linger_ms`: 125 after the button goes up (measured, measured/macos-rows.md
    // MAC-60.32)
    menu_linger_ms: 125,
    // `tab.tab.padding`, left and right: 14, as three tabs are 172 wide where macOS 26's, each
    // padded 12, are 160 (measured, measured/macos-rows.md MAC-57.8)
    tab_padding_horizontal: 14.0,
    // `tab.tab.corners`: 4, read in light (measured, measured/macos-rows.md MAC-60.48); circle and
    // curve are not told apart (fits.md C12)
    tab_corners: Corners::uniform(4.0),
    tab_selected_on_accent: false,
    // `window.title_bar.min_size`: 33, the bar's 32, as on macOS 26, and the line's 1 (measured,
    // measured/macos-rows.md MAC-58.26)
    title_bar_height: 33.0,
    // `window.title_bar.stroke`: the line is the first row below the 32 (measured,
    // measured/macos-rows.md MAC-58.26)
    title_bar_line_align: StrokeAlign::Outside,
    // `toolbar.button.padding`, left and right: 12, beside a title; with an image alone the button
    // is a circle of 36 (measured, measured/macos-rows.md MAC-57.16, MAC-60.59)
    toolbar_button_padding_horizontal: 12.0,
    // `toolbar.image_button_width`: 36, the least, as 6 on either side of this preset's image of 20
    // are 32 (measured, measured/macos-rows.md MAC-65.39)
    toolbar_image_button_width: Some(36.0),
    // `input.field.min_size` in the other control sizes: macOS 26's 19, 22, 24 and 24 (measured,
    // macos.md E48, measured/macos-rows.md MAC-RDS-1.6, MAC-65.13); `input.field.corners` there: 4,
    // 5 and 7 (fits.md C8), the extra large's not fitted
    input_sizes: &[
        (ControlSize::Mini, 19.0, Some(4.0)),
        (ControlSize::Small, 22.0, Some(5.0)),
        (ControlSize::Large, 24.0, Some(7.0)),
        (ControlSize::ExtraLarge, 24.0, None),
    ],
    // `combo_box.edit_field.corners`: 4, 5, 6 and 7 (fits.md C8)
    combo_edit_radii: [4.0, 5.0, 6.0, 7.0],
    ..TAHOE
};

/// The font DPI a point size converts at: 72, "where a point is a pixel"
/// (0.7.2's `ResolutionContext::from_system` on macOS, `src/resolve/context.rs`;
/// spec §4, `Typography::font_dpi`: "72.0 Apple").
// No platform value: the unit's own definition, 72 points to an inch and a point to a pixel.
const FONT_DPI: f32 = 72.0;

/// The least contrast ratio of white text on an accent the application gives
/// ([`text_on_accent`]), the one Windows' preset asks of its text there
/// (spec §5, "Accent and gradients"; WCAG 2.2, SC 1.4.3, large text).
// No platform value: the crate's own least contrast, WCAG 2.2's 3:1.
const MIN_TEXT_ON_ACCENT_CONTRAST: f32 = 3.0;

/// The space between a switch's label and its track, on macOS 15 and 26: 8
/// (measured, os-probe run 45210835145, SwiftUI `Toggle` with
/// `.toggleStyle(.switch)`, `switch-label.toml` `[[item]] toggle_off`: the
/// item's fitting width 33 + 8 + the switch's; `measure.toml`
/// `layout_gap_host_pt` 8.0 on macOS 15).
// `switch.label_gap`: 8 (measured, os-probe run 45210835145, `switch-label.toml`, macOS 15 and 26)
const SWITCH_LABEL_GAP: f32 = 8.0;

/// The line height of the system font: 13 pt text stands in a line of 16
/// (`defaultLineHeightForFont` and a laid-out line on macOS 15 and 26, os-probe runs
/// 42215651196 and 41195846264; macos.md 53).
const LINE_HEIGHT: f32 = 16.0 / 13.0;

/// The line heights of the text styles caption1, headline, title1 and
/// largeTitle, in points, which no one multiplier gives: 13, 16, 26 and 32
/// (`preferredFontForTextStyle.*.plain.defaultLineHeightForFont` of the same
/// runs; macos.md 54, 114).
const CAPTION_LINE_PT: f32 = 13.0;
const HEADLINE_LINE_PT: f32 = 16.0;
const TITLE1_LINE_PT: f32 = 26.0;
const LARGE_TITLE_LINE_PT: f32 = 32.0;

/// The lines AppKit sets its UI font and its monospaced font in, each as the
/// font's size, the baseline below the line's top and the line's height;
/// several lines follow with nothing between them (measured,
/// measured/macos-rows.md MAC-60.6). The line of 26 is 32, as far as the next
/// line lies below it in the layout manager and in a text field alike; only a
/// field of one line is 31 high.
const FONT_LINES: [(f32, f32, f32); 5] = [
    (10.0, 10.0, 13.0),
    (11.0, 11.0, 14.0),
    (13.0, 13.0, 16.0),
    (22.0, 21.0, 26.0),
    (26.0, 25.0, 32.0),
];

/// How the family names AppKit reports for its own fonts begin:
/// `.AppleSystemUIFont`, and `.AppleSystemUIFontMonospaced`
/// (platform-facts.md (§1.1.1)).
const APPKIT_FAMILY: &str = ".AppleSystemUIFont";

/// How far below the middle of a token its text's baseline lies, in every
/// generation: 4.5, half a pixel above its font's (measured,
/// measured/macos-rows.md MAC-60.7).
const TAG_BASELINE: f32 = 4.5;

/// How long a caret shows and how long it is gone, half of each of its two
/// fades in either: 650 and 350 of 1000 ms, with no end of the blinking
/// (macos.md 31; measured/macos.md A19, A20; MAC-22.1).
const CARET_BLINK_ON_MS: u32 = 650;
const CARET_BLINK_OFF_MS: u32 = 350;

/// How long the caret fades at each edge of its blink, 100 to 133 ms read:
/// 120 (measured/macos.md A19; MAC-22.1).
const CARET_FADE_MS: u32 = 120;

/// The delay before a tooltip, 1500 ms, on macOS 15 and 26 (macos.md 32;
/// measured/macos.md A13; EVENTS-1.1). None hid within 30 s (EVENTS-1.2).
const TOOLTIP_SHOW_MS: u32 = 1500;

/// `NSEvent.doubleClickInterval`, 500 ms (macos.md E16; EVENTS-3.4).
const DOUBLE_CLICK_MS: u32 = 500;

/// `NSEvent.keyRepeatDelay`, 500 ms (macos.md E16; EVENTS-3.4).
const KEY_REPEAT_DELAY_MS: u32 = 500;

/// A change that is whole in the first frame that shows it, as the press and
/// the release of a push button, a check box, a radio button and a segment
/// (MAC-60.9, MAC-60.10).
const AT_ONCE: Transition = Transition {
    duration_ms: 0,
    delay_ms: 0,
    timing: Timing::Linear,
};

/// Core Animation's default function, which `CAMediaTimingFunctionName.default`
/// gives.
// `motion` timing: measured/macos-rows.md MAC-4.2: default (0.25, 0.1, 0.25, 1)
const DEFAULT_CURVE: Timing = Timing::CubicBezier(0.25, 0.1, 0.25, 1.0);

/// `CAMediaTimingFunctionName.easeInEaseOut`.
// `motion` timing: measured/macos-rows.md MAC-4.2: easeInEaseOut (0.42, 0, 0.58, 1)
const EASE_IN_EASE_OUT: Timing = Timing::CubicBezier(0.42, 0.0, 0.58, 1.0);

/// The focus ring as it comes, the curve through the three states AppKit
/// draws (measured, measured/macos-rows.md MAC-60.41).
const RING_COMES: Transition = Transition {
    duration_ms: 230,
    delay_ms: 0,
    timing: Timing::CubicBezier(0.42, 0.0, 1.0, 1.0),
};

/// How far outside its place the focus ring begins as it comes: a broad wash
/// that shrinks onto the control, its inner edge at the control throughout.
// `focus_ring.travel`: measured/macos-rows.md MAC-60.41, MAC-16.2 (measured), worked out: the outer
// edge lies 15.2 (1 − alpha)^2.69 out, and 10.7 (1 − alpha) is the straight way nearest to it at the
// two states the system draws before the last, alpha 0.11 and 0.55; the inner edge stays at the bezel
const RING_TRAVEL: FocusTravel = FocusTravel::new(10.7, 0.0);

/// A menu and the pop-up button's list as they close, Reduce Motion on or off
/// (measured, measured/macos-rows.md MAC-60.32).
const MENU_CLOSES: Transition = Transition {
    duration_ms: 236,
    delay_ms: 0,
    timing: DEFAULT_CURVE,
};

/// A popover as it opens, on the spring of its zoom, which its opacity
/// follows up to 1; within 0.0005 of its rest from 449 ms on (measured,
/// measured/macos-rows.md MAC-60.35).
const POPOVER_COMES: Transition = Transition {
    duration_ms: 449,
    delay_ms: 0,
    timing: Timing::Spring {
        mass: 1.0,
        stiffness: 385.5,
        damping: 31.42,
    },
};

/// A popover grows out of its arrow's tip and goes back into it, its size
/// equal to its opacity on the way (measured, measured/macos-rows.md
/// RUNA-2.3, RUNA-2.4, MAC-60.35).
const POPOVER_ENTRANCE_SCALE: f32 = 0.0;

/// A popover as it closes, on the spring of its zoom; its opacity is 0 from
/// 274 ms on (measured, measured/macos-rows.md MAC-60.35).
const POPOVER_GOES: Transition = Transition {
    duration_ms: 274,
    delay_ms: 0,
    timing: Timing::Spring {
        mass: 1.0,
        stiffness: 322.3,
        damping: 30.52,
    },
};

/// The size a sheet grows from, about its own middle (measured,
/// measured/macos-rows.md MAC-60.36).
const DIALOG_ENTRANCE_SCALE: f32 = 0.9;

/// A sheet's growth, without a delay, the best cubic Bézier curve through its
/// recordings: no curve of this kind fits within their error (measured,
/// measured/macos-rows.md MAC-60.37).
const DIALOG_COMES: Transition = Transition {
    duration_ms: 183,
    delay_ms: 0,
    timing: Timing::CubicBezier(0.921, 0.711, 0.381, 1.513),
};

/// A sheet's opacity as it comes, without a delay and ahead of its growth
/// (measured, measured/macos-rows.md MAC-60.37).
const DIALOG_FADES_IN: Transition = Transition {
    duration_ms: 133,
    delay_ms: 0,
    timing: Timing::Linear,
};

/// A sheet as it goes, its scale and its opacity on one progress (measured,
/// measured/macos-rows.md MAC-60.38).
const DIALOG_GOES: Transition = Transition {
    duration_ms: 260,
    delay_ms: 0,
    timing: Timing::Linear,
};

/// The line under the title bar: one row, 1 high (MAC-60.12).
const TITLE_BAR_LINE_WIDTH: f32 = 1.0;

/// The share of black over the disc of a window's button that is held
/// (MAC-64.13).
const CAPTION_HELD_SHADE: f32 = 0.2;

/// The caret's width (MAC-60.11).
const CARET_WIDTH: f32 = 2.0;

/// The shortest scroll knob, in either style, what is not drawn at its ends
/// counted in (MAC-CTL-10.3).
const SCROLLBAR_MIN_THUMB_LENGTH: f32 = 20.0;

/// The least height of a check box or a radio button with its label
/// (MAC-RDS-1.8).
const CHECK_ROW_HEIGHT: f32 = 16.0;

/// The thickness of a slider's tick mark (macos.md 73, E26).
const SLIDER_TICK_WIDTH: f32 = 2.0;

/// The dot in the middle of a split view's divider (macos.md 77, E27).
const SPLITTER_GRIP_SIZE: f32 = 6.0;

/// One turn of the spinner's spokes, 800 ms, on macOS 15 and 26
/// (measured/macos.md A6; MAC-33.4).
const SPINNER_PERIOD_MS: f32 = 800.0;

/// The spinner's eight spokes, alike on macOS 14, 15 and 26 and in both
/// schemes: each one's length and width, in parts of the diameter (fits.md
/// M17), and its alpha, 73, 65, 55, 47, 37, 28, 18 and 8 of 255, from the one
/// at the top against the turning direction (macos.md E29).
const SPINNER_SPOKE_LENGTH: f32 = 0.308;
const SPINNER_SPOKE_WIDTH: f32 = 0.126;
const SPINNER_SPOKE_OPACITIES: [f32; 8] = [0.286, 0.255, 0.216, 0.184, 0.145, 0.110, 0.071, 0.031];

/// The selected row's distance from the list's sides, and the label's from
/// the row's: 10 and 8 (macos.md 60, 110).
const LIST_HIGHLIGHT_INSET: f32 = 10.0;
const LIST_LABEL_INSET: f32 = 8.0;

/// The room above a list's first row (MAC-60.14).
const LIST_PADDING_TOP: f32 = 10.0;

/// The space above and below a row's 16 pt line in its 24 (macos.md 60).
const LIST_PADDING_VERTICAL: f32 = 4.0;

/// The size of a column's title in a table's header, in points: 11
/// (measured, measured/macos-rows.md MAC-60.8).
const LIST_HEADER_FONT_PT: f32 = 11.0;

/// One of the two rows of the line under a table's header, where the two have
/// a colour each: 1 high (measured, measured/macos-rows.md MAC-58.52,
/// MAC-57.31).
const LIST_HEADER_LINE_ROW: f32 = 1.0;

/// The line between two sections of a table's header: 1 wide, 16 high, 6
/// below the header's top (macos.md E18; MAC-CTL-11.1).
const LIST_HEADER_LINE_WIDTH: f32 = 1.0;
const LIST_HEADER_SEPARATOR_HEIGHT: f32 = 16.0;
const LIST_HEADER_SEPARATOR_INSET: f32 = 6.0;

/// The line between two rows where a drag would drop (measured,
/// measured/macos-rows.md MAC-63.35).
const LIST_DROP_LINE: f32 = 2.0;

/// What a disabled segmented control's selected label keeps of its colour's
/// strength: about 0x80, 128, of 255 (measured, measured/macos-rows.md
/// MAC-62.7).
const SEGMENT_DISABLED_LABEL_ALPHA: f32 = 128.0 / 255.0;

/// The ring AppKit draws in a switch that is off where the user's setting
/// differentiates without colour: 6 x 6 ([`SwitchRing`]; measured,
/// measured/macos-rows.md MAC-63.8, MAC-65.44).
const SWITCH_OFF_MARK_SIZE: f32 = 6.0;

/// A column's title from its column's start, 10, and the sort arrow from its
/// end, 8 (measured, measured/macos-rows.md MAC-61.9).
const LIST_HEADER_PADDING_START: f32 = 10.0;
const LIST_HEADER_PADDING_END: f32 = 8.0;

/// The weight of the sorted column's title, semibold, 600, where the others'
/// are regular (measured, measured/macos-rows.md MAC-61.9).
const LIST_SORTED_HEADER_WEIGHT: u16 = 600;

/// The sort arrow, a chevron 7 wide and 4 high (MAC-CTL-11.4), its stroke
/// 1.07, the ink's area over its length (MAC-61.9).
const LIST_SORT_ARROW_SIZE: f32 = 7.0;
const LIST_SORT_ARROW_STROKE: f32 = 1.07;

/// The heading over a group of a source list's rows: 11 pt, semibold, 600,
/// 19 high with 13 above it, its text 16 from the list's side (measured,
/// measured/macos-rows.md MAC-61.10).
const SIDEBAR_HEADING_FONT_PT: f32 = 11.0;
const SIDEBAR_HEADING_WEIGHT: u16 = 600;
const SIDEBAR_HEADING_HEIGHT: f32 = 19.0;
const SIDEBAR_HEADING_ROOM_ABOVE: f32 = 13.0;
const SIDEBAR_HEADING_INSET: f32 = 16.0;

/// The space left and right of a text view's text
/// (`textContainer.lineFragmentPadding`), with none above or below
/// (backlog 812; TEXT-1.1).
const TEXT_AREA_PADDING_HORIZONTAL: f32 = 5.0;

/// The menu panel's space above its first and below its last item, and an
/// item's box from the panel's sides (measured/macos.md A28; MENUS-2.2, 3.1).
const MENU_PANEL_PADDING: f32 = 5.0;
const MENU_ITEM_INSET: f32 = 5.0;

/// A submenu's panel from its menu's edge and from the top of the item that
/// opened it: it overlaps the menu by 5, its first item level with the
/// opening one (measured/macos.md A4; MENUS-4.5).
const MENU_SUBMENU_OFFSET: [f32; 2] = [-5.0, -5.0];

/// A menu's heading, its size in points and its weight (measured,
/// measured/macos-rows.md MAC-63.27, MAC-68.11).
const MENU_HEADING_FONT: (f32, u16) = (11.0, 600);

/// The line of a menu's check: the check box's (fits.md M9, M12).
const MENU_CHECK_MARK_STROKE_WIDTH: f32 = 2.0;

/// The submenu's arrow, a chevron 6 wide and 9 high (MENUS-4.4).
const MENU_SUBMENU_ARROW_SIZE: f32 = 9.0;

/// A menu's separator: a line of 1 in the middle of 11 (MENUS-4.8).
const MENU_SEPARATOR_WIDTH: f32 = 1.0;
const MENU_SEPARATOR_MARGIN: f32 = 5.0;

/// A toolbar's bar, which holds the title bar, 52 high on macOS 15 and 26
/// (measured/macos.md R16; MAC-6.2).
const TOOLBAR_BAR_HEIGHT: f32 = 52.0;

/// The narrowest alert (measured/macos.md R8; F2D-1.1, 1.2).
const DIALOG_MIN_WIDTH: f32 = 260.0;

/// The alert's space round its content, and above it, from its message to
/// its informative text and from the last text to its buttons
/// (measured/macos.md R9; F2D-2.3).
const DIALOG_PADDING: f32 = 16.0;
const DIALOG_PADDING_TOP: f32 = 20.0;
const DIALOG_TITLE_BODY_GAP: f32 = 10.0;
const DIALOG_FOOTER_GAP: f32 = 16.0;

/// The space between an alert's buttons (measured/macos.md R10; F2D-2.4).
const DIALOG_BUTTON_GAP: f32 = 8.0;

/// The most of an alert's buttons that stand side by side: 2, as two do,
/// 110 wide each, and one or three are over the whole 228 (F2D-2.1, F2D-2.2).
const DIALOG_BUTTONS_IN_A_ROW: u32 = 2;

/// The space between an alert's buttons in a column (F2D-2.4).
const DIALOG_BUTTON_STACK_GAP: f32 = 6.0;

/// The square the pop-up button's double chevron lies in, on macOS 15 the
/// accent square, in which its glyph is 10 high (macos.md 112, 113; fits.md
/// M15, M16).
const COMBO_ARROW_SIZE: f32 = 16.0;

/// The button of an editable combo box's arrow on macOS 26 and 27: 24 wide
/// and 19 high, 2 below the field's top, 3 above its foot and 4 from its
/// trailing edge, its corners 4.5 on the continuous curve (measured,
/// measured/macos-rows.md MAC-61.4).
const COMBO_EDIT_BUTTON_SIZE: [f32; 2] = [24.0, 19.0];
const COMBO_EDIT_BUTTON_MARGIN: Edges = Edges::new(2.0, 4.0, 3.0, 0.0);
const COMBO_EDIT_BUTTON_RADIUS: f32 = 4.5;

/// A SwiftUI `DisclosureGroup`: its header's height and its chevron of 5 x 9
/// (macos.md 97, 98).
const EXPANDER_HEADER_HEIGHT: f32 = 24.0;
const EXPANDER_ARROW_SIZE: f32 = 9.0;

/// The space from the chevron's square of 9 to the title, which begins 12
/// from the header's start: 3 (measured, measured/macos-rows.md MAC-61.14).
const EXPANDER_ARROW_GAP: f32 = 3.0;

/// The room above and below a disclosure group's title, 4, with none beside
/// it; the focus ring round its arrow, 25 beyond the arrow at the sides and 5
/// above and below, less the line of 4: 21 and 1 (measured,
/// measured/macos-rows.md MAC-61.14).
const EXPANDER_HEADER_PADDING_VERTICAL: f32 = 4.0;
const EXPANDER_ARROW_RING_SIDES: f32 = 21.0;
const EXPANDER_ARROW_RING_OFFSET: f32 = 1.0;

/// The disclosure triangle, a chevron with round ends, the same on macOS 15
/// and 26 (derived, fits.md M11). The fit points right in a square of 13 and
/// its ink, the stroke of 1.44 with it, is 13 x (0.741 - 0.232) + 1.44 = 8.06
/// high. Turned to point down, in the square of 8.06 round its ink, as
/// [`EXPANDER_ARROW_SIZE`] is its ink's, its ends lie 0.72 / 8.06 = 0.089 and
/// 0.911 across and at 0.291 and 0.294 down, its point at 0.491 and 0.709.
const EXPANDER_ARROW_LINE: [[f32; 2]; 3] = [[0.089, 0.291], [0.491, 0.709], [0.911, 0.294]];

/// The stroke of the same chevron (fits.md M11).
const EXPANDER_ARROW_STROKE: f32 = 1.44;

/// How much further in each level of an outline view stands
/// (measured/macos-rows.md MAC-60.70, macOS 15, 26 and 27).
const TREE_INDENT: f32 = 13.0;

/// From an outline row's side to the ink of a first level's arrow, and from
/// an arrow's ink to the label's: an arrow of the second level begins 27 from
/// the view's side, so one of the first 27 - 13 = 14 from it, and its label's
/// ink 5 after its end (measured/macos-rows.md MAC-60.70).
const TREE_ARROW_INSET: f32 = 14.0;
const TREE_ARROW_GAP: f32 = 5.0;

/// An outline view's open arrow, a chevron with round ends: 6.7 x 3.5 from
/// end to end and 1.45 thick (fitted, measured/macos-rows.md MAC-60.71), so
/// 6.7 + 1.45 = 8.15 wide with its ink. In the square of that size, its
/// middle in the square's, its ends lie 0.725 / 8.15 = 0.089 and 0.911
/// across, and 0.5 -+ 1.75 / 8.15 = 0.285 and 0.715 down.
const TREE_ARROW_SIZE: f32 = 8.15;
const TREE_ARROW_STROKE: f32 = 1.45;
const TREE_ARROW_LINE: [[f32; 2]; 3] = [[0.089, 0.285], [0.5, 0.715], [0.911, 0.285]];

/// How a folder's rows come and go, read in light (measured,
/// measured/macos-rows.md MAC-63.15, MAC-65.52).
const TREE_ROWS: Transition = Transition {
    duration_ms: 200,
    delay_ms: 0,
    timing: Timing::CubicBezier(0.0, 0.0, 0.58, 1.0),
};

/// A check mark's stroke (fits.md M9, M12).
const CHECK_MARK_STROKE: f32 = 2.0;

/// A token's height and corners, which are circles on macOS 26 and 27
/// (measured/macos.md A17; MAC-CTL-6.1; fits.md C19).
const TAG_HEIGHT: f32 = 15.0;
const TAG_RADIUS: f32 = 4.0;

/// The room beside a token's text: a token is 31 wider than it, 15.5 on each
/// side (measured, measured/macos-rows.md MAC-61.12).
const TAG_PADDING_HORIZONTAL: f32 = 15.5;

/// The graphical date picker: its rows 18 apart, the chosen day's box 19 x 16
/// with corners of 3 (measured, measured/macos-rows.md MAC-61.15).
const CALENDAR_ROW_HEIGHT: f32 = 18.0;
const CALENDAR_DAY_SIZE: [f32; 2] = [19.0, 16.0];
const CALENDAR_DAY_RADIUS: f32 = 3.0;

/// A push button's image, in a box of 16 (MAC-61.1).
const BUTTON_ICON_SIZE: f32 = 16.0;

/// The room between two items of a path control: 7, the chevron's 3 and 6, so
/// 16 (derived, measured/macos.md A17; MAC-CTL-7.1).
const BREADCRUMB_ARROW_ROOM: f32 = 16.0;
const BREADCRUMB_HEIGHT: f32 = 22.0;

/// The size of a box's title, where it stands on top of the frame.
// `group_box.title.size`: `titleFont`, the system font at 11 pt (measured,
// measured/macos-rows.md MAC-61.2)
const GROUP_BOX_TITLE_SIZE_PT: f32 = 11.0;

/// The room a titled box leaves round its content.
// `group_box.container` padding: macos.md 96: NSBox.contentViewMargins, "both 5.0"
const GROUP_BOX_PADDING: f32 = 5.0;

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

/// The layer that, laid over `ground`, gives `both` ([`Color::composite_over`]
/// turned round): what a part is filled with where the two were read as one,
/// as the probe reads a translucent part together with the groove under it.
/// Transparent where the ground alone is what was read.
const fn layer_above(both: Color, ground: Color) -> Color {
    const fn channel(both: f32, under: f32, alpha: f32) -> f32 {
        ((both - under) / alpha).clamp(0.0, 1.0)
    }
    let shown = 1.0 - ground.a;
    let alpha = if shown > 0.0 {
        1.0 - (1.0 - both.a) / shown
    } else {
        0.0
    };
    if alpha <= 0.0 {
        return Color::new(0.0, 0.0, 0.0, 0.0);
    }
    let under = ground.a * (1.0 - alpha);
    Color::new(
        channel(both.r * both.a, ground.r * under, alpha),
        channel(both.g * both.a, ground.g * under, alpha),
        channel(both.b * both.a, ground.b * under, alpha),
        alpha,
    )
}

// ---------------------------------------------------------------------------
// The builder
// ---------------------------------------------------------------------------

/// The contrast levels each preset defines (spec §1, "Axis values without
/// data"): the normal one and Increase Contrast's ([`contrast`]), which
/// stands for a higher one too, as macOS has no other.
pub(crate) const CONTRAST_LEVELS: &[Contrast] = &[Contrast::Normal, Contrast::Increased];

/// The theme of `macos-monterey` for `ctx.scheme` ([`resolve`]).
pub(crate) fn resolve_monterey(ctx: &ThemeContext, inputs: &ResolveInputs<'_>) -> ResolvedTheme {
    resolve(&MONTEREY, ctx, inputs)
}

/// The theme of `macos-tahoe` for `ctx.scheme` ([`resolve`]).
pub(crate) fn resolve_tahoe(ctx: &ThemeContext, inputs: &ResolveInputs<'_>) -> ResolvedTheme {
    resolve(&TAHOE, ctx, inputs)
}

/// The theme of `macos-golden-gate` for `ctx.scheme` ([`resolve`]).
pub(crate) fn resolve_golden_gate(ctx: &ThemeContext, inputs: &ResolveInputs<'_>) -> ResolvedTheme {
    resolve(&GOLDEN_GATE, ctx, inputs)
}

/// The theme of the preset of `g` for `ctx.scheme`, from the preset's
/// constants with the system's settings `inputs.system` laid over them, as
/// the 0.7.2 reader writes them over the preset (spec §8, "The macOS part";
/// 0.7.2's `macos::reader_result`): the colours of the entry for the
/// resolved scheme and contrast ([`lay_system_over`]), the title bar's text
/// among them; the fonts ([`laid_over`]); the scroller's style and width;
/// the font DPI. Then the active palette
/// ([`lay_palette_over`]) and the explicit accent ([`lay_accent_over`]),
/// each over the layer below it (spec §6, resolution step 2). What is
/// painted from the accent in force follows from it ([`AccentPaints`]).
fn resolve(g: &Generation, ctx: &ThemeContext, inputs: &ResolveInputs<'_>) -> ResolvedTheme {
    let system = inputs.system;
    let mut scheme_colors = match (ctx.contrast, ctx.scheme) {
        (Contrast::Normal, Scheme::Light) => g.light,
        (Contrast::Normal, Scheme::Dark) => g.dark,
        (_, Scheme::Light) => g.light_increased,
        (_, Scheme::Dark) => g.dark_increased,
    };
    let still = scheme_colors
        .toolbar_button_pressed_still
        .filter(|_| ctx.motion != MotionPreference::Full);
    if let Some(pressed) = still {
        scheme_colors.toolbar_button_pressed = pressed;
    }
    let opaque = ctx.reduced_transparency || !ctx.backdrop_blur;
    lay_outer_lines_over(&mut scheme_colors);
    if !opaque {
        lay_translucent_over(&mut scheme_colors);
    }
    if ctx.button_shapes {
        show_button_shapes(&mut scheme_colors);
    }
    let os = system.and_then(|s| s.colors_for(ctx.scheme, ctx.contrast));
    if let Some(os) = os {
        lay_system_over(&mut scheme_colors, os);
    }
    let explicit_accent = inputs.accent.is_some();
    if let Some(p) = inputs.palette {
        lay_palette_over(&mut scheme_colors, p, ctx, explicit_accent);
    }
    if let Some(accent) = inputs.accent {
        lay_accent_over(&mut scheme_colors, accent, ctx, inputs.palette.is_none());
        lay_accent_text(&mut scheme_colors, text_on_accent(accent));
        scheme_colors.selection_foreground = text_on_accent(scheme_colors.selection_background);
    }
    let borders = (ctx.button_shapes && g.shows_borders)
        .then(|| borders::Lines::new(ctx.scheme, ctx.contrast));
    if let Some(borders) = borders {
        borders.lay_over(&mut scheme_colors, inputs.palette.is_some(), opaque);
    }
    // Under a palette the title stands on the palette's title bar, in the palette's text.
    let title_bar_foreground = os
        .filter(|_| inputs.palette.is_none())
        .and_then(|os| os.surfaces.as_ref())
        .and_then(|s| s.title_bar)
        .and_then(|s| s.foreground);
    let c = &scheme_colors;
    let colors = roles(c, g, inputs.palette);
    let mut paints = (g.accents)(c.accent, ctx.scheme, ctx.contrast);
    if let Some(row) = paints.menu_row_opaque.filter(|_| opaque) {
        paints.menu_row = row;
    }
    if let Some(borders) = borders {
        borders.lay_over_accent(&mut paints);
    }
    let units = FontUnits {
        dpi: system.and_then(|s| s.font_dpi).unwrap_or(FONT_DPI),
        text_scale: ctx.text_scale,
    };
    let typography = typography(g, &colors, system, units);
    let fonts = SystemFonts::of(system);
    let motion = motion(ctx.motion, None);
    // No source states a container's own margin or the space between a window's sections (macos.md
    // 58, 59): AppKit's stack view has none of its own.
    let layout = LayoutMetrics {
        widget_gap: Some(g.widget_gap),
        container_margin: None,
        window_margin: Some(g.window_margin),
        section_gap: None,
        corner_radius: g.corner_radius,
        corner_radius_lg: g.corner_radius_lg,
        border_width: g.border_width,
        border_opacity: g.border_opacity,
        shadow_enabled: g.shadow_enabled,
        // `layout.scroll_edge_fade`, `layout.scroll_chaining`, `layout.overscroll`: a scroll view
        // draws its content whole up to its own edge, gives no wheel on to the view around it and
        // lets its content past its bounds (measured, measured/macos.md A8, macos.md E42 to E44;
        // measured/macos-rows.md MAC-34.3, F2I-8.3, MAC-RDS-5.2)
        scroll_edge_fade: Some(false),
        scroll_chaining: Some(false),
        overscroll: Some(true),
        cursor_size_px: None,
        cursor_theme: None,
        popup_placement: None,
        // `layout.context_menu_dismissal`: a press on a push button while the menu is open closes
        // the menu and does not act on the button (measured, measured/macos-rows.md F2I-7.1)
        context_menu_dismissal: Some(ContextMenuDismissal::OutsidePressConsumed),
        overlay_dialog_placement: None,
        raster_rule: None,
    };
    // macos.md 79, measured/macos.md R3: AppKit's spinner has spokes and no ring, and no source
    // shows text on a solid status colour, so the crate's defaults, unstated; the text chosen for a
    // palette's colour is stated.
    let mut unstated = Unstated::default();
    unstated.insert(RequiredValue::SpinnerStrokeWidth);
    if inputs.palette.is_none() {
        for kind in [
            StatusKind::Error,
            StatusKind::Warning,
            StatusKind::Success,
            StatusKind::Information,
        ] {
            unstated.insert(RequiredValue::StatusForeground(kind));
        }
    }
    let mut menu = menu(c, g, &paints, &colors, &typography, fonts.menu, units);
    menu.exit_transition = Some(transition(MENU_CLOSES, motion));
    let mut combo_box = combo_box(
        c,
        g,
        &paints,
        &colors,
        &typography,
        &layout,
        &menu,
        ctx.direction,
    );
    combo_box.arrow_button = arrow_button(g, &paints, ctx.direction);
    combo_box.edit_arrow_button = edit_arrow_button(c, g, &paints, ctx.direction);
    // Under Reduce Motion a sheet comes and goes in one frame (measured, macos.md E49,
    // measured/macos-rows.md MAC-28.1, RUNA-2.3) and a popover no longer zooms from its arrow
    // (MAC-60.34). The menu's closing and the switch run on (MAC-60.32, MAC-60.39, MAC-60.40).
    let reduced = ctx.motion == MotionPreference::Reduced;
    let dialog_motion = if reduced { Motion::Collapsed } else { motion };
    let (popover_scale, popover_motion) = if reduced {
        (1.0, [g.popover_reduced_motion; 2])
    } else {
        (POPOVER_ENTRANCE_SCALE, [POPOVER_COMES, POPOVER_GOES])
    };
    let popover_motion = popover_motion.map(|change| transition(change, motion));
    ResolvedTheme {
        name: Arc::from(g.preset.display_name()),
        preset: g.preset,
        context: ctx.clone(),
        icons: IconThemeSpec {
            set: g.icon_set,
            theme: Some(Arc::from(g.icon_theme)),
            // 0.7.2's `Resolved::icon_theme_explicit`: the TOML states the theme
            // (`src/model/resolved.rs`).
            theme_explicit: true,
            sizes: IconSizes::new(
                Some(g.icon_toolbar),
                Some(g.icon_small),
                // AppKit has no scale of icon sizes these three would name (macos.md 55).
                None,
                None,
                None,
            ),
            follows_scheme: None,
        },
        timings: UiTimings {
            tooltip_show_ms: Some(TOOLTIP_SHOW_MS),
            double_click_ms: Some(DOUBLE_CLICK_MS),
            drag_threshold_px: Some(g.drag_threshold_px),
            drag_rule: g.drag_rule,
            scrollbar_auto_hide_ms: Some(g.motions.scrollbar_auto_hide_ms),
            tooltip_linger_ms: Some(g.motions.tooltip_linger_ms),
            menu_hover_open_ms: Some(g.menu_hover_open_ms),
            // at once (measured, measured/macos-rows.md MAC-63.23, MAC-68.19)
            menu_hover_close_ms: Some(0),
            menu_linger_ms: Some(g.menu_linger_ms),
            key_repeat_delay_ms: Some(KEY_REPEAT_DELAY_MS),
            // A press held for 10 s still clicks at its release (measured, macos.md E16,
            // measured/macos-rows.md F2I-6.1).
            long_press_clicks: Some(true),
            ..UiTimings::default()
        },
        motion_tokens: motion_tokens(MotionTokens::default(), motion),
        focus_ring: control_ring(g, &colors, motion),
        caret: CaretSpec {
            // `caret.width`, `caret.shape`, `caret.shown_in_read_only`: a bar two wide, and none in
            // a field that cannot be edited (measured, measured/macos-rows.md MAC-60.11)
            width: Some(CARET_WIDTH),
            shape: Some(CaretShape::Bar),
            shown_in_read_only: Some(false),
            blink_on_ms: Some(CARET_BLINK_ON_MS),
            blink_off_ms: Some(CARET_BLINK_OFF_MS),
            fade_ms: Some(CARET_FADE_MS),
            ..CaretSpec::default()
        },
        elevations: Arc::from([]),
        marks: marks(g),
        unstated,
        button: button(c, g, &paints, &colors, &typography, &layout, system),
        checkbox: checkbox(c, g, &paints, &colors, &typography, &layout, motion),
        radio: radio(c, g, &paints, &colors, &typography, &layout, motion),
        scrollbar: scrollbar(
            c,
            g,
            system
                .and_then(|s| s.scrollbar_width_px)
                .unwrap_or(g.scrollbar_groove_width),
            system
                .and_then(|s| s.overlay_scrollbars)
                .unwrap_or(g.scrollbar_overlay),
            ctx.direction,
            motion,
        ),
        list: list(c, g, &colors, &typography, units, ctx.direction),
        tree: tree(c, &colors, motion, ctx.direction),
        tooltip: tooltip(c, g, &typography, fonts.tooltip, units, motion),
        window: window(
            c,
            g,
            standing(
                laid_over(
                    resized(
                        label(
                            &typography.body,
                            title_bar_foreground.or(colors.window.foreground),
                        ),
                        None,
                        g.title_bar_font_weight,
                        units,
                    ),
                    fonts.title_bar,
                    units,
                ),
                g.bar_baseline,
            ),
            &layout,
            ctx,
            motion,
        ),
        input: input(c, g, &colors, &typography, &layout, motion, true),
        text_area: input(c, g, &colors, &typography, &layout, motion, false),
        link: link(g, &colors, &typography),
        slider: slider(c, g, &paints, &colors, motion),
        progress_bar: progress_bar(c, g, &paints, motion),
        splitter: splitter(c, g),
        separator: separator(c, &layout),
        spinner: spinner(c, g),
        combo_box,
        menu,
        menu_bar: menu_bar(c),
        tab: tab(c, g, &paints, &colors, &typography, motion),
        sidebar: sidebar(c, g, &colors, &typography, units, ctx.direction),
        toolbar: toolbar(c, g, &paints, &typography, system, motion, ctx.direction),
        status_bar: status_bar(c, &typography),
        popover: popover(c, g, &colors, &typography, popover_scale, popover_motion),
        switch: switch(
            c,
            g,
            &paints,
            &colors,
            &typography,
            ctx.differentiate_without_color,
            motion,
        ),
        dialog: dialog(c, g, &colors, &typography, dialog_motion, units),
        segmented_control: segmented_control(c, g, &paints, &colors, &typography, &layout, motion),
        card: card(c, g, &colors),
        expander: expander(c, g, &colors, &typography, motion),
        group_box: group_box(c, g, &colors, &typography, units),
        // AppKit has no message bar and no badge of its own (macos.md E32, E33).
        message: MessageWidget::unstated(WidgetOrigin::Native),
        tag: tag(c, &typography),
        badge: BadgeWidget::unstated(WidgetOrigin::Native),
        breadcrumb: breadcrumb(&colors, &typography),
        calendar: calendar(c, g, &colors),
        // Backlog 5481: not read for this platform yet.
        rich_text: RichTextWidget::unstated(WidgetOrigin::Native),
        colors,
        typography,
        layout,
        custom_colors: BTreeMap::new(),
        custom_metrics: BTreeMap::new(),
    }
}

/// The colour roles of one scheme from its colours `c`: the window's
/// surface (0.7.2's `defaults.background_color`, `text_color`, `muted_color`
/// and `border.color`), the view's background (`defaults.surface_color`),
/// the selections, the accent, the focus ring, the caret
/// (`input.caret_color`), the link (0.7.2: `link.visited_text_color` is
/// `defaults.link_color` where unstated, so no visited colour of its own)
/// and the status colours, Apple's system colours
/// (`RoleOrigin::SystemColor`), with the crate's default text on them.
///
/// The active palette `palette`, whose colours `c` holds already, states
/// the roles its slots name (spec §7, "The roles a palette states"): the
/// view's, the header's, the sidebar's, the card's, the dialog's, the
/// popover's and the tooltip's surfaces with its one text colour, the
/// window's divider, and the four status colours' origin (`Custom`).
fn roles(c: &SchemeColors, g: &Generation, palette: Option<&Palette>) -> ColorRoles {
    let origin = if palette.is_some() {
        RoleOrigin::Custom
    } else {
        RoleOrigin::SystemColor
    };
    // The text on a status fill is the crate's default, unstated ([`resolve`]); on a palette's
    // colour it is the crate's choice too ([`Palette::text_on`]).
    let status = |fill, foreground| StatusColors {
        fill,
        foreground: palette.map_or(foreground, |p| p.text_on(fill, foreground)),
        standalone: None,
        origin,
    };
    let unstated = SurfaceColors::default();
    let surface = |background: fn(&Palette) -> Color| {
        palette.map_or(unstated, |p| {
            SurfaceColors::new(Some(background(p)), Some(p.foreground), None, None, None)
        })
    };
    ColorRoles {
        window: SurfaceColors::new(
            Some(c.background),
            Some(c.foreground),
            Some(c.muted),
            Some(c.border),
            palette.map(|p| p.divider),
        ),
        view: SurfaceColors::new(
            Some(c.surface),
            // textColor, "the color to use for text" in Apple's documentation of NSColor, as a
            // field's, and secondaryLabelColor, that of a label of less weight there
            Some(c.input_foreground),
            Some(c.muted),
            None,
            None,
        ),
        header: surface(|p| p.header_bg),
        sidebar: surface(|p| p.sidebar_bg),
        card: surface(|p| p.surface_bg),
        dialog: surface(|p| p.surface_bg),
        popover: surface(|p| p.surface_bg),
        // the tooltip's own fill and text, a palette's where one is laid over `c`
        tooltip: SurfaceColors::new(
            Some(c.tooltip_background),
            c.tooltip_foreground,
            None,
            None,
            None,
        ),
        osd: unstated,
        selection: SelectionColors::new(
            c.selection_background,
            c.selection_foreground,
            Some(c.selection_inactive_background),
            Some(c.selection_inactive_foreground),
        ),
        text_selection: SelectionColors::new(
            c.text_selection_background,
            c.text_selection_foreground,
            Some(c.text_selection_inactive_background),
            Some(c.text_selection_inactive_foreground),
        ),
        find_highlight: Some(c.find_highlight),
        scrim: Some(c.scrim),
        spelling_error: Some(c.spelling_error),
        accent: AccentColors {
            fill: c.accent,
            foreground: c.accent_foreground,
            standalone: None,
        },
        focus_ring: c.focus_ring,
        caret: c.caret,
        link: c.link,
        link_visited: None,
        disabled_text: c.disabled_text,
        shadow: c.shadow,
        disabled_opacity: g.disabled_opacity,
        error: status(c.error, RequiredValue::DEFAULT_ERROR_FOREGROUND),
        warning: status(c.warning, RequiredValue::DEFAULT_WARNING_FOREGROUND),
        success: status(c.success, RequiredValue::DEFAULT_SUCCESS_FOREGROUND),
        info: status(c.info, RequiredValue::DEFAULT_INFORMATION_FOREGROUND),
    }
}

/// Whether the two are one colour to 8 bits a channel, as the constants are
/// stated: what AppKit reports for the same colour may lie a fraction of a
/// level beside it.
fn same_srgb8(a: Color, b: Color) -> bool {
    a.to_srgb8() == b.to_srgb8()
}

/// Gives a text field's line and the window's and the panels' rims a palette's
/// border on every side, and the side bar's own line, a selected tab's and a
/// toolbar button's where they have one.
fn lay_border_over(c: &mut SchemeColors, border: Color) {
    // beside the field's fill, where the one read lies
    c.input_edge = FieldEdge::all(border);
    c.input_disabled_edge = None;
    c.title_bar_line = border;
    c.sidebar_line = c.sidebar_line.map(|_| border);
    for rim in [
        &mut c.window_rim,
        &mut c.window_inactive_rim,
        &mut c.tooltip_rim,
        &mut c.menu_rim,
        &mut c.popover_rim,
        &mut c.dialog_rim,
    ] {
        if let PanelRim::Line(_) = rim {
            *rim = PanelRim::Palette(border);
        }
    }
    c.tab_selected_edge = c.tab_selected_edge.map(|edge| edge.recoloured(border));
    c.toolbar_button_edge = c.toolbar_button_edge.map(|edge| edge.recoloured(border));
    c.toolbar_button_shape = c.toolbar_button_shape.map(|_| border);
}

/// Gives the line outside the menu, the popover, the alert and the tooltip its
/// black under Increase Contrast: the first layer of each one's shadow, the
/// alert's being the window's with that line.
fn lay_outer_lines_over(c: &mut SchemeColors) {
    let lined = |[line, shadow]: Shadow, alpha: f32| {
        let color = line.color.with_alpha(alpha);
        [ShadowLayer { color, ..line }, shadow]
    };
    if let Some(alpha) = c.contrast_tooltip_line {
        c.tooltip_shadow = lined(c.tooltip_shadow, alpha);
    }
    let Some([menu, popover, dialog]) = c.contrast_outer_lines else {
        return;
    };
    c.menu_shadow = lined(c.menu_shadow, menu);
    c.popover_shadow = lined(c.popover_shadow, popover);
    c.dialog_shadow = Some(lined(c.dialog_shadow.unwrap_or(c.window_shadow), dialog));
}

/// Gives a toolbar button that is not checked the line it has while the user
/// has the shapes of toolbar buttons shown, where the setting brings one
/// ([`SchemeColors::toolbar_button_shape`]): the outline a button with a title
/// has without the setting too, `toolbar.text_button_stroke`
/// (measured/macos-rows.md MAC-54.2).
fn show_button_shapes(c: &mut SchemeColors) {
    if let Some(color) = c.toolbar_button_shape {
        c.toolbar_button_edge = Some(FieldEdge::all(color));
    }
}

/// The colours of the system's entry `os` laid over the preset's colours
/// `c`, each where `os` states it, as the 0.7.2 reader writes its reads over
/// the preset (spec §8, "The macOS part"; 0.7.2's `macos::defaults_of` and
/// `apply_per_widget`): the window's background, text, muted text and
/// border (`labelColor` also the unfocused selection's text, as the 0.7.2
/// reader copies it); the view's background;
/// the selection's background, text (also the accent's text, one read that
/// 0.7.2 writes to both) and unfocused background; the text selection; the
/// accent; the focus ring; the link; the four status colours; the disabled
/// text; the placeholder; the caret; the alternate row; the table header's
/// text; the grid. A stated unfocused selection text replaces the copy.
fn lay_system_over(c: &mut SchemeColors, os: &OsColors) {
    fn set(slot: &mut Color, value: Option<Color>) {
        if let Some(value) = value {
            *slot = value;
        }
    }
    let surfaces = os.surfaces.as_ref();
    if let Some(window) = surfaces.and_then(|s| s.window) {
        set(&mut c.background, window.background);
        set(&mut c.foreground, window.foreground);
        set(&mut c.selection_inactive_foreground, window.foreground);
        set(&mut c.muted, window.foreground_muted);
        set(&mut c.border, window.border);
    }
    if let Some(view) = surfaces.and_then(|s| s.view) {
        set(&mut c.surface, view.background);
    }
    if let Some(selection) = os.selection {
        let moved = |own: Option<Color>, old| own.is_some_and(|color| !same_srgb8(color, old));
        if moved(selection.background, c.selection_background) {
            c.sidebar_selected = None;
            c.sidebar_pressed = None;
        }
        if moved(
            selection.unfocused_background,
            c.selection_inactive_background,
        ) {
            c.source_list.unfocused = None;
        }
        set(&mut c.selection_background, selection.background);
        set(&mut c.selection_foreground, selection.foreground);
        if selection
            .foreground
            .is_some_and(|text| !same_srgb8(text, c.accent_foreground))
        {
            c.on_accent = None;
            c.on_accent_pressed = None;
        }
        set(&mut c.accent_foreground, selection.foreground);
        set(
            &mut c.selection_inactive_background,
            selection.unfocused_background,
        );
        set(
            &mut c.selection_inactive_foreground,
            selection.unfocused_foreground,
        );
    }
    if let Some(text_selection) = os.text_selection {
        set(&mut c.text_selection_background, text_selection.background);
        set(&mut c.text_selection_foreground, text_selection.foreground);
    }
    if os
        .accent
        .is_some_and(|accent| !same_srgb8(accent, c.accent))
    {
        drop_accent_measurements(c);
    }
    set(&mut c.accent, os.accent);
    set(&mut c.focus_ring, os.focus_ring);
    set(&mut c.link, os.link);
    if let Some([error, warning, success, info]) = os.status {
        set(&mut c.error, error);
        set(&mut c.warning, warning);
        set(&mut c.success, success);
        set(&mut c.info, info);
    }
    set(&mut c.disabled_text, os.disabled_text);
    set(&mut c.placeholder, os.placeholder);
    set(&mut c.caret, os.caret);
    set(&mut c.list_alternate, os.alternate_row_background);
    set(&mut c.list_header_foreground, os.list_header_foreground);
    set(&mut c.list_grid, os.grid);
}

/// The alpha of the destructive button's tint in the colour of its label.
// `button.body.fill`, the destructive button's: alpha 64/255 (derived, measured/macos-rows.md
// MAC-58.11)
const DESTRUCTIVE_TINT_ALPHA: f32 = 64.0 / 255.0;

/// Lays the palette `p` over `c`: each slot whose AppKit colour has its name
/// replaces that colour and the widget colours the preset takes from it, as
/// the module documentation lists; the caret is the palette's; the accent's
/// slots are laid as given ([`lay_accent_over`]) with the palette's selection
/// over the accent's, which the text selection and the hovered menu item's
/// text take, unless an explicit accent (`explicit_accent`) replaces them.
/// The menu's panel takes the window's background, the lines of the parts the
/// border ([`lay_border_over`]), but where Increase Contrast draws lines round
/// the controls: there every part keeps its own, as the user's wish for
/// contrast goes before the palette's line; and the title keeps its text in a
/// window that is not key. The controls take the palette's surfaces and its text, in looks
/// the preset's measured ones give: a pressed or alternate fill moves as far
/// towards the text as the preset's ([`share_to_text`]), and so do a pressed
/// tab's and segment's and a selected one's that is not in the accent, each
/// from the button's fill; a tab at rest, the segmented control's track, a
/// disabled segment's label and the ring of a switch that is off are
/// the text at the preset's alphas; the scroll bar's groove, its lines, the
/// knob and the line round it, the grooves of the slider, the progress bar
/// and a switch that is off, the slider's ticks, both knobs, a box's and a
/// circle's fills that are not in the accent and the two selections without
/// the focus are the view's background as far towards the
/// text as the preset's, at the preset's alphas, such a selection under the
/// text; a disabled control
/// keeps its part of the alpha ([`dimmed`]), and the placeholder and the
/// borderless button's label are the text at the preset's alphas. A tool
/// bar's first tile is the surface, from which the others move as the
/// preset's do, under the text and, disabled, the disabled text. The
/// destructive button's label is the palette's `error`, which at macOS 26's
/// alpha is its tint ([`DESTRUCTIVE_TINT_ALPHA`]), and a menu's shortcuts and
/// headings take the muted text. Under Increase Contrast the tabs, the
/// segments, the scroll bar, the grooves, the knobs, the boxes, the selections
/// without the focus, the tool bar's buttons, the destructive button and the
/// menu's shortcuts and headings keep the looks measured there. The slots
/// that state only their roles are read by [`roles`].
fn lay_palette_over(c: &mut SchemeColors, p: &Palette, ctx: &ThemeContext, explicit_accent: bool) {
    let text = p.foreground;
    let button_share = c
        .button_pressed
        .map(|pressed| share_to_text(c.button_background, pressed, c.foreground, c.background));
    let combo_share = share_to_text(
        c.combo_background,
        c.combo_pressed,
        c.foreground,
        c.background,
    );
    let row_share = share_to_text(c.list_background, c.list_alternate, c.foreground, c.surface);
    let moved = |surface: Color, share| surface.mix_srgb(text.composite_over(surface), share);
    // Under Increase Contrast the tabs, the segments, the scroll bar, the grooves, the knobs, the
    // boxes, the selection without the focus, the tool bar's buttons, the destructive one and the
    // menu's quiet texts keep the looks measured there.
    if ctx.contrast == Contrast::Normal {
        let (rest, own_text, ground) = (c.button_background, c.foreground, c.background);
        let look = |fill| moved(p.surface_bg, share_to_text(rest, fill, own_text, ground));
        c.tab_pressed = look(c.tab_pressed);
        c.tab_selected_off_accent = c
            .tab_selected_off_accent
            .map(|(selected, _)| (look(selected), text));
        // A segment's own fill lies on the track, so its look is of the two.
        let track = c.segmented_track.composite_over(ground);
        let on_track = |fill: Color| look(fill.composite_over(track));
        c.segment_pressed = on_track(c.segment_pressed);
        c.segmented_active = c
            .segmented_active
            .map(|(selected, pressed)| (on_track(selected), on_track(pressed)));
        c.segmented_active_foreground = c.segmented_active_foreground.map(|_| text);
        // AppKit's own layers are black in light and white in dark, as its text is.
        c.tab_fill = text.mul_alpha(c.tab_fill.a);
        c.segmented_track = text.mul_alpha(c.segmented_track.a);
        for ink in [&mut c.segment_disabled_label, &mut c.switch_off_mark] {
            *ink = text.with_alpha(ink.a);
        }
        // The scroll bar, the grooves, the knobs, the boxes' and circles' neutral fills and the
        // selection without the focus: each layer, AppKit's greys too, is the view's ground moved as
        // far towards the text as AppKit's, at AppKit's alpha.
        let view = c.surface;
        let on_view = |layer: Color| {
            let share = share_to_text(view, layer.with_alpha(1.0), own_text, view);
            moved(p.view_bg, share).mul_alpha(layer.a)
        };
        for layer in [
            &mut c.scrollbar_thumb_legacy,
            &mut c.scrollbar_thumb_legacy_active,
            &mut c.scrollbar_thumb_overlay,
            &mut c.scrollbar_track_overlay_active,
            &mut c.scrollbar_track_legacy,
            &mut c.slider_track,
            &mut c.slider_tick,
            &mut c.slider_disabled_fill,
            &mut c.progress_bar_track,
            &mut c.switch_unchecked,
            &mut c.switch_pressed_unchecked,
            &mut c.switch_disabled_unchecked,
            &mut c.switch_thumb,
            &mut c.checkbox_pressed,
            &mut c.checkbox_disabled,
            &mut c.selection_inactive_background,
            &mut c.text_selection_inactive_background,
        ] {
            *layer = on_view(*layer);
        }
        // A disabled mark on the accent's fill, where the generation has no fill of its own, stays.
        if c.checkbox_checked_disabled.is_some() {
            c.checkbox_disabled_mark = c.checkbox_disabled_mark.map(on_view);
        }
        for layer in [
            &mut c.slider_disabled_track,
            &mut c.slider_thumb,
            &mut c.slider_thumb_pressed,
            &mut c.slider_disabled_thumb,
            &mut c.switch_pressed_thumb,
            &mut c.switch_disabled_thumb,
            &mut c.checkbox_checked_disabled,
        ] {
            *layer = layer.map(on_view);
        }
        c.checkbox_unchecked = c.checkbox_unchecked.map(on_view);
        c.selection_inactive_foreground = text;
        c.text_selection_inactive_foreground = text;
        c.scrollbar_thumb_lines = c.scrollbar_thumb_lines.map(|line| line.map(on_view));
        let on_view_both = |lines: Option<[Color; 2]>| lines.map(|lines| lines.map(on_view));
        c.scrollbar_track_legacy_lines = on_view_both(c.scrollbar_track_legacy_lines);
        c.scrollbar_track_overlay_lines = on_view_both(c.scrollbar_track_overlay_lines);
        c.source_list.unfocused = c.source_list.unfocused.map(on_view);
        // The first tile the tool bar draws, at rest or under the pointer, is the surface's.
        let tile = c.toolbar_button_rest.unwrap_or(c.toolbar_button_hover);
        let on_tile = |fill| moved(p.surface_bg, share_to_text(tile, fill, own_text, ground));
        let ink = |own: Color| text.with_alpha(own.a);
        let inks = |(rest, hover, pressed)| (ink(rest), ink(hover), ink(pressed));
        c.toolbar_button_rest = c.toolbar_button_rest.map(|_| p.surface_bg);
        c.toolbar_button_hover = on_tile(c.toolbar_button_hover);
        c.toolbar_button_pressed = on_tile(c.toolbar_button_pressed);
        c.toolbar_label = ink(c.toolbar_label);
        c.toolbar_label_hover = c.toolbar_label_hover.map(ink);
        c.toolbar_label_pressed = ink(c.toolbar_label_pressed);
        c.toolbar_label_disabled = c.disabled_text;
        c.toolbar_icon = (ink(c.toolbar_icon.0), ink(c.toolbar_icon.1));
        c.toolbar_icon_pressed = c.toolbar_icon_pressed.map(ink);
        c.toolbar_icon_disabled = c.disabled_text;
        if let Some((rest, hover, pressed)) = c.toolbar_checked_off_accent {
            c.toolbar_checked_off_accent = Some((on_tile(rest), on_tile(hover), on_tile(pressed)));
            c.toolbar_checked_label = inks(c.toolbar_checked_label);
            c.toolbar_checked_icon = inks(c.toolbar_checked_icon);
        }
        c.button_destructive_foreground = p.error;
        c.button_destructive = c
            .button_destructive
            .map(|_| p.error.mul_alpha(DESTRUCTIVE_TINT_ALPHA));
        c.menu_quiet_foreground = Some(p.foreground_muted);
    }
    c.button_disabled = dimmed(p.surface_bg, c.button_background, c.button_disabled);
    c.button_background = p.surface_bg;
    c.button_pressed = button_share.map(|share| moved(p.surface_bg, share));
    c.button_foreground = text;
    c.button_pressed_foreground = None;
    c.button_flat_foreground = c.button_flat_foreground.map(|(rest, pressed, disabled)| {
        (
            text.with_alpha(rest.a),
            text.with_alpha(pressed.a),
            disabled,
        )
    });
    c.combo_disabled = dimmed(p.surface_bg, c.combo_background, c.combo_disabled);
    c.combo_background = p.surface_bg;
    c.combo_pressed = moved(p.surface_bg, combo_share);
    c.combo_foreground = text;
    c.input_disabled = c
        .input_disabled
        .map(|disabled| dimmed(p.view_bg, c.input_background, disabled));
    c.input_background = p.view_bg;
    c.text_area_background = p.view_bg;
    c.input_foreground = text;
    c.placeholder = text.with_alpha(c.placeholder.a);
    c.placeholder_disabled = c.placeholder_disabled.map(|own| text.with_alpha(own.a));
    c.title_bar_background = p.header_bg;
    c.title_bar_inactive_background = None;
    c.list_header_background = p.view_bg;
    c.list_header_foreground = text;
    c.list_alternate = moved(p.view_bg, row_share);
    c.background = p.window_bg;
    c.menu_background = p.window_bg;
    c.title_inactive = None;
    if c.contrast_edges.control.is_none() {
        lay_border_over(c, p.border);
    }
    c.surface = p.view_bg;
    c.list_background = p.view_bg;
    c.sidebar_background = p.sidebar_bg;
    c.tooltip_background = p.tooltip_bg;
    c.foreground = p.foreground;
    c.sidebar_foreground = p.foreground;
    c.source_list.heading = c.source_list.heading.map(|_| p.foreground_muted);
    for ink in [
        &mut c.source_list.unfocused_label,
        &mut c.source_list.icon,
        &mut c.source_list.unfocused_icon,
    ] {
        *ink = ink.map(|own| match own {
            SourceInk::Own(_) => SourceInk::Own(text),
            SourceInk::OfAccent(_) => own,
        });
    }
    c.calendar.ground = c.calendar.ground.map(|_| p.view_bg);
    c.calendar.panel = c.calendar.panel.map(|_| p.view_bg);
    c.calendar.other_month = c.calendar.other_month.map(|own| text.with_alpha(own.a));
    c.tooltip_foreground = Some(p.foreground);
    c.muted = p.foreground_muted;
    c.tree_arrow = None;
    c.border = p.border;
    c.link = p.link;
    c.caret = p.caret;
    c.error = p.error;
    c.warning = p.warning;
    c.success = p.success;
    c.info = p.info;
    if explicit_accent {
        return;
    }
    lay_accent_over(c, p.accent, ctx, false);
    lay_accent_text(c, p.accent_fg);
    c.selection_background = p.selection_bg;
    c.selection_foreground = p.selection_fg;
    c.sidebar_selected = None;
    c.sidebar_pressed = None;
    c.text_selection_background = p.selection_bg;
    c.text_selection_foreground = p.selection_fg;
    c.menu_hover = Some(p.selection_bg);
    c.menu_hover_foreground = p.selection_fg;
}

/// How far a part moves from its fill `rest` towards its `text` where it
/// takes the fill `moved`, all drawn over `backdrop`: 0 at `rest`, 1 at the
/// text. Where the text is the fill it is no number, and [`Color::mix_srgb`]
/// then leaves the fill as it is.
fn share_to_text(rest: Color, moved: Color, text: Color, backdrop: Color) -> f32 {
    let sum = |color: Color| color.r + color.g + color.b;
    let rest = rest.composite_over(backdrop);
    let moved = moved.composite_over(backdrop);
    let text = text.composite_over(rest);
    (sum(moved) - sum(rest)) / (sum(text) - sum(rest))
}

/// `surface` at the alpha a disabled part's fill `disabled` has of its fill
/// at rest.
fn dimmed(surface: Color, rest: Color, disabled: Color) -> Color {
    surface.mul_alpha(disabled.a / rest.a)
}

/// Lays the accent `accent` over `c`, in `ctx`'s scheme and at its contrast
/// level: the accent's role as
/// given, and the colours AppKit reports for it, the selection's background,
/// the text selection's, whose text stays, and the focus ring, by their fits
/// ([`accents`]), and, where `caret`, the caret in the accent. An accent
/// other than the preset's drops the colours measured on the preset's alone
/// ([`drop_accent_measurements`]). The fills painted from the accent are
/// [`AccentPaints`].
fn lay_accent_over(c: &mut SchemeColors, accent: Color, ctx: &ThemeContext, caret: bool) {
    if !same_srgb8(accent, c.accent) {
        drop_accent_measurements(c);
    }
    c.accent = accent;
    c.selection_background = accents::selection(accent, ctx.scheme, ctx.contrast);
    c.text_selection_background = accents::text_selection(accent, ctx.scheme);
    c.focus_ring = accents::focus_ring(accent, ctx.scheme, ctx.contrast);
    if caret {
        c.caret = accent;
    }
}

/// Letters what lies on the accent in `text`: the accent's own text, which
/// every accented control's mark and label then take ([`on_accent`]), the
/// highlighted menu item's, and, where the generation draws it on the
/// accent, the checked toolbar button's label and icon.
fn lay_accent_text(c: &mut SchemeColors, text: Color) {
    c.accent_foreground = text;
    c.on_accent = None;
    c.on_accent_pressed = None;
    c.menu_hover_foreground = text;
    if c.toolbar_checked_off_accent.is_none() {
        c.toolbar_checked_label = (text, text, text);
        c.toolbar_checked_icon = (text, text, text);
    }
}

/// The colour of a mark or a label on an accented control at rest: the
/// scheme's own where it states one, else the accent's text.
fn on_accent(c: &SchemeColors, roles: &ColorRoles) -> Color {
    // `defaults.accent_text_color`: platform-facts.md (§2.1.3)
    c.on_accent.unwrap_or(roles.accent.foreground)
}

/// The text on `fill`, a fill of an accent the application gives: white, as
/// AppKit's (`alternateSelectedControlTextColor`), where its contrast there
/// is at least [`MIN_TEXT_ON_ACCENT_CONTRAST`], else black (spec §5, "Accent
/// and gradients").
fn text_on_accent(fill: Color) -> Color {
    if Color::WHITE.contrast_ratio(fill) >= MIN_TEXT_ON_ACCENT_CONTRAST {
        Color::WHITE
    } else {
        Color::BLACK
    }
}

/// Drops what was measured on the default accent and was not captured under
/// the eight (fits-accents.md, 6), so that no fit gives it for another: the
/// chosen source-list row, held too, which then takes the selection's fill, and such a
/// list's text and icons in the accent, which take its text's colour
/// ([`sidebar`]), the held arrow of an editable combo box, which stays as at
/// rest ([`combo_box`]), the calendar's today, which is as any day
/// ([`calendar`]), the selected tab, which takes the accent's ([`tab`]), the
/// hovered checked toolbar button, which keeps its rest fill ([`toolbar`]),
/// the highlighted menu item where it is not the fit's ([`menu`]), and the
/// token's tint, which is then not stated ([`tag`]). Once dropped,
/// they stay dropped: a later layer that lays the preset's accent back (a
/// palette's or the explicit accent over a system accent) compares it with
/// the accent then in force, not the preset's, and does not restore them,
/// which leaves the unmeasured rest fill rather than a colour measured for
/// another accent.
fn drop_accent_measurements(c: &mut SchemeColors) {
    c.tag_fill = None;
    c.sidebar_selected = None;
    c.sidebar_pressed = None;
    for ink in [
        &mut c.source_list.unfocused_label,
        &mut c.source_list.icon,
        &mut c.source_list.unfocused_icon,
    ] {
        *ink = ink.and_then(SourceInk::without_accent);
    }
    c.combo_edit_held = None;
    c.calendar.today = None;
    c.tab_selected = None;
    c.toolbar_checked_hover = None;
    c.menu_row = None;
}

/// The fonts the system states for widgets of their own: the menu's
/// (`menu_font`), the tooltip's (`tooltip_font`) and the window title's
/// (`title_bar_font`).
#[derive(Clone, Copy, Default)]
struct SystemFonts<'a> {
    /// The menu's.
    menu: Option<&'a OsFont>,
    /// The tooltip's.
    tooltip: Option<&'a OsFont>,
    /// The window title's.
    title_bar: Option<&'a OsFont>,
}

impl<'a> SystemFonts<'a> {
    /// The fonts `system` states.
    fn of(system: Option<&'a SystemOverrides>) -> Self {
        let Some(s) = system else {
            return Self::default();
        };
        Self {
            menu: s.menu_font.as_ref(),
            tooltip: s.tooltip_font.as_ref(),
            title_bar: s.title_bar_font.as_ref(),
        }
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
    on_its_line(font)
}

/// `text` with the baseline and the line gap AppKit gives its own fonts at
/// its size ([`FONT_LINES`]); with neither where the face is another or the
/// size was not read.
fn on_its_line(mut text: TextStyle) -> TextStyle {
    let of_appkit = is_macos_system_ui_family(&text.family)
        || is_macos_system_mono_family(&text.family)
        || text.family.starts_with(APPKIT_FAMILY);
    let line = FONT_LINES
        .into_iter()
        .filter(|_| of_appkit && text.style == FontStyle::Normal)
        .find(|(size, ..)| (size - text.size_px).abs() < f32::EPSILON);
    text.centre_baseline = line.map(|(_, baseline, height)| baseline - height / 2.0);
    text.line_gap = line.map(|_| 0.0);
    text
}

/// `text` with its baseline `baseline` below the middle of its box, where
/// AppKit places its line apart from the middle; unstated where the font's
/// own is.
fn standing(mut text: TextStyle, baseline: f32) -> TextStyle {
    text.centre_baseline = text.centre_baseline.and(Some(baseline));
    text
}

/// The baseline and the line gap `text` states, for a part that states
/// nothing else of the font it is lettered in.
fn line_props(text: &TextStyle) -> impl Iterator<Item = TextProp> + use<> {
    text.centre_baseline
        .map(TextProp::CentreBaseline)
        .into_iter()
        .chain(text.line_gap.map(TextProp::LineGap))
}

/// `text` at the size `size`, where given, and the weight `weight`: a
/// widget's font that states its size or weight and takes its other fields
/// from the UI font (0.7.2's `resolve_font_inheritance`).
fn resized(
    mut text: TextStyle,
    size: Option<FontSize>,
    weight: u16,
    units: FontUnits,
) -> TextStyle {
    if let Some(size) = size {
        text.size_px = font_px(size, units);
        text.defined_size = Some(size);
    }
    text.weight = weight;
    on_its_line(text)
}

/// How a font size becomes logical pixels: the font DPI and the text scale
/// (spec §6, resolution step 2).
#[derive(Clone, Copy)]
struct FontUnits {
    /// The font DPI: the system's (`SystemOverrides::font_dpi`), else
    /// [`FONT_DPI`].
    dpi: f32,
    /// The text scale, `effective.text_scale`.
    text_scale: f32,
}

/// A font size in logical pixels: converted at the font DPI, times the text
/// scale, not rounded (spec §6, resolution step 2).
fn font_px(size: FontSize, units: FontUnits) -> f32 {
    linear_font_px(size, units.dpi, units.text_scale, None)
}

/// The line height of a style of `size` at the multiplier `multiplier`, in
/// logical pixels: the multiplier times the size, in its unit, converted at
/// the font DPI (0.7.2's `resolve_text_scale_entry`,
/// `src/resolve/inheritance.rs`, then its conversion in `validate`; spec §4,
/// `Typography`), times the text scale.
fn line_height_px(size: FontSize, multiplier: f32, units: FontUnits) -> f32 {
    let size = match size {
        FontSize::Pt(v) => FontSize::Pt(v * multiplier),
        FontSize::Px(v) => FontSize::Px(v * multiplier),
    };
    font_px(size, units)
}

/// A font as 0.7.2 resolves it: its family, size, weight and style stated,
/// the style normal, which no macOS TOML states (`src/resolve/validate_helpers.rs`,
/// `require_font`); and `color`, where given.
fn font(
    family: &str,
    size: FontSize,
    weight: u16,
    color: Option<Color>,
    units: FontUnits,
) -> TextStyle {
    let mut font = TextStyle {
        family: Arc::from(family),
        size_px: font_px(size, units),
        defined_size: Some(size),
        weight,
        style: FontStyle::Normal,
        stated: TextStated::FAMILY | TextStated::SIZE_PX | TextStated::WEIGHT | TextStated::STYLE,
        ..TextStyle::default()
    };
    if let Some(color) = color {
        font.color = color;
        font.stated |= TextStated::COLOR;
    }
    on_its_line(font)
}

/// A text-scale entry of the UI font `body` as 0.7.2 resolves it: its size,
/// weight and line height (`line_pt`, in points as the size) stated, nothing
/// else (0.7.2's `TextScaleEntry`), and the baseline and the line gap of the
/// UI font at that size.
fn text_scale_entry(
    body: &TextStyle,
    size_pt: f32,
    weight: u16,
    line_pt: f32,
    units: FontUnits,
) -> TextStyle {
    let size = FontSize::Pt(size_pt);
    let set = resized(body.clone(), Some(size), weight, units);
    TextStyle {
        size_px: font_px(size, units),
        defined_size: Some(size),
        weight,
        line_height: font_px(FontSize::Pt(line_pt), units),
        centre_baseline: set.centre_baseline,
        line_gap: set.line_gap,
        stated: TextStated::SIZE_PX | TextStated::WEIGHT | TextStated::LINE_HEIGHT,
        ..TextStyle::default()
    }
}

/// The text styles: the UI and monospace fonts in the window's text colour
/// (0.7.2: `defaults.font.color` is `defaults.text_color`, and
/// `defaults.mono_font`'s is `defaults.font`'s, where unstated:
/// `resolve_defaults_internal`), the body's line height by the text-scale
/// rule (spec §4); 0.7.2's text scale as the caption (`caption`), the
/// headline (`section_heading`), the first title (`dialog_title`) and the
/// display (`display`). Sizes convert at the font DPI and scale by the text
/// scale (`units`); each keeps its unscaled size as its `defined_size`. The
/// system's UI font (`ui_font`, 0.7.2's `defaults.font` from
/// `NSFont.systemFontOfSize`) is laid over the body, and so its size gives
/// the body's line height; the system's monospaced font (`monospace_font`,
/// `defaults.mono_font`) over the monospace.
fn typography(
    g: &Generation,
    colors: &ColorRoles,
    system: Option<&SystemOverrides>,
    units: FontUnits,
) -> Typography {
    let ui = system.and_then(|s| s.ui_font.as_ref());
    let mono = system.and_then(|s| s.monospace_font.as_ref());
    let body_size = FontSize::Pt(g.font_size_pt);
    let text = colors.window.foreground;
    let mut body = laid_over(
        font(g.font_family, body_size, g.font_weight, text, units),
        ui,
        units,
    );
    let line_size = ui.and_then(|f| f.size).unwrap_or(body_size);
    body.line_height = line_height_px(line_size, LINE_HEIGHT, units);
    body.stated |= TextStated::LINE_HEIGHT;
    // The monospace font's line height, which no source states: the multiplier times its size
    // (spec §4, `Typography`: `body` and `monospace` follow a slot's rule).
    let mono_size = FontSize::Pt(g.mono_size_pt);
    let mut monospace = laid_over(
        font(g.mono_family, mono_size, g.mono_weight, text, units),
        mono,
        units,
    );
    monospace.line_height = line_height_px(
        mono.and_then(|f| f.size).unwrap_or(mono_size),
        LINE_HEIGHT,
        units,
    );
    monospace.stated |= TextStated::LINE_HEIGHT;
    let entry = |size, weight, line| Some(text_scale_entry(&body, size, weight, line, units));
    let display = entry(g.display_size_pt, g.display_weight, LARGE_TITLE_LINE_PT);
    let title1 = entry(
        g.dialog_title_size_pt,
        g.dialog_title_weight,
        TITLE1_LINE_PT,
    );
    let headline = entry(
        g.section_heading_size_pt,
        g.section_heading_weight,
        HEADLINE_LINE_PT,
    );
    let caption = entry(g.caption_size_pt, g.caption_weight, CAPTION_LINE_PT);
    Typography {
        display,
        title1,
        title2: None,
        title3: None,
        title4: None,
        headline,
        body,
        callout: None,
        subheadline: None,
        caption,
        monospace,
        line_height_multiplier: LINE_HEIGHT,
        fallbacks: Arc::from([]),
        emoji_family: None,
        // `typography.rendering`: every glyph's pixels are grey, none tinted (measured,
        // measured/macos.md A18, measured/macos-rows.md MAC-7.1); `smoothing` is the user's own
        // setting, unstated where there is none (MAC-7.2); no glyph is fitted to the pixels
        // (MAC-61.18)
        rendering: TextRendering::new(
            Some(Antialiasing::Grayscale),
            Some(FontHinting::None),
            None,
            system
                .and_then(|s| s.text_rendering)
                .and_then(|rendering| rendering.smoothing),
            None,
        ),
        composition_underline: None,
        // `typography.mnemonic_underline`: macOS has neither the line nor the key
        // (docs/todo_v0.8.4_desktops-spec.md §2.1)
        mnemonic_underline: Some(MnemonicUnderline::NoMnemonics),
        font_dpi: units.dpi,
        // `typography.font_whole_pixels`: a size is not rounded (measured,
        // measured/macos-rows.md MAC-61.18)
        font_whole_pixels: Some(false),
        text_metrics: None,
        mnemonic_line: None,
        mnemonic_delay_ms: None,
    }
}

// ---------------------------------------------------------------------------
// The widgets
// ---------------------------------------------------------------------------

/// The marks: the check, round at its ends and corners, and the half-checked
/// box's bar, each in the check box's own square, and the combo box's arrow.
fn marks(g: &Generation) -> Marks {
    let line = |points: [[f32; 2]; 3]| MarkShape::Lines {
        lines: Arc::from([Arc::from(points)]),
        round: true,
    };
    Marks {
        check: Some(line(g.check_mark)),
        mixed: Some(MarkShape::Boxes {
            boxes: Arc::from([g.mixed_mark]),
            corner_radius: g.mixed_mark_radius,
        }),
        arrow: Some(line(g.arrow_mark)),
    }
}

/// A part's fill of one colour.
fn fill(color: Color) -> PartProp {
    PartProp::Fill(Paint::Solid(color))
}

/// A part's fill in `paint`, one colour or a gradient.
fn painted(paint: &Paint) -> PartProp {
    PartProp::Fill(paint.clone())
}

/// A part's outline in `color`, inside its edge, at the default border width
/// (0.7.2: a widget's `border.line_width` is `defaults.border.line_width`
/// where unstated, `resolve_border_inheritance`).
fn outline(layout: &LayoutMetrics, color: Color) -> PartProp {
    PartProp::Stroke(Stroke::uniform(layout.border_width, color))
}

/// The shadow in `layers`, or none.
fn shadows(layers: Option<Shadow>) -> PartProp {
    PartProp::Shadows(layers.map(Arc::<[ShadowLayer]>::from))
}

/// A disabled control's shadow: its enabled one at half its strength
/// (measured, measured/macos-rows.md MAC-CTL-2.1, MAC-CTL-3.1).
fn disabled_shadow(layers: Shadow) -> Shadow {
    layers.map(at_half)
}

/// `layer` at half its strength.
fn at_half(layer: ShadowLayer) -> ShadowLayer {
    ShadowLayer {
        color: layer.color.mul_alpha(0.5),
        ..layer
    }
}

/// Corners of `radius` in the curve fitted to the part's own
/// ([`Generation::fitted_curve`]).
fn fitted_corners(g: &Generation, radius: f32) -> PartProp {
    PartProp::Corners(Corners {
        radius: CornerRadius::Uniform(radius),
        curve: g.fitted_curve,
    })
}

/// No shadow where the TOML states `shadow_enabled = false`; nothing where
/// it states `true`, as 0.7.2 gives a shadow no geometry (spec §5, notes to
/// the table).
fn no_shadow(enabled: bool) -> Option<PartProp> {
    (!enabled).then_some(PartProp::Shadows(None))
}

/// `builder` with the exact `thickness` across its part: the width of a
/// vertical part, the height of a horizontal one.
fn across(
    builder: RuleBuilder<PartStyle, PartProp>,
    thickness: f32,
) -> RuleBuilder<PartStyle, PartProp> {
    across_at(builder, RuleSelector::on(WidgetState::NONE), thickness)
}

/// [`across`] where `at` holds.
fn across_at(
    builder: RuleBuilder<PartStyle, PartProp>,
    at: RuleSelector,
    thickness: f32,
) -> RuleBuilder<PartStyle, PartProp> {
    builder
        .rule(
            at.orientation(Orientation::Vertical),
            [
                PartProp::MinSize([Some(thickness), None]),
                PartProp::MaxSize([Some(thickness), None]),
            ],
        )
        .rule(
            at.orientation(Orientation::Horizontal),
            [
                PartProp::MinSize([None, Some(thickness)]),
                PartProp::MaxSize([None, Some(thickness)]),
            ],
        )
}

/// The change at once of a part whose looks a recording was read to change so,
/// but for what [`Generation::motions`] states: of the slider's groove, the
/// fields, the lists, the tabs, the toolbar's buttons, the scroll bars, the
/// menus and the tooltip as they come (measured, measured/macos-rows.md
/// MAC-64.2 to MAC-64.7, MAC-64.11, MAC-64.12, MAC-65.26 to MAC-65.36, MAC-67.2
/// to MAC-67.9, MAC-67.13).
fn at_once() -> [PartProp; 1] {
    [PartProp::Transition(Some(AT_ONCE))]
}

/// The ring of a control that has the focus (0.7.2's `defaults.focus_ring_*`).
fn control_ring(g: &Generation, roles: &ColorRoles, motion: Motion) -> FocusIndicator {
    let ring = FocusIndicator::new(
        FocusKind::Ring,
        // `focus_ring.stroke`, `focus_ring.offset`: platform-facts.md (§2.1.5); measured,
        // measured/macos.md R2, measured/macos-rows.md F2F-3.3
        Stroke::uniform(g.focus_ring_width, roles.focus_ring),
        Stroke::None,
        g.focus_ring_offset,
        None,
        // `focus_ring.trigger`: a click gives no control but a text field the focus, and no
        // ring; the field's own says so ([`input`]) (measured, measured/macos-rows.md F2F-2.1,
        // F2F-2.2)
        Some(FocusTrigger::KeyboardOnly),
    );
    timed(ring, motion)
}

/// `ring` as AppKit brings it and takes it away: over [`RING_COMES`] from
/// [`RING_TRAVEL`] outside, and gone in one frame, Reduce Motion on or off (measured,
/// measured/macos-rows.md MAC-16.1, MAC-16.3, RUNA-3.1, RUNA-3.4, MAC-60.41).
fn timed(mut ring: FocusIndicator, motion: Motion) -> FocusIndicator {
    ring.transition = Some(transition(RING_COMES, motion));
    ring.exit_transition = Some(AT_ONCE);
    ring.travel = Some(RING_TRAVEL);
    ring
}

/// The same ring on the one part of a control it goes round: the box of a
/// check box, the circle of a radio button, a switch's track, a slider's knob,
/// a segment, each 3 past that part's edge, not round the label or the rest
/// of the control (measured, measured/macos-rows.md F2F-3.1, F2F-3.2).
fn part_ring(g: &Generation, roles: &ColorRoles, motion: Motion) -> PartProp {
    PartProp::Focus(Some(Arc::new(control_ring(g, roles, motion))))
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

/// The text of a disabled button, field, segment and menu item, and of a menu's
/// shortcuts and headings ([`SchemeColors::control_disabled_text`]).
fn disabled_text(c: &SchemeColors, roles: &ColorRoles) -> Color {
    // `defaults.disabled_text_color`: platform-facts.md (§2.1.3)
    c.control_disabled_text.unwrap_or(roles.disabled_text)
}

/// `rules` with the size a label has in each other control size
/// ([`Generation::label_sizes_pt`]), in proportion to the UI font `body`, with
/// its line there.
fn in_control_sizes<M: Default>(
    rules: RuleBuilder<TextStyle, TextProp, M>,
    g: &Generation,
    body: &TextStyle,
) -> RuleBuilder<TextStyle, TextProp, M> {
    g.label_sizes_pt.iter().fold(rules, |rules, &(size, pt)| {
        let own = at_size(g, body, pt);
        rules.rule(
            RuleSelector::on(WidgetState::NONE).size(size),
            std::iter::once(TextProp::SizePx(own.size_px)).chain(line_props(&own)),
        )
    })
}

/// The UI font `body` at `pt`, in proportion to its own size, on its line.
fn at_size(g: &Generation, body: &TextStyle, pt: f32) -> TextStyle {
    on_its_line(TextStyle {
        size_px: body.size_px * pt / g.font_size_pt,
        ..body.clone()
    })
}

/// The push button: its fill with no line, its shadow where it casts one
/// ([`SchemeColors::button_shadow`]), its radius, its padding and least
/// size; hovered as at rest, the measured pressed fill and the disabled fill;
/// checked and the primary variant in the accent's fills, at rest and
/// pressed ([`AccentPaints::toggle`], [`AccentPaints::button`]), lettered as
/// what lies on the accent ([`on_accent`],
/// [`SchemeColors::on_accent_pressed`]); checked and disabled in its own fill and, on
/// `macos-tahoe`, its own label colour. Its text keeps its colour hovered,
/// takes
/// [`SchemeColors::button_pressed_foreground`] pressed where stated, and is
/// the disabled text when disabled (`defaults.disabled_text_color`). The flat
/// variant is AppKit's borderless button, with no outline in any state and
/// no fill but the checked one, lettered in its measured labels where the
/// generation states them ([`SchemeColors::button_flat_foreground`]). The
/// destructive variant is the push button lettered in its measured red, on
/// `macos-tahoe` on its measured tint, read at rest alone. The other control
/// sizes have their least heights, and on `macos-tahoe` their corners, their
/// rooms beside the title and their labels' sizes.
fn button(
    c: &SchemeColors,
    g: &Generation,
    paints: &AccentPaints,
    roles: &ColorRoles,
    typography: &Typography,
    layout: &LayoutMetrics,
    system: Option<&SystemOverrides>,
) -> ButtonWidget {
    let variant = |variant: ButtonVariant, state: WidgetState| {
        RuleSelector::on(state).matcher(ButtonMatcher {
            variant: Some(variant),
            shape: None,
        })
    };
    let primary = |state: WidgetState| variant(ButtonVariant::Primary, state);
    // Hovered, the two as at rest, as every push button is (below), stated after the rule at rest
    // (spec §2, `from_state`); pressed, a destructive button was not read on the alert's tint.
    // Switched on, it is every button's that is: the red on the accent's fill is no look of AppKit's
    // (macos-rows.md MAC-50.9).
    let primary_at_rest = || {
        [
            primary(WidgetState::NONE),
            primary(WidgetState::HOVER).except(WidgetState::DISABLED),
        ]
    };
    let destructive_at_rest = || {
        [
            variant(ButtonVariant::Destructive, WidgetState::NONE).except(WidgetState::CHECKED),
            variant(ButtonVariant::Destructive, WidgetState::HOVER)
                .except(WidgetState::DISABLED)
                .except(WidgetState::PRESSED)
                .except(WidgetState::CHECKED),
        ]
    };
    let flat = |state: WidgetState| variant(ButtonVariant::Flat, state);
    // No stroke, its shadow alone: on macOS 15 the bezel's first pixel is its fill (measured,
    // macos.md 43), on macOS 26 too (`docs/facts/macos/button.toml` on `v0.8.0-rc1` at
    // `78ee0efd`, os-probe run 41006842699, layers-key-push.toml
    // `key.push.<appearance>.normal.regular-plain.stroke` absent). Under Increase Contrast, the
    // line of [`ContrastEdges::control`]; on the accent's fills, the accent's own.
    let edge = c.contrast_edges.control;
    let [stroke, disabled_stroke] = ContrastEdges::strokes(edge);
    let on_accent_stroke = edge.map(|_| paints.button_stroke());
    // Hovered, the bezel as at rest: hover draws nothing on a push button, every hovered push
    // button differs from its normal capture in 0 pixels (`docs/facts/macos/state-models.toml` on
    // `v0.8.0-rc1`, `hover` not an axis; os-probe runs 41006842699, macOS 15, and 40969040283,
    // macOS 26, button-pass/probe.toml `…hovered.regular-*.diff_from_normal`). Pressed, the
    // measured fill; where no stroke is drawn, none pressed either (layers-key-push.toml
    // `key.push.<appearance>.pressed.regular-plain.stroke` absent, run 41006842699, macOS 26);
    // where one is, the edge as at rest (macOS 15: the pressed bezel's outermost pixels are the
    // rest ones byte for byte, os-probe run 45198750893 `*.pressed.push` against
    // `*.normal.push`).
    let held = c.contrast_edges.held_stroke();
    let pressed = c
        .button_pressed
        .map(|pressed| [fill(pressed), held.unwrap_or_else(|| stroke.clone())]);
    let sized = RuleBuilder::new(PartStyle::default()).base([
        fill(c.button_background),
        stroke.clone(),
        // `button.border.corner_radius`: platform-facts.md (§2.3, §2.1.6)
        fitted_corners(g, layout.corner_radius),
        PartProp::Padding(Edges::new(
            g.button_padding_top,
            g.button_padding_horizontal,
            g.button_padding_bottom,
            g.button_padding_horizontal,
        )),
        PartProp::MinSize([Some(g.button_min_width), Some(g.button_min_height)]),
        // `button.body.margin`: none: AppKit lays a push button out by the body it draws
        // (measured, measured/macos-rows.md MAC-RDS-1.1, MAC-RDS-1.2)
        PartProp::Margin(Edges::all(0.0)),
        // `button.body.transition` (measured, measured/macos-rows.md MAC-60.9)
        PartProp::Transition(Some(AT_ONCE)),
    ]);
    let sized = if c.button_shadow.is_some() {
        // The default button and a checked toggle of macOS 15 cast a shadow of their own, blue in
        // light, whose layers were not fitted (macos-rows.md MAC-50.9): theirs is not stated.
        sized.rules(
            [
                ButtonVariant::Standard,
                ButtonVariant::Secondary,
                ButtonVariant::Destructive,
                ButtonVariant::Outlined,
                ButtonVariant::Glass,
                ButtonVariant::Link,
            ]
            .map(|kind| variant(kind, WidgetState::NONE).except(WidgetState::CHECKED)),
            [shadows(c.button_shadow)],
        )
    } else {
        sized.base([shadows(None)])
    };
    let sized = g
        .button_sizes
        .iter()
        .fold(sized, |body, &(size, height, radius)| {
            body.rule(
                RuleSelector::on(WidgetState::NONE).size(size),
                radius
                    .map(|r| fitted_corners(g, r))
                    .into_iter()
                    .chain([PartProp::MinSize([Some(g.button_min_width), Some(height)])]),
            )
        });
    let sized = g
        .button_side_sizes
        .iter()
        .fold(sized, |body, &(size, room)| {
            body.rule(
                RuleSelector::on(WidgetState::NONE).size(size),
                [PartProp::PaddingSides(
                    Edges::symmetric(0.0, room),
                    EdgeFlags::LEFT | EdgeFlags::RIGHT,
                )],
            )
        });
    let body = sized
        .rule(
            RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
            [fill(c.button_background), stroke],
        )
        .rules(
            pressed
                .as_ref()
                .map(|_| RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED)),
            pressed.into_iter().flatten(),
        )
        // The borderless button (`bordered` NO) draws no fill: on macOS 15 at rest, pressed and
        // disabled (measured, os-probe run 41006842699, os-probe-macos-15/layers-key-styles_b.toml
        // `key.styles_b.aqua.<state>.mini-flat.fill` absent; `docs/facts/macos/button.toml` on
        // `v0.8.0-rc1` at `78ee0efd`, `button.body.fill` preset:macos-monterey variants [flat]);
        // on macOS 26 at rest (the same run, os-probe-macos-26/layers-key-styles_b.toml
        // `key.styles_b.aqua.normal.mini-flat.fill` absent; those facts' `button.body.fill`
        // preset:macos-tahoe variants [flat]), pressed with an image (os-probe run 42272240639,
        // layers-key-image_b.toml `key.image_b.<appearance>.pressed.regular-flat.fill` absent) and
        // disabled as disabled and pressed (`key.styles_b.<appearance>.disabled_pressed.*-flat.fill`
        // absent; a disabled and pressed button draws as a disabled one, below); hovered as at
        // rest. Before the checked rules, as no checked borderless button was measured: a checked
        // one keeps the toggle's fill.
        .rules(
            [
                flat(WidgetState::NONE),
                flat(WidgetState::HOVER).except(WidgetState::DISABLED),
                flat(WidgetState::PRESSED).except(WidgetState::DISABLED),
            ],
            [PartProp::Fill(Paint::None)],
        )
        .rule(
            RuleSelector::on(WidgetState::CHECKED),
            std::iter::once(painted(&paints.toggle)).chain(on_accent_stroke.clone()),
        )
        .rule(
            RuleSelector::on(WidgetState::CHECKED | WidgetState::PRESSED)
                .except(WidgetState::DISABLED),
            [painted(&paints.toggle_pressed)],
        )
        .rules(
            primary_at_rest(),
            std::iter::once(painted(&paints.button)).chain(on_accent_stroke),
        )
        .rule(
            primary(WidgetState::PRESSED).except(WidgetState::DISABLED),
            std::iter::once(painted(&paints.button_pressed))
                .chain(c.contrast_edges.held_stroke_over(&paints.button_pressed)),
        )
        .rules(
            c.button_destructive
                .into_iter()
                .flat_map(|_| destructive_at_rest()),
            c.button_destructive.map(fill),
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            std::iter::once(fill(c.button_disabled)).chain(edge.map(|_| disabled_stroke)),
        )
        .rule(flat(WidgetState::DISABLED), [PartProp::Fill(Paint::None)])
        .rule(
            RuleSelector::on(WidgetState::CHECKED | WidgetState::DISABLED),
            std::iter::once(painted(&paints.toggle_disabled))
                .chain(paints.disabled_contrast_stroke()),
        )
        // The borderless button (`bordered` NO) draws no outline, after the push button's rules
        // so that its own win: on macOS 15 at rest, pressed and disabled (measured, os-probe run
        // 41006842699, layers-key-styles_b.toml `key.styles_b.<appearance>.<state>.*-flat.stroke`
        // absent; `docs/facts/macos/button.toml` on `v0.8.0-rc1` at `78ee0efd`,
        // `button.body.stroke` preset:macos-monterey variants [flat]); on macOS 26 no button draws
        // one (the same run, `os-probe-macos-26/layers-key-push.toml`
        // `key.push.<appearance>.<state>.*-plain.stroke` absent; those facts' `button.body.stroke`
        // preset:macos-tahoe); hovered as at rest (hover not an axis, as above). Stated for each
        // state the push button states one for (spec §2, `from_state`).
        .rules(
            [
                flat(WidgetState::NONE),
                flat(WidgetState::HOVER).except(WidgetState::DISABLED),
                flat(WidgetState::PRESSED).except(WidgetState::DISABLED),
            ],
            [PartProp::Stroke(Stroke::None)],
        )
        .rules(
            c.button_shadow
                .map(|_| RuleSelector::on(WidgetState::DISABLED)),
            c.button_shadow
                .map(|layers| shadows(Some(disabled_shadow(layers)))),
        )
        // The shadow is the bezel's (macos.md 25): the borderless button has none.
        .rules(
            c.button_shadow
                .into_iter()
                .flat_map(|_| [flat(WidgetState::NONE), flat(WidgetState::DISABLED)]),
            [shadows(None)],
        )
        .build();
    // Hovered, the label as at rest (the measurement above); pressed, the measured label where
    // the generation states one, else as at rest.
    let on_fill = paints.button_text.unwrap_or(on_accent(c, roles));
    let label = RuleBuilder::new(label(&typography.body, Some(c.button_foreground)));
    let label = in_control_sizes(label, g, &typography.body)
        .rule(
            RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
            [TextProp::Color(c.button_foreground)],
        )
        .rule(
            RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
            [TextProp::Color(
                c.button_pressed_foreground.unwrap_or(c.button_foreground),
            )],
        )
        // The borderless button's own labels where the generation states them, at rest and
        // hovered, pressed, and disabled (below); before the checked rules, as no checked
        // borderless button was measured, as for its fill.
        .rules(
            c.button_flat_foreground.into_iter().flat_map(|_| {
                [
                    flat(WidgetState::NONE),
                    flat(WidgetState::HOVER).except(WidgetState::DISABLED),
                ]
            }),
            c.button_flat_foreground
                .map(|(rest, _, _)| TextProp::Color(rest)),
        )
        .rules(
            c.button_flat_foreground
                .map(|_| flat(WidgetState::PRESSED).except(WidgetState::DISABLED)),
            c.button_flat_foreground
                .map(|(_, pressed, _)| TextProp::Color(pressed)),
        )
        .rules(
            std::iter::once(RuleSelector::on(WidgetState::CHECKED)).chain(primary_at_rest()),
            [TextProp::Color(on_fill)],
        )
        .rules(
            [
                RuleSelector::on(WidgetState::CHECKED | WidgetState::PRESSED),
                primary(WidgetState::PRESSED),
            ],
            [TextProp::Color(c.on_accent_pressed.unwrap_or(on_fill))],
        )
        .rules(
            destructive_at_rest(),
            [TextProp::Color(c.button_destructive_foreground)],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            // `button.disabled_text_color`: platform-facts.md (§2.3, §2.1.3)
            [TextProp::Color(disabled_text(c, roles))],
        )
        .rules(
            c.button_flat_foreground
                .and_then(|(_, _, disabled)| disabled)
                .map(|_| flat(WidgetState::DISABLED)),
            c.button_flat_foreground
                .and_then(|(_, _, disabled)| disabled)
                .map(TextProp::Color),
        )
        .rules(
            c.button_checked_disabled_foreground
                .map(|_| RuleSelector::on(WidgetState::CHECKED | WidgetState::DISABLED)),
            c.button_checked_disabled_foreground.map(TextProp::Color),
        )
        .build();
    // `button.icon`: in a box of 16, in the label's colour in every state (measured,
    // measured/macos-rows.md MAC-61.1)
    let icon = label.followed_by(
        IconStyle {
            size: BUTTON_ICON_SIZE,
            color: c.button_foreground,
            stated: IconStated::SIZE | IconStated::COLOR,
            ..IconStyle::default()
        },
        |prop| match prop {
            TextProp::Color(color) => Some(IconProp::Color(*color)),
            _ => None,
        },
    );
    let mut button = ButtonWidget::new(
        WidgetOrigin::Native,
        body,
        label,
        icon,
        g.button_icon_text_gap,
        // `button.disabled_opacity`: platform-facts.md (§2.3, §2.1.6)
        Some(roles.disabled_opacity),
    );
    button.icon_inset = g.button_icon_inset;
    // `button.interaction`, `button.takes_tab`: no press gives the focus, and Tab gives it with Full
    // Keyboard Access on alone (measured, measured/macos-rows.md F2F-1.1, F2F-1.2, F2F-2.1)
    button.interaction = Some(ButtonInteraction::NsButton);
    button.takes_tab = Some(full_keyboard_access(system));
    button
}

/// Whether the system has Full Keyboard Access on: Tab then goes to every
/// control, else to text fields and lists alone (measured,
/// measured/macos-rows.md F2F-1.1, F2F-1.2). Not read, it counts as off.
fn full_keyboard_access(system: Option<&SystemOverrides>) -> bool {
    system.and_then(|s| s.full_keyboard_access) == Some(true)
}

/// The box of a check box or the circle of a radio button, which 0.7.2's
/// `checkbox.*` serves both: the unchecked fill in the unchecked outline,
/// with its shadow where it casts one ([`SchemeColors::checkbox_shadow`]), of
/// an exact size, its line in `edges`; hovered as at rest, pressed in the
/// scheme's pressed fill; checked or half checked, the accent's fills
/// ([`AccentPaints::check`]) with
/// no line but Increase Contrast's ([`AccentPaints::edge`]): the checked
/// box's edge pixels are its fill's (os-probe run 45198750893, macOS 26, and on macOS 15 shades of it, `*.normal.checkbox_on`
/// `edge_*`), and the checked circle, whose edge was not read there, shares
/// the box's look; disabled, the scheme's disabled fills and edge.
fn indicator(
    c: &SchemeColors,
    g: &Generation,
    paints: &AccentPaints,
    layout: &LayoutMetrics,
    edges: IndicatorEdges,
) -> RuleBuilder<PartStyle, PartProp> {
    let size = Some(g.checkbox_indicator_width);
    // `checkbox.border.line_width`: platform-facts.md (§2.5, §2.1.6)
    let line = |edge: FieldEdge| edge.stroke(layout.border_width);
    let unchecked = PartProp::Fill(accents::top_to_bottom(c.checkbox_unchecked));
    // Hovered, the edge as at rest (os-probe run 45198750893, macOS 15 and 26,
    // `*.hovered.checkbox_off` and `…checkbox_on` differ from the normal capture in 0 pixels);
    // pressed, the measured edge where the generation states one, else as at rest (macOS 26:
    // every pressed edge pixel is the fill, `*.pressed.checkbox_*` `edge_*`).
    let rest_edge = line(edges.rest);
    let pressed_edge = line(edges.pressed.unwrap_or(edges.rest));
    let held = c.contrast_edges.held_stroke();
    // Disabled, the measured fills and edge (os-probe run 45345116763, macOS 15 and 26,
    // `*.normal.{checkbox,radio}_disabled_{off,on}` `fill`, `edge_*`); checked, the generation's
    // own fill or the accent's. A half checked box was not read disabled: it takes the checked
    // one's, as at rest and pressed the two are drawn alike (fits-accents.md, 2.2 and 3.2).
    let checked_disabled = c
        .checkbox_checked_disabled
        .map(Paint::Solid)
        .or_else(|| paints.check_disabled.clone());
    let on = [WidgetState::CHECKED, WidgetState::INDETERMINATE];
    let indicator = RuleBuilder::new(PartStyle::default())
        .base([
            unchecked.clone(),
            rest_edge.clone(),
            PartProp::MinSize([size; 2]),
            PartProp::MaxSize([size; 2]),
            // `checkbox.indicator`, `radio.indicator`, transition (measured,
            // measured/macos-rows.md MAC-60.10)
            PartProp::Transition(Some(AT_ONCE)),
        ])
        .base((!g.checked_shadow_unfitted).then(|| shadows(c.checkbox_shadow)))
        .rules(
            g.checked_shadow_unfitted.then(|| {
                RuleSelector::on(WidgetState::NONE)
                    .except(WidgetState::CHECKED | WidgetState::INDETERMINATE)
            }),
            [shadows(c.checkbox_shadow)],
        )
        .rules(
            g.checked_shadow_unfitted
                .then_some(RuleSelector::on(WidgetState::DISABLED)),
            [shadows(c.checkbox_shadow.map(disabled_shadow))],
        )
        .rule(
            RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
            [unchecked, rest_edge],
        )
        .rule(
            RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
            [
                fill(c.checkbox_pressed),
                held.clone().unwrap_or(pressed_edge),
            ],
        )
        .rules(
            on.map(RuleSelector::on),
            [painted(&paints.check), paints.check_stroke()],
        )
        .rules(
            on.map(|on| RuleSelector::on(on | WidgetState::PRESSED).except(WidgetState::DISABLED)),
            std::iter::once(painted(&paints.check_pressed))
                .chain(c.contrast_edges.held_stroke_over(&paints.check_pressed)),
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [fill(c.checkbox_disabled), line(edges.disabled)],
        )
        .rules(
            on.map(|on| RuleSelector::on(on | WidgetState::DISABLED)),
            checked_disabled
                .map(PartProp::Fill)
                .into_iter()
                .chain(paints.check_edge_disabled.map(accents::whole_stroke)),
        );
    g.check_sizes.iter().fold(indicator, |rules, check| {
        rules.rule(
            RuleSelector::on(WidgetState::NONE).size(check.size),
            exact([check.width; 2]),
        )
    })
}

/// The line of an [`indicator`] at rest, pressed (`None`: as at rest) and
/// disabled.
#[derive(Clone, Copy)]
struct IndicatorEdges {
    rest: FieldEdge,
    pressed: Option<FieldEdge>,
    disabled: FieldEdge,
}

/// The label of a check box or a radio button: the UI font in its colour, in
/// the other control sizes its own ([`in_control_sizes`]);
/// disabled, the disabled text (0.7.2: `checkbox.disabled_text_color` is
/// `defaults.disabled_text_color` where unstated).
fn check_label(
    g: &Generation,
    roles: &ColorRoles,
    typography: &Typography,
) -> RuleBuilder<TextStyle, TextProp> {
    let label = RuleBuilder::new(label(&typography.body, None));
    in_control_sizes(label, g, &typography.body).rule(
        RuleSelector::on(WidgetState::DISABLED),
        // `checkbox.disabled_text_color`: platform-facts.md (§2.5, §2.1.3)
        [TextProp::Color(roles.disabled_text)],
    )
}

/// The row of a check box or a radio button, its box and its label.
fn check_row() -> RuleBuilder<PartStyle, PartProp> {
    RuleBuilder::new(PartStyle::default()).base([
        PartProp::MinSize([None, Some(CHECK_ROW_HEIGHT)]),
        // `checkbox.container`, `radio.container`, padding, corners: on macOS 26 the box stands at
        // the control's own edges, and nothing is drawn round the two (measured,
        // measured/macos-rows.md F2F-3.2, MAC-RDS-1.8)
        PartProp::Padding(Edges::all(0.0)),
        PartProp::Corners(Corners::uniform(0.0)),
        // `checkbox.container`, `radio.container`, focus: the ring is round the box alone, which
        // states it ([`part_ring`]) (measured, measured/macos-rows.md F2F-3.1, F2F-3.2)
        PartProp::Focus(None),
    ])
}

/// The check box: [`indicator`] with its own corners, a check mark in the
/// colour of [`on_accent`] (0.7.2: `checkbox.indicator_color` is
/// `defaults.accent_text_color` where unstated), disabled in the scheme's
/// disabled mark where it states one, [`check_label`].
fn checkbox(
    c: &SchemeColors,
    g: &Generation,
    paints: &AccentPaints,
    roles: &ColorRoles,
    typography: &Typography,
    layout: &LayoutMetrics,
    motion: Motion,
) -> CheckboxWidget {
    // Hovered and pressed, the mark as at rest (os-probe run 45198750893, macOS 15 and 26:
    // `*.hovered.checkbox_on` differs from the normal capture in 0 pixels; `*.pressed.checkbox_on`
    // `ink` the rest one, macOS 15's dark #dfebfc against #dde8f9 at rest, the core of a mark over
    // a fill that the press changes).
    let mark = IconProp::Color(on_accent(c, roles));
    let checkmark = RuleBuilder::new(IconStyle::default()).base([
        mark.clone(),
        IconProp::Size(g.checkbox_indicator_width),
        IconProp::StrokeWidth(Some(CHECK_MARK_STROKE)),
    ]);
    let checkmark = g
        .check_sizes
        .iter()
        .fold(checkmark, |rules, check| {
            rules.rule(
                RuleSelector::on(WidgetState::NONE).size(check.size),
                std::iter::once(IconProp::Size(check.width)).chain(
                    check
                        .mark_stroke
                        .map(|stroke| IconProp::StrokeWidth(Some(stroke))),
                ),
            )
        })
        .rules(
            [WidgetState::HOVER, WidgetState::PRESSED]
                .map(|state| RuleSelector::on(state).except(WidgetState::DISABLED)),
            [mark],
        )
        .rules(
            c.checkbox_disabled_mark
                .map(|_| RuleSelector::on(WidgetState::DISABLED)),
            c.checkbox_disabled_mark.map(IconProp::Color),
        )
        .build();
    // Hovered, the box's fill as at rest (`*.hovered.checkbox_off`, `…checkbox_on` differ in 0
    // pixels), where 0.7.2 macos-monterey.toml states an uncited hover fill (#e0e0e5 / #444446);
    // pressed, the measured fills and edge.
    let edges = IndicatorEdges {
        rest: c.checkbox_unchecked_border,
        pressed: c.checkbox_pressed_border,
        disabled: c.checkbox_disabled_border,
    };
    let indicator = indicator(c, g, paints, layout, edges).base([
        fitted_corners(g, g.checkbox_corner_radius),
        // `checkbox.indicator.focus` (measured, measured/macos-rows.md F2F-3.1, F2F-3.2)
        part_ring(g, roles, motion),
    ]);
    let indicator = g
        .check_sizes
        .iter()
        .filter_map(|check| Some((check.size, check.corner_radius?)))
        .fold(indicator, |rules, (size, radius)| {
            rules.rule(
                RuleSelector::on(WidgetState::NONE).size(size),
                [fitted_corners(g, radius)],
            )
        })
        .build();
    CheckboxWidget::new(
        WidgetOrigin::Native,
        indicator,
        checkmark,
        check_label(g, roles, typography).build(),
        check_row().build(),
        g.checkbox_label_gap,
        // `checkbox.disabled_opacity`: platform-facts.md (§2.5, §2.1.6)
        Some(roles.disabled_opacity),
    )
}

/// The radio button: [`indicator`] (0.7.2 states no corners for it), a dot
/// of the preset's diameter in the check mark's colour ([`on_accent`]),
/// disabled in the scheme's disabled mark where it states one,
/// [`check_label`].
fn radio(
    c: &SchemeColors,
    g: &Generation,
    paints: &AccentPaints,
    roles: &ColorRoles,
    typography: &Typography,
    layout: &LayoutMetrics,
    motion: Motion,
) -> RadioWidget {
    // Hovered and pressed, the dot as at rest (os-probe run 45345116763, macOS 15 and 26:
    // `*.hovered.radio_on` differs from the normal capture in 0 pixels; `*.pressed.radio_on` holds
    // the rest one's #ffffff, on macOS 26 as its `ink` and `label`, on macOS 15 light as its most
    // common colour; macOS 15's dark #deebfc, the core of a dot over a fill that the press changes).
    let dot_size = Some(g.radio_dot_diameter);
    let dot = RuleBuilder::new(PartStyle::default()).base([
        fill(on_accent(c, roles)),
        PartProp::MinSize([dot_size; 2]),
        PartProp::MaxSize([dot_size; 2]),
        // `radio.dot.transition` (measured, measured/macos-rows.md MAC-60.10)
        PartProp::Transition(Some(AT_ONCE)),
    ]);
    let dot = g
        .check_sizes
        .iter()
        .filter_map(|check| Some((check.size, check.radio_dot?)))
        .fold(dot, |rules, (size, dot)| {
            rules.rule(
                RuleSelector::on(WidgetState::NONE).size(size),
                exact([dot; 2]),
            )
        })
        .rules(
            [WidgetState::HOVER, WidgetState::PRESSED]
                .map(|state| RuleSelector::on(state).except(WidgetState::DISABLED)),
            [fill(on_accent(c, roles))],
        )
        .rules(
            c.checkbox_disabled_mark
                .map(|_| RuleSelector::on(WidgetState::DISABLED)),
            c.checkbox_disabled_mark.map(fill),
        )
        .build();
    // The check box's fills: hovered, the circle as at rest, not 0.7.2's uncited
    // `checkbox.hover_background` (#e0e0e5 / #444446); pressed, the check box's pressed fill
    // (os-probe run 45345116763, macOS 15 and 26: `*.hovered.radio_off` and `…radio_on` differ
    // from the normal capture in 0 pixels; `*.pressed.radio_off` `fill` #f2f2f2 / #ffffff5c on
    // macOS 15, #00000030 / #ffffff30 on macOS 26); pressed, the circle's own measured edge.
    // A circle has no sides to colour apart: its whole line is the box's sides'.
    let edges = IndicatorEdges {
        rest: FieldEdge::all(c.checkbox_unchecked_border.side),
        pressed: c.radio_pressed_border.map(FieldEdge::all),
        disabled: FieldEdge::all(c.checkbox_disabled_border.side),
    };
    RadioWidget::new(
        WidgetOrigin::Native,
        indicator(c, g, paints, layout, edges)
            // `radio.indicator.focus` (measured, measured/macos-rows.md F2F-3.1, F2F-3.2)
            .base([part_ring(g, roles, motion)])
            .build(),
        dot,
        check_label(g, roles, typography).build(),
        check_row().build(),
        g.checkbox_label_gap,
        // `checkbox.disabled_opacity`: platform-facts.md (§2.5, §2.1.6)
        Some(roles.disabled_opacity),
    )
}

/// The list or table view: the list's own background, with no line and no
/// corners stated, as a scroll view's border is its application's choice
/// (macos.md 47); rows of the preset's height, padded, with the alternate
/// row's fill, drawn only where the list asks for it; the selection in from
/// the row's sides and rounded, in its colours (0.7.2: `list.selection_background`
/// and `selection_text_color` are the selection's where unstated); the item
/// text in the window's text (0.7.2: `list.item_font` is `defaults.font`
/// where unstated), which a hovered row keeps (`hover_text_color`:
/// `item_font.color` where unstated) and a disabled one, a pressed one in the
/// selection's text where the press selects it;
/// headers of the preset's height in their own fill and text, over their
/// line, with their separators and the sort arrow. No hover fill
/// (0.7.2: `list.hover_background` unset is the container's fill, "no tint")
/// is stated.
fn list(
    c: &SchemeColors,
    g: &Generation,
    roles: &ColorRoles,
    typography: &Typography,
    units: FontUnits,
    direction: Direction,
) -> ListWidget {
    let container = RuleBuilder::new(PartStyle::default())
        .base([
            fill(c.list_background),
            // `list.container.shadows`: a table casts none on the window round it (measured,
            // measured/macos-rows.md MAC-60.14)
            PartProp::Shadows(None),
            // `list.container.focus`: no ring, its selected row's colour shows the focus
            // (measured, measured/macos-rows.md MAC-30.3, F2F-4.1)
            PartProp::Focus(None),
            // `list.container.padding`: 10 above the first row, none at the sides or below the
            // last (measured, measured/macos-rows.md MAC-60.14, MAC-61.7)
            PartProp::Padding(Edges::new(LIST_PADDING_TOP, 0.0, 0.0, 0.0)),
        ])
        // `list.container.padding`, a table's: none above its header, which stands at the scroll
        // view's top; the 5 between the header and the first row have no property (measured,
        // measured/macos-rows.md MAC-60.14)
        .rule(
            RuleSelector::on(WidgetState::NONE).matcher(ListMatcher {
                variant: Some(ListVariant::Table),
                alternate: None,
            }),
            [PartProp::PaddingSides(Edges::all(0.0), EdgeFlags::TOP)],
        )
        .build();
    let alternate = RuleSelector::on(WidgetState::NONE).matcher(ListMatcher {
        variant: None,
        alternate: Some(true),
    });
    let row = RuleBuilder::new(PartStyle::default())
        .base([
            PartProp::MinSize([None, Some(g.list_row_height)]),
            // `list.row.padding`: 4 above and below the line, 18 across: the label stands 8 inside
            // the selection, which is 10 in from the row's side (measured, macos.md 60)
            PartProp::Padding(Edges::symmetric(
                LIST_PADDING_VERTICAL,
                LIST_HIGHLIGHT_INSET + LIST_LABEL_INSET,
            )),
            // `list.row.focus` (measured, measured/macos-rows.md MAC-30.3)
            PartProp::Focus(None),
            // `list.row.corners`: an alternate row's fill is square, from edge to edge (measured,
            // measured/macos-rows.md MAC-60.58)
            PartProp::Corners(Corners::NONE),
        ])
        .rule(alternate, [fill(c.list_alternate)])
        .build();
    // A selected row in a view without the focus is drawn unemphasized: in a window whose table is
    // not the first responder the row is filled with `unemphasizedSelectedContentBackgroundColor`
    // and its label is `labelColor`, as outside the selection, #dcdcdc / #464646 under #000000d8 /
    // #ffffffd8, measured on macOS 15 and 26 (platform-facts.md (§2.1.3),
    // `selection_inactive_background` and `selection_inactive_text_color`); stated for
    // `SELECTED | UNFOCUSED_VIEW` (spec §3, §5), after the selection's rules.
    let unfocused_selected = WidgetState::SELECTED.union(WidgetState::UNFOCUSED_VIEW);
    // A disabled list dims nothing: its chosen row is such a row too, and the others keep their
    // text (measured, measured/macos-rows.md MAC-62.6, MAC-66.8)
    let disabled_selected = WidgetState::SELECTED.union(WidgetState::DISABLED);
    // Hovered, transparent: the hovered row differs from its normal capture in 0 pixels; pressed,
    // the selection's, as the mouse-down selects the row (os-probe run 45198750893, macOS 15 and
    // 26, `*.hovered.table_row`, `*.pressed.table_row` `fill` #0064e1 / #0059d1), or as at rest
    // where the release does (`Generation::row_selected_at_press`).
    let pressed = if g.row_selected_at_press {
        // `list.selection_background`: platform-facts.md (§2.15, §2.1.3), the pressed row's too
        roles.selection.background
    } else {
        Color::TRANSPARENT
    };
    let highlight = RuleBuilder::new(PartStyle::default())
        // `list.highlight` margin, corners: 10 in from each of the row's sides and none above or
        // below it, rounded (measured, macos.md 110), on macOS 26 and 27 in the continuous curve
        // (fits.md C14)
        .base([
            PartProp::Margin(Edges::symmetric(0.0, LIST_HIGHLIGHT_INSET)),
            fitted_corners(g, g.list_highlight_radius),
            // `list.highlight.stroke`: none (measured, macos.md 110)
            PartProp::Stroke(Stroke::None),
        ])
        .base(at_once())
        .rule(
            RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
            [fill(Color::TRANSPARENT)],
        )
        .rule(
            RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
            [fill(pressed)],
        )
        .rule(
            RuleSelector::on(WidgetState::SELECTED),
            // `list.selection_background`: platform-facts.md (§2.15, §2.1.3)
            [fill(roles.selection.background)],
        )
        .rules(
            roles
                .selection
                .unfocused_background
                .into_iter()
                .flat_map(|_| [unfocused_selected, disabled_selected].map(RuleSelector::on)),
            // `defaults.selection_inactive_background`: platform-facts.md (§2.1.3)
            roles.selection.unfocused_background.map(fill),
        )
        .build();
    // Pressed, the selection's text, white over the pressed fill (the same run's
    // `*.pressed.table_row` `label`, the reads of os-probe run 45208260830), or as at rest where
    // the release selects the row (measured/macos-rows.md MAC-57.22).
    let pressed_label = if g.row_selected_at_press {
        // `list.selection_text_color`: platform-facts.md (§2.15, §2.1.3)
        Some(roles.selection.foreground)
    } else {
        // `list.item_text_color`: platform-facts.md (§2.15, §2.1.3)
        roles.window.foreground
    };
    // `list.item_text_color`: platform-facts.md (§2.15, §2.1.3)
    let item_label = RuleBuilder::new(label(&typography.body, roles.window.foreground))
        .rules(
            pressed_label
                .map(|_| RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED)),
            pressed_label.map(TextProp::Color),
        )
        .rule(
            RuleSelector::on(WidgetState::SELECTED),
            // `list.selection_text_color`: platform-facts.md (§2.15, §2.1.3)
            [TextProp::Color(roles.selection.foreground)],
        )
        .rules(
            roles
                .window
                .foreground
                .map(|_| RuleSelector::on(WidgetState::DISABLED)),
            // `list.item_text_color`: platform-facts.md (§2.15, §2.1.3)
            roles.window.foreground.map(TextProp::Color),
        )
        .rules(
            roles
                .selection
                .unfocused_foreground
                .into_iter()
                .flat_map(|_| [unfocused_selected, disabled_selected].map(RuleSelector::on)),
            // `defaults.selection_inactive_text_color`: platform-facts.md (§2.1.3)
            roles.selection.unfocused_foreground.map(TextProp::Color),
        )
        .build();
    let header_line_width = match c.list_header_line_above {
        Some(_) => LIST_HEADER_LINE_ROW,
        None => g.list_header_line_width,
    };
    let header = RuleBuilder::new(PartStyle::default())
        .base(at_once())
        .base([
            fill(c.list_header_background),
            bottom_line(header_line_width, c.list_header_line),
            PartProp::MinSize([None, Some(g.list_header_height)]),
            // `list.header.padding` (measured, measured/macos-rows.md MAC-61.9)
            PartProp::PaddingSides(
                physical_edges(
                    Edges::new(0.0, LIST_HEADER_PADDING_END, 0.0, LIST_HEADER_PADDING_START),
                    direction,
                ),
                EdgeFlags::LEFT | EdgeFlags::RIGHT,
            ),
        ])
        .base(c.list_header_line_above.map(|color| {
            PartProp::Shadows(Some(Arc::from([ShadowLayer {
                offset_y: -LIST_HEADER_LINE_ROW,
                color,
                inset: true,
                ..ShadowLayer::default()
            }])))
        }))
        .build();
    // `list.header_label`, size: 11, where the rows' labels are 13 (measured,
    // measured/macos-rows.md MAC-60.8)
    let header_label = RuleBuilder::new(resized(
        label(&typography.body, Some(c.list_header_foreground)),
        Some(FontSize::Pt(LIST_HEADER_FONT_PT)),
        typography.body.weight,
        units,
    ))
    .build();
    let header_separator = RuleBuilder::new(PartStyle::default())
        .base([
            fill(c.list_header_separator),
            PartProp::MinSize([
                Some(LIST_HEADER_LINE_WIDTH),
                Some(LIST_HEADER_SEPARATOR_HEIGHT),
            ]),
            PartProp::MaxSize([
                Some(LIST_HEADER_LINE_WIDTH),
                Some(LIST_HEADER_SEPARATOR_HEIGHT),
            ]),
            PartProp::Margin(Edges::symmetric(LIST_HEADER_SEPARATOR_INSET, 0.0)),
        ])
        .build();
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
    // `list.sort_arrow.size`, `list.ascending_arrow_up`: a chevron 7 x 4 pointing up where the
    // column ascends (measured, measured/macos.md A12, measured/macos-rows.md MAC-CTL-11.4), in
    // secondaryLabelColor (MAC-61.9)
    list.sort_arrow = RuleBuilder::new(IconStyle::default())
        .base([
            IconProp::Size(LIST_SORT_ARROW_SIZE),
            IconProp::StrokeWidth(Some(LIST_SORT_ARROW_STROKE)),
            IconProp::Color(c.muted),
        ])
        .build();
    list.sorted_header_weight = Some(LIST_SORTED_HEADER_WEIGHT);
    // `list.item_icon`: secondaryLabelColor, in a chosen row without the focus too, the
    // selection's text in a focused one (measured, measured/macos-rows.md MAC-61.8)
    let selected_icon = IconProp::Color(roles.selection.foreground);
    list.item_icon = RuleBuilder::new(IconStyle::default())
        .base([IconProp::Color(c.muted)])
        .rules(
            g.row_selected_at_press
                .then(|| RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED)),
            [selected_icon.clone()],
        )
        .rule(RuleSelector::on(WidgetState::SELECTED), [selected_icon])
        .rules(
            [unfocused_selected, disabled_selected].map(RuleSelector::on),
            [IconProp::Color(c.muted)],
        )
        .build();
    if c.list_drop_line {
        // `list.drop_indicator`: between two rows a line 2 high in a chosen row's colour and over
        // its width, with no circle at its end (measured, measured/macos-rows.md MAC-63.35)
        list.drop_indicator = RuleBuilder::new(PartStyle::default())
            .base([PartProp::Stroke(Stroke::uniform(
                LIST_DROP_LINE,
                // `list.selection_background`: platform-facts.md (§2.15, §2.1.3)
                roles.selection.background,
            ))])
            .build();
    }
    list.icon_size = Some(g.list_icon.size);
    list.icon_text_gap = Some(g.list_icon.text_gap);
    list.icon_inset = g.list_icon.inset;
    list.ascending_arrow_up = Some(true);
    // `list.grid_shown`, `list.alternate_rows`: a table draws neither its grid nor alternate rows
    // until it is asked (measured, measured/macos.md A12, measured/macos-rows.md MAC-34.2)
    list.grid_shown = Some(false);
    list.alternate_rows = Some(false);
    // `list.striped_highlight_fills_row`: with stripes and the grid's lines the selected row of a
    // table with a header is square from the table's own edge (measured, measured/macos-rows.md
    // MAC-60.58); one of a list without a header keeps its margins and its corners (MAC-63.6)
    list.striped_highlight_fills_row = Some(true);
    // `list.interaction`, `list.takes_focus_at_press`: NSTableView's keys and presses; a click
    // makes the table the first responder and selects the row (measured,
    // measured/macos-rows.md F2I-3.1, F2F-2.3)
    list.interaction = Some(ListInteraction::NsTableView);
    list.takes_focus_at_press = Some(true);
    list.selects_at_press = Some(g.row_selected_at_press);
    list
}

/// The tree, `NSOutlineView` with its default style, alike on macOS 15, 26
/// and 27 (measured, measured/macos-rows.md MAC-60.70, MAC-60.71): the
/// indentation, the arrow's place, its shape open and its colour at rest, and
/// no branch lines. Its closed shape is the same one turned, and the arrow
/// keeps its colour in every state but on a chosen row in the view that has
/// the focus (MAC-63.13, MAC-65.50). The box that takes its press is 12 wide
/// in a plain list and 13 in a source list (MAC-63.12, MAC-65.49), which is no
/// one value, and is not stated.
fn tree(c: &SchemeColors, roles: &ColorRoles, motion: Motion, direction: Direction) -> TreeWidget {
    let rest = IconProp::Color(c.tree_arrow.unwrap_or(c.muted));
    let arrow = RuleBuilder::new(IconStyle::default())
        .base([
            IconProp::Size(TREE_ARROW_SIZE),
            IconProp::StrokeWidth(Some(TREE_ARROW_STROKE)),
            rest.clone(),
        ])
        .rule(
            RuleSelector::on(WidgetState::SELECTED),
            // `list.selection_text_color`: platform-facts.md (§2.15, §2.1.3)
            [IconProp::Color(roles.selection.foreground)],
        )
        .rules(
            [WidgetState::UNFOCUSED_VIEW, WidgetState::DISABLED]
                .map(|state| RuleSelector::on(WidgetState::SELECTED | state)),
            [rest],
        )
        .build();
    let arrow_button = RuleBuilder::new(PartStyle::default())
        .base([PartProp::Margin(physical_edges(
            Edges::new(0.0, 0.0, 0.0, TREE_ARROW_INSET),
            direction,
        ))])
        .build();
    let mut tree = TreeWidget::new(WidgetOrigin::Native, arrow, arrow_button);
    tree.indent = Some(TREE_INDENT);
    tree.arrow_gap = Some(TREE_ARROW_GAP);
    tree.arrow_shape = Some(MarkShape::Lines {
        lines: Arc::from([Arc::from(TREE_ARROW_LINE)]),
        round: true,
    });
    // `tree.toggles_at_press`, `tree.highlight_after_arrow`: at the release, not after it
    // (measured, measured/macos-rows.md MAC-63.13, MAC-63.14, MAC-65.50, MAC-65.51)
    tree.toggles_at_press = Some(false);
    tree.highlight_after_arrow = Some(false);
    tree.rows_transition = Some(transition(TREE_ROWS, motion));
    tree
}

/// The scroll bar: a groove of an exact thickness in the track's colour of
/// the scroller's style and a handle of an exact thickness in the knob's
/// fills and widths of that style, as far from the edge of the view as it
/// stands there: where `overlay`, a knob of one colour, wider hovered and
/// pressed, over a groove that shows only then; else the legacy knob at rest
/// and hovered and pressed, of one width. The groove is `groove_width` thick,
/// ends as far from the ends of the view as the generation's stands there,
/// and the bar overlays the content where `overlay` (the system's scroller
/// width and style, else the preset's).
///
/// The line round the knob lies outside it, so it is a shadow's layer: a
/// stroke's width would count in the knob's. A flat bar's groove's lines were
/// not read (MAC-60.47).
fn scrollbar(
    c: &SchemeColors,
    g: &Generation,
    groove_width: f32,
    overlay: bool,
    direction: Direction,
    motion: Motion,
) -> ScrollbarWidget {
    let [legacy_margin, overlay_margin] = g.scrollbar_thumb_margins;
    let [legacy_line, overlay_line] = c.scrollbar_thumb_lines;
    let active_states = [WidgetState::HOVER, WidgetState::PRESSED];
    let active =
        || active_states.map(|state| RuleSelector::on(state).except(WidgetState::DISABLED));
    let bar_states = [
        WidgetState::HOVER_WITHIN,
        WidgetState::HOVER,
        WidgetState::PRESSED,
    ];
    let on_bar = || bar_states.map(|state| RuleSelector::on(state).except(WidgetState::DISABLED));

    // `scrollbar.track.stroke`, in the columns at the sides of an upright bar
    let track_lines = |lines: [Color; 2]| {
        let [content, edge] = lines.map(|color| StrokeSide {
            width: 1.0,
            paint: Paint::Solid(color),
        });
        let (right, left) = match direction {
            Direction::Ltr => (edge, content),
            Direction::Rtl => (content, edge),
        };
        PartProp::Stroke(Stroke::sides(
            StrokeSide::default(),
            right,
            StrokeSide::default(),
            left,
            StrokeAlign::Outside,
        ))
    };
    let track = RuleBuilder::new(PartStyle::default())
        .base([PartProp::Corners(g.scrollbar_track_corners)])
        .base(at_once());
    let track = if overlay {
        let track = track
            .base([fill(c.scrollbar_track)])
            .rules(on_bar(), [fill(c.scrollbar_track_overlay_active)]);
        match c.scrollbar_track_overlay_lines {
            Some(lines) => track
                // at rest and disabled the groove does not show
                .rules(
                    [
                        RuleSelector::on(WidgetState::NONE).except(
                            WidgetState::HOVER_WITHIN | WidgetState::HOVER | WidgetState::PRESSED,
                        ),
                        RuleSelector::on(WidgetState::DISABLED),
                    ],
                    [PartProp::Stroke(Stroke::None)],
                )
                .rules(
                    on_bar().map(|selector| selector.orientation(Orientation::Vertical)),
                    [track_lines(lines)],
                ),
            None => track.base([PartProp::Stroke(Stroke::None)]),
        }
    } else {
        let track = track.base([fill(c.scrollbar_track_legacy)]);
        match c.scrollbar_track_legacy_lines {
            Some(lines) => track.rule(
                RuleSelector::on(WidgetState::NONE).orientation(Orientation::Vertical),
                [track_lines(lines)],
            ),
            None => track.base([PartProp::Stroke(Stroke::None)]),
        }
    };
    let any = RuleSelector::on(WidgetState::NONE);
    // `scrollbar.track.margin`, at both ends of the bar; a flat bar's as an upright one's, which
    // alone was read
    let track = match g.scrollbar_track_end_margin {
        Some(end) => from_the_ends(track, end),
        None => track,
    };
    let track = across(track, groove_width).build();

    let overlay_active = c.scrollbar_thumb_overlay_active.filter(|_| overlay);
    let (rest_fill, active_fill, margin) = if overlay {
        (
            c.scrollbar_thumb_overlay,
            overlay_active.map_or(c.scrollbar_thumb_overlay, |(knob, _)| knob),
            overlay_margin,
        )
    } else {
        (
            c.scrollbar_thumb_legacy,
            c.scrollbar_thumb_legacy_active,
            legacy_margin,
        )
    };
    let (rest_width, active_width) = if overlay {
        (
            g.scrollbar_overlay_thumb_width,
            g.scrollbar_overlay_active_thumb_width,
        )
    } else {
        (
            g.scrollbar_legacy_thumb_width,
            g.scrollbar_legacy_thumb_width,
        )
    };
    let thumb_line = |color: Option<Color>| {
        PartProp::Shadows(color.map(|color| {
            Arc::from([ShadowLayer {
                color,
                ..shadow_layer(0.0, 0.0, 1.0, 0.0)
            }])
        }))
    };
    let thumb = RuleBuilder::new(PartStyle::default())
        .base([
            fill(rest_fill),
            // `scrollbar.thumb.corners`, `scrollbar.thumb.stroke` (measured,
            // measured/macos-rows.md MAC-60.45, MAC-60.46)
            PartProp::Corners(Corners::pill()),
            PartProp::Stroke(Stroke::None),
        ])
        .base([PartProp::Transition(Some(if overlay {
            AT_ONCE
        } else {
            transition(g.motions.scrollbar_legacy_thumb, motion)
        }))]);
    let thumb = match overlay_line {
        // at rest and active alike (measured, measured/macos-rows.md MAC-66.15, MAC-60.45); a
        // disabled overlay bar was not read
        Some(line) if overlay => thumb.rule(
            any.clone().except(WidgetState::DISABLED),
            [thumb_line(Some(line))],
        ),
        _ => thumb.base([thumb_line(legacy_line.filter(|_| !overlay))]),
    };
    // a flat bar's knob as an upright one's, which alone was read
    let thumb = match g.scrollbar_thumb_end_margin {
        Some(end) => from_the_ends(thumb, end),
        None => thumb,
    };
    let thumb = from_the_edge(across(thumb, rest_width), any, margin, direction)
        // `scrollbar.thumb(DISABLED)`, legacy style: no knob is drawn, the groove stays (measured,
        // measured/macos-rows.md MAC-62.8, MAC-64.25, MAC-65.12)
        .rules(
            (!overlay).then(|| RuleSelector::on(WidgetState::DISABLED)),
            [PartProp::Fill(Paint::None), thumb_line(None)],
        )
        .rules(
            active(),
            std::iter::once(fill(active_fill))
                .chain(overlay_active.map(|(_, line)| thumb_line(Some(line)))),
        )
        .rules(
            active_states.map(|state| {
                RuleSelector::on(state)
                    .except(WidgetState::DISABLED)
                    .orientation(Orientation::Vertical)
            }),
            [
                PartProp::MinSize([Some(active_width), None]),
                PartProp::MaxSize([Some(active_width), None]),
            ],
        )
        .rules(
            active_states.map(|state| {
                RuleSelector::on(state)
                    .except(WidgetState::DISABLED)
                    .orientation(Orientation::Horizontal)
            }),
            [
                PartProp::MinSize([None, Some(active_width)]),
                PartProp::MaxSize([None, Some(active_width)]),
            ],
        )
        .build();
    let mut scrollbar = ScrollbarWidget::new(
        WidgetOrigin::Native,
        track,
        thumb,
        SCROLLBAR_MIN_THUMB_LENGTH,
        overlay,
    );
    // `scrollbar.reveal`: an overlay bar is hidden at rest, shown by a scroll with the pointer away
    // and by the pointer on the bar; a move elsewhere in the view was not read (measured,
    // measured/macos-rows.md MAC-34.4, MAC-CTL-10.1)
    scrollbar.reveal = Some(ScrollbarReveal::ScrollOrBar);
    scrollbar.track_painted_width = g.scrollbar_track_painted_width;
    // `scrollbar.reveal_transition`: whole in the first frame (measured, measured/macos-rows.md
    // MAC-64.10, MAC-65.34, MAC-67.12)
    scrollbar.reveal_transition = Some(AT_ONCE);
    scrollbar.hide_transition = Some(transition(g.motions.scrollbar_hides, motion));
    scrollbar
}

/// The tooltip: its fill, with the line inside its edge in dark, the one
/// outside it being the first layer of its shadow, its corners, its padding above and
/// below, `macos-monterey`'s across and the greatest width; the one panel
/// moves from control to control; its text in
/// the UI font's family, weight and style at the tooltip's size (0.7.2:
/// `tooltip.font`'s unstated fields are `defaults.font`'s) in its colour
/// where that is known, with the system's tooltip font `os` laid over it.
fn tooltip(
    c: &SchemeColors,
    g: &Generation,
    typography: &Typography,
    os: Option<&OsFont>,
    units: FontUnits,
    motion: Motion,
) -> TooltipWidget {
    let mut panel = PartStyle::default();
    for prop in [
        fill(c.tooltip_background),
        shadows(Some(c.tooltip_shadow)),
        PartProp::Corners(Corners::uniform(g.tooltip_corner_radius)),
        PartProp::MaxSize([Some(g.tooltip_max_width), None]),
        PartProp::Padding(Edges::symmetric(
            g.tooltip_padding_vertical,
            g.tooltip_padding_horizontal,
        )),
    ]
    .into_iter()
    .chain(c.tooltip_rim.stroke())
    .chain(at_once())
    {
        panel.apply(&prop);
    }
    let body = &typography.body;
    let mut text = label(body, c.tooltip_foreground);
    if c.tooltip_foreground.is_none() {
        text.color = TextStyle::default().color;
        text.stated = text.stated.difference(TextStated::COLOR);
    }
    let mut tooltip = TooltipWidget::new(
        WidgetOrigin::Native,
        panel,
        laid_over(
            resized(
                text,
                Some(FontSize::Pt(g.tooltip_font_size_pt)),
                body.weight,
                units,
            ),
            os,
            units,
        ),
    );
    // `tooltip.glides`: the same panel moves to the next control and shows its text (measured,
    // measured/macos.md A13, macos.md E41, measured/macos-rows.md EVENTS-1.4)
    tooltip.glides = Some(true);
    tooltip.exit_transition = Some(transition(g.motions.tooltip_goes, motion));
    tooltip
}

/// The window's chrome, in the active window or, where `ctx.window_active`
/// is false, in an inactive one: the frame in the window's background with
/// the large radius (0.7.2: `window.background_color` is
/// `defaults.background_color` and `window.border`'s radius
/// `corner_radius_lg` where unstated), in dark the light line inside its
/// edge, weaker in an inactive one ([`SchemeColors::window_rim`]), and its
/// shadow, whose first layer is the line outside it; the title bar's fill, inactive where
/// the preset states one (else the active one, 0.7.2's
/// `resolve_widget_to_widget`); the title `title`, active or not (0.7.2:
/// `inactive_title_bar_text_color` is `title_bar_font.color` where
/// unstated): the UI font at the title bar's weight (0.7.2:
/// `window.title_bar_font` is `defaults.font` where unstated) in the
/// system's title bar text where no palette states the text, else the
/// window's, with the system's title-bar
/// font laid over it, and in a window that is not key in its own colour
/// where no palette states the text. A maximized or full-screen window has
/// no data of its own and takes the normal window's styles. The close, the
/// minimize and the zoom button lead the title bar, in
/// [`ThemeContext::title_bar_direction`]: circles in their colours, one
/// colour for all three in a window that is not key. A zoomed window's
/// button is the same zoom button. Each has its own mark under the pointer
/// ([`Generation::caption_marks`]) and none at rest; that AppKit shows the
/// three together is not stated.
fn window(
    c: &SchemeColors,
    g: &Generation,
    mut title: TextStyle,
    layout: &LayoutMetrics,
    ctx: &ThemeContext,
    motion: Motion,
) -> WindowChrome {
    let mut frame = PartStyle::default();
    let (rim, shadow) = if ctx.window_active {
        (c.window_rim, c.window_shadow)
    } else {
        (c.window_inactive_rim, c.window_inactive_shadow)
    };
    for prop in [
        fill(c.background),
        shadows(Some(shadow)),
        // `window.border.corner_radius`: platform-facts.md (§2.2, §2.1.6)
        fitted_corners(g, layout.corner_radius_lg),
    ]
    .into_iter()
    .chain(rim.stroke())
    {
        frame.apply(&prop);
    }
    let title_bar_fill = if ctx.window_active {
        c.title_bar_background
    } else {
        c.title_bar_inactive_background
            .unwrap_or(c.title_bar_background)
    };
    let mut title_bar = PartStyle::default();
    title_bar.apply(&fill(title_bar_fill));
    title_bar.apply(&PartProp::MinSize([None, Some(g.title_bar_height)]));
    title_bar.apply(&PartProp::Stroke(Stroke::sides(
        StrokeSide::default(),
        StrokeSide::default(),
        StrokeSide {
            // `window.title_bar.stroke`, its width: 1 (measured, measured/macos-rows.md MAC-60.12)
            width: TITLE_BAR_LINE_WIDTH,
            paint: Paint::Solid(c.title_bar_line),
        },
        StrokeSide::default(),
        g.title_bar_line_align,
    )));
    if let Some(color) = c.title_inactive.filter(|_| !ctx.window_active) {
        title.color = color;
        title.stated |= TextStated::COLOR;
    }
    let direction = ctx.title_bar_direction();
    let gap = g.caption_button_gap;
    let leading = match direction {
        Direction::Ltr => EdgeFlags::LEFT,
        Direction::Rtl => EdgeFlags::RIGHT,
    };
    // The disc of the buttons the title bar has, no base of every kind's: a window icon is none of
    // them.
    let disc = [
        PartProp::MinSize([Some(g.caption_button_diameter); 2]),
        PartProp::MaxSize([Some(g.caption_button_diameter); 2]),
        PartProp::Corners(Corners::pill()),
        PartProp::MarginSides(
            physical_edges(Edges::new(gap, 0.0, 0.0, gap), direction),
            EdgeFlags::TOP | leading,
        ),
    ];
    let [close, minimize, zoom] = if ctx.window_active {
        c.caption_buttons
    } else {
        [c.caption_buttons_inactive; 3]
    };
    let mut caption_button = [
        (CaptionButtonKind::Close, close),
        (CaptionButtonKind::Minimize, minimize),
        (CaptionButtonKind::Maximize, zoom),
        (CaptionButtonKind::Restore, zoom),
    ]
    .into_iter()
    .fold(
        RuleBuilder::new(PartStyle::default()),
        |rules, (kind, (color, edge))| {
            rules.rule(
                RuleSelector::on(WidgetState::NONE).matcher(Some(kind)),
                disc.iter()
                    .cloned()
                    .chain([fill(color)])
                    // `defaults.border.line_width`: platform-facts.md (§2.1.6)
                    .chain(edge.map(|edge| outline(layout, edge)))
                    .chain([PartProp::Transition(Some(transition(
                        g.motions.caption_button,
                        motion,
                    )))]),
            )
        },
    );
    let mut caption_icon = RuleBuilder::new(IconStyle::default());
    let on = |state: WidgetState, kind| RuleSelector::on(state).matcher(Some(kind));
    let [cross, bar, arrows] = g.caption_marks;
    let [close_mark, minimize_mark, zoom_mark] = c.caption_marks;
    for (kind, size, mark) in [
        (CaptionButtonKind::Close, cross, close_mark),
        (CaptionButtonKind::Minimize, bar, minimize_mark),
        (CaptionButtonKind::Maximize, arrows, zoom_mark),
        (CaptionButtonKind::Restore, arrows, zoom_mark),
    ] {
        caption_icon = caption_icon.rule(
            on(WidgetState::NONE, kind),
            [
                IconProp::Size(size),
                // No mark at rest: the pointer on one of the three brings all three's.
                IconProp::Color(Color::TRANSPARENT),
            ],
        );
        // The marks and the held disc were read in the active window alone.
        if ctx.window_active {
            caption_icon = caption_icon.rules(
                [WidgetState::HOVER, WidgetState::PRESSED]
                    .map(|state| on(state, kind).except(WidgetState::DISABLED)),
                [IconProp::Color(mark)],
            );
        }
    }
    // `window.caption_button(PRESSED).fill`: the held disc alone in the scheme's own, else under
    // black at 0.2 (measured, measured/macos-rows.md MAC-64.13); the zoom button's was not read
    let held = c.caption_held.unwrap_or_else(|| {
        [close.0, minimize.0].map(|disc| disc.mix_srgb(Color::BLACK, CAPTION_HELD_SHADE))
    });
    if let Some([close, minimize]) = ctx.window_active.then_some(held) {
        for (kind, disc) in [
            (CaptionButtonKind::Close, close),
            (CaptionButtonKind::Minimize, minimize),
        ] {
            caption_button = caption_button.rule(
                RuleSelector::on(WidgetState::PRESSED)
                    .except(WidgetState::DISABLED)
                    .matcher(Some(kind)),
                [fill(disc)],
            );
        }
    }
    let mut window = WindowChrome::new(
        WidgetOrigin::Native,
        Some(CaptionLayout::new(
            Arc::from([
                CaptionButtonKind::Close,
                CaptionButtonKind::Minimize,
                CaptionButtonKind::Maximize,
            ]),
            Arc::from([]),
        )),
        frame.clone(),
        frame,
        title_bar.clone(),
        title_bar,
        PartStyle::default(),
        title,
        caption_button.build(),
        caption_icon.build(),
    );
    window.title_align = Some(g.title_align);
    window
}

/// A text field, single-line (`input`, `single_line`) or multi-line
/// (`text_area`): the field's fill in its own line ([`SchemeColors::input_edge`];
/// 0.7.2: `text_area.border`'s colour, radius, width and shadow are
/// `input.border`'s) at the generation's radius, with no shadow; its text in
/// its colour, the placeholder in its own; disabled, the disabled text
/// (0.7.2: `input.disabled_text_color` is `defaults.disabled_text_color` and
/// `disabled_opacity` `defaults.disabled_opacity` where unstated) and the
/// field's disabled fill and line where the generation states them. The
/// single-line field has its own padding, least height in each control size
/// and focus ring, the ring the measured
/// NSTextField draws once it is focused, by the pointer too
/// ([`FocusTrigger::Always`]), and the search field its own height and
/// corners; the text area has its own fill and padding and no ring.
fn input(
    c: &SchemeColors,
    g: &Generation,
    roles: &ColorRoles,
    typography: &Typography,
    layout: &LayoutMetrics,
    motion: Motion,
    single_line: bool,
) -> InputWidget {
    let (background, padding) = if single_line {
        (
            c.input_background,
            Edges::symmetric(g.input_padding_vertical, g.input_padding_horizontal),
        )
    } else {
        (
            c.text_area_background,
            Edges::symmetric(0.0, TEXT_AREA_PADDING_HORIZONTAL),
        )
    };
    // A text view's disabled look was not read.
    let disabled_fill = c.input_disabled.filter(|_| single_line);
    // `input.border.line_width`: platform-facts.md (§2.4, §2.1.6)
    let edge = c.input_edge.stroke(layout.border_width);
    // `input.border.line_width`: platform-facts.md (§2.4, §2.1.6)
    let disabled_edge = c
        .input_disabled_edge
        .filter(|_| single_line)
        .map(|edge| edge.stroke(layout.border_width));
    let min_height = single_line.then_some(g.input_min_height);
    // The ring of the field's mouse-down, in the focus ring's colour: measured L #0066f57f,
    // D #1aabff7f on both generations, within 2 levels of keyboardFocusIndicatorColor (os-probe
    // run 45231684209, macOS 15 and 26, `*.pressed.text_field` `around_*`).
    let focus_ring = single_line.then(|| {
        let ring = FocusIndicator::new(
            FocusKind::Ring,
            // `defaults.focus_ring_color`: platform-facts.md (§2.1.5)
            Stroke::uniform(g.input_focus_ring_width, roles.focus_ring),
            Stroke::None,
            g.input_focus_ring_offset,
            None,
            Some(FocusTrigger::Always),
        );
        timed(ring, motion)
    });
    let sized = RuleBuilder::new(PartStyle::default())
        .base([
            fill(background),
            edge.clone(),
            fitted_corners(g, g.input_corner_radius),
            PartProp::Padding(padding),
        ])
        .base(no_shadow(g.input_shadow_enabled))
        .base(min_height.map(|height| PartProp::MinSize([None, Some(height)])))
        .base(focus_ring.map(|ring| PartProp::Focus(Some(Arc::new(ring)))))
        // `text_area.field.focus`: no ring (measured, measured/macos-rows.md MAC-64.4, MAC-65.28,
        // MAC-67.4)
        .base((!single_line).then_some(PartProp::Focus(None)))
        .base(at_once());
    let sized = g.input_sizes.iter().filter(|_| single_line).fold(
        sized,
        |field, &(size, height, radius)| {
            field.rule(
                RuleSelector::on(WidgetState::NONE).size(size),
                radius
                    .map(|r| fitted_corners(g, r))
                    .into_iter()
                    .chain([PartProp::MinSize([None, Some(height)])]),
            )
        },
    );
    let field = sized
        .rules(
            single_line.then(|| {
                RuleSelector::on(WidgetState::NONE)
                    .size(ControlSize::Regular)
                    .matcher(Some(InputVariant::Search))
            }),
            [
                PartProp::MinSize([None, Some(g.search_min_height)]),
                PartProp::Corners(g.search_corners),
            ],
        )
        // Hovered, the edge as at rest: the hovered text field differs from its normal capture
        // in 0 pixels (os-probe run 45198750893, macOS 15 and 26, `*.hovered.text_field`).
        .rule(
            RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
            [edge.clone()],
        )
        // Pressed, the fill and the edge as at rest under the focus ring the press brings (os-probe
        // run 45231684209, macOS 15 and 26, `*.pressed.text_field` against `*.normal.text_field`
        // `around_*`, `fill`).
        .rule(
            RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
            [fill(background), edge],
        )
        .rules(
            disabled_fill.map(|_| RuleSelector::on(WidgetState::DISABLED)),
            disabled_fill.map(fill),
        )
        .rules(
            disabled_edge
                .as_ref()
                .map(|_| RuleSelector::on(WidgetState::DISABLED)),
            disabled_edge,
        )
        .build();
    // Hovered and pressed, the text as at rest (`*.hovered.text_field` differs in 0 pixels; the
    // pressed field's label within 1 level of the rest one, run 45231684209).
    let text = label(&typography.body, Some(c.input_foreground));
    let text = if single_line {
        standing(text, g.input_baseline)
    } else {
        text
    };
    // The placeholder is drawn in the text's face: its line is the text's in every control size.
    let line = line_props(&text);
    let placeholder = RuleBuilder::new(TextStyle::default()).base([TextProp::Color(c.placeholder)]);
    let text = RuleBuilder::new(text);
    let (text, placeholder) = if single_line && !g.label_sizes_pt.is_empty() {
        let line: Vec<_> = line.collect();
        let sizes = [
            ControlSize::Mini,
            ControlSize::Small,
            ControlSize::Regular,
            ControlSize::Large,
            ControlSize::ExtraLarge,
        ];
        let placeholder = sizes.into_iter().fold(placeholder, |rules, size| {
            let own = g.label_sizes_pt.iter().find(|(own, _)| *own == size);
            let line = match own {
                Some(&(_, pt)) => line_props(&at_size(g, &typography.body, pt)).collect(),
                None => line.clone(),
            };
            let selector =
                (!line.is_empty()).then(|| RuleSelector::on(WidgetState::NONE).size(size));
            rules.rules(selector, line)
        });
        (in_control_sizes(text, g, &typography.body), placeholder)
    } else {
        (text, placeholder.base(line))
    };
    let placeholder = placeholder.rules(
        c.placeholder_disabled
            .filter(|_| single_line)
            .map(|_| RuleSelector::on(WidgetState::DISABLED)),
        c.placeholder_disabled.map(TextProp::Color),
    );
    let text = text
        .rules(
            [WidgetState::HOVER, WidgetState::PRESSED]
                .map(|state| RuleSelector::on(state).except(WidgetState::DISABLED)),
            [TextProp::Color(c.input_foreground)],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            // `input.disabled_text_color`: platform-facts.md (§2.4, §2.1.3); a text view's was not
            // read apart from it
            [TextProp::Color(if single_line {
                disabled_text(c, roles)
            } else {
                // `input.disabled_text_color`: platform-facts.md (§2.4, §2.1.3)
                roles.disabled_text
            })],
        )
        .build();
    let mut input = InputWidget::new(
        WidgetOrigin::Native,
        field,
        text,
        placeholder.build(),
        RuleBuilder::new(TextStyle::default()).build(),
        // `input.disabled_opacity`: platform-facts.md (§2.4, §2.1.6)
        Some(roles.disabled_opacity),
    );
    // `input.interaction`, `text_area.interaction`: the keys of NSTextField and NSTextView
    // (measured, measured/macos-rows.md F2I-1.1, F2I-2.1)
    input.interaction = Some(InputInteraction::NsTextField);
    input
}

/// The hyperlink: no background, at rest or hovered (macos.md 65;
/// measured/macos-rows.md TEXT-2.3); the UI font in the link colour,
/// underlined (0.7.2: `link.font` is `defaults.font` with
/// `defaults.link_color` where unstated), the same colour visited, hovered
/// and pressed (0.7.2: `visited_text_color` is `defaults.link_color`, and
/// `hover_text_color` and `active_text_color` `link.font.color`, where
/// unstated, so no rule), the disabled text when disabled
/// (`defaults.disabled_text_color`).
fn link(g: &Generation, roles: &ColorRoles, typography: &Typography) -> LinkWidget {
    let container = RuleBuilder::new(PartStyle::default()).build();
    // `link.font.color`: platform-facts.md (§2.28)
    let label = RuleBuilder::new(label(&typography.body, Some(roles.link)))
        .base(
            g.link_underline
                .then_some(TextProp::Decoration(TextDecoration {
                    kind: DecorationKind::Underline,
                    color: None,
                    thickness: None,
                })),
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            // `defaults.disabled_text_color`: platform-facts.md (§2.1.3); a link's own is not
            // published (§2.28)
            [TextProp::Color(roles.disabled_text)],
        )
        .build();
    LinkWidget::new(WidgetOrigin::Native, container, label)
}

/// The exact `size` of a part, its width and its height; of a slider's and a
/// switch's knob, its length along the track and its thickness across it.
fn exact(size: [f32; 2]) -> [PartProp; 2] {
    let size = size.map(Some);
    [PartProp::MinSize(size), PartProp::MaxSize(size)]
}

/// The shadow `layers` of a slider's or a switch's knob, a disabled one's at
/// half its strength where it is drawn so ([`Generation::disabled_knobs_halved`]),
/// and the line just outside it in `line`, where it has one, enabled and
/// disabled alike ([`ContrastEdges::thumbs_outside`]).
fn knob_shadow(
    thumb: RuleBuilder<PartStyle, PartProp>,
    g: &Generation,
    layers: &[ShadowLayer],
    line: Option<Color>,
) -> RuleBuilder<PartStyle, PartProp> {
    let line = line.map(|color| ShadowLayer {
        color,
        ..shadow_layer(0.0, 0.0, 1.0, 0.0)
    });
    let layers = layers.iter().copied();
    thumb
        .base([PartProp::Shadows(Some(
            line.into_iter().chain(layers.clone()).collect(),
        ))])
        .rules(
            g.disabled_knobs_halved
                .then(|| RuleSelector::on(WidgetState::DISABLED)),
            [PartProp::Shadows(Some(
                line.into_iter().chain(layers.map(at_half)).collect(),
            ))],
        )
}

/// The slider: a groove of an exact thickness in its colour, the value's
/// part in the accent's fill ([`AccentPaints::slider`]), pressed in its own
/// where the generation has one, a knob of an exact size in its colour where the
/// scheme states one, else the view's background (0.7.2:
/// `slider.thumb_color` is `defaults.surface_color` where unstated), and
/// `macos-monterey`'s hovered knob; disabled, the value's part in its
/// colour and `macos-monterey`'s groove and knob; Increase Contrast's lines
/// round the groove, the value's part and the knob
/// ([`ContrastEdges::slider_track`], [`AccentPaints::edge`],
/// [`ContrastEdges::slider_thumb`]); its tick marks of an exact thickness and
/// length.
fn slider(
    c: &SchemeColors,
    g: &Generation,
    paints: &AccentPaints,
    roles: &ColorRoles,
    motion: Motion,
) -> SliderWidget {
    let groove_edge = c.contrast_edges.slider_track;
    // In the other control sizes the groove's ends are half its height too.
    let sized_ends = |rules: RuleBuilder<PartStyle, PartProp>| {
        g.slider_sizes
            .iter()
            .fold(rules, |rules, &(size, _, height)| {
                rules.rule(
                    RuleSelector::on(WidgetState::NONE).size(size),
                    [fitted_corners(g, height / 2.0)],
                )
            })
    };
    let track = across(
        RuleBuilder::new(PartStyle::default()).base([
            fill(c.slider_track),
            // `slider.track`, `slider.active_track`, stroke, corners: no line but Increase
            // Contrast's; the corners of the groove and of its filled part are half its height
            // (measured, measured/macos-rows.md MAC-60.16, MAC-60.26), on macOS 26 and 27 in the
            // continuous curve, cut there (fits.md C22, which fits the filled end too and stands
            // over the 2.5 of a circle in MAC-60.16)
            groove_edge.map_or(PartProp::Stroke(Stroke::None), |edge| edge.stroke(1.0)),
            fitted_corners(g, g.slider_track_height / 2.0),
        ]),
        g.slider_track_height,
    )
    .base(at_once());
    let track = g
        .slider_sizes
        .iter()
        .fold(sized_ends(track), |track, &(size, _, height)| {
            across_at(
                track,
                RuleSelector::on(WidgetState::NONE).size(size),
                height,
            )
        })
        .rules(
            c.slider_disabled_track
                .map(|_| RuleSelector::on(WidgetState::DISABLED)),
            c.slider_disabled_track.map(fill),
        )
        .build();
    let active_track = RuleBuilder::new(PartStyle::default())
        .base([
            painted(&paints.slider),
            paints.contrast_stroke(),
            fitted_corners(g, g.slider_track_height / 2.0),
        ])
        .base([PartProp::Transition(Some(transition(
            g.motions.slider_fills,
            motion,
        )))]);
    let active_track = sized_ends(active_track)
        .rules(
            paints
                .slider_pressed
                .as_ref()
                .map(|_| RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED)),
            paints
                .slider_pressed
                .as_ref()
                .map(painted)
                .into_iter()
                .chain(
                    paints
                        .slider_pressed
                        .as_ref()
                        .and_then(|fill| c.contrast_edges.held_stroke_over(fill)),
                ),
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            std::iter::once(fill(c.slider_disabled_fill)).chain(
                c.contrast_edges
                    .slider_filled_disabled
                    .or(groove_edge)
                    .map(|edge| edge.stroke(1.0)),
            ),
        )
        .build();
    // Hovered, the knob as at rest (macOS 15: os-probe run 45198750893, macOS 26: run 45217592058,
    // `*.hovered.slider_knob` differs from the normal capture in 0 pixels), where 0.7.2
    // macos-monterey.toml states an uncited hover fill (#e0e0e0); pressed, the measured fill, else
    // as at rest.
    // `slider.thumb_color`: platform-facts.md (§2.9, §2.1.3)
    let rest_thumb = c.slider_thumb.or(roles.view.background);
    let pressed_thumb = c.slider_thumb_pressed.or(rest_thumb);
    let edge = c.contrast_edges.slider_thumb;
    let [thumb_stroke, thumb_disabled_stroke] = ContrastEdges::strokes(edge);
    let thumb = RuleBuilder::new(PartStyle::default())
        .base(rest_thumb.map(fill))
        // `slider.thumb`, corners, stroke: a circle on macOS 15, a capsule on 26
        // (platform-facts.md (§2.9)), and no line of its own, its edge its shadow's (measured,
        // measured/macos-rows.md MAC-60.16)
        .base([
            PartProp::Corners(Corners::pill()),
            thumb_stroke,
            // `slider.thumb.focus` (measured, measured/macos-rows.md F2F-3.1, F2F-3.2)
            part_ring(g, roles, motion),
        ])
        .base(
            g.motions
                .slider_knob
                .map(|held| PartProp::Transition(Some(transition(held, motion)))),
        )
        .base(exact(g.slider_thumb));
    // `slider.thumb.shadows` (measured, measured/macos-rows.md MAC-60.42, MAC-60.43), held too: the
    // press changes the knob and the filled part beside it, not the shadow (measured, MAC-60.53,
    // MAC-65.46)
    let outside = c.contrast_edges.thumbs_outside.map(|[slider, _]| slider);
    let thumb = knob_shadow(thumb, g, &c.slider_thumb_shadow, outside);
    let thumb = g
        .slider_sizes
        .iter()
        .fold(thumb, |thumb, &(size, knob, _)| {
            thumb.rule(RuleSelector::on(WidgetState::NONE).size(size), exact(knob))
        })
        .rules(
            edge.map(|_| RuleSelector::on(WidgetState::DISABLED)),
            [thumb_disabled_stroke],
        )
        .rules(
            rest_thumb.map(|_| RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED)),
            rest_thumb.map(fill),
        )
        .rules(
            pressed_thumb
                .map(|_| RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED)),
            pressed_thumb.map(fill),
        )
        .rules(
            c.slider_disabled_thumb
                .map(|_| RuleSelector::on(WidgetState::DISABLED)),
            c.slider_disabled_thumb.map(fill),
        )
        .build();
    // The margin on the groove's side as a mark below it, or right of an upright one, has it.
    let apart = |edge| {
        g.slider_tick_margin
            .map(|margin| PartProp::MarginSides(Edges::all(margin), edge))
    };
    let tick = RuleBuilder::new(PartStyle::default())
        .base([fill(c.slider_tick)])
        .rule(
            RuleSelector::on(WidgetState::NONE).orientation(Orientation::Horizontal),
            std::iter::once(PartProp::MinSize([Some(SLIDER_TICK_WIDTH), None]))
                .chain(apart(EdgeFlags::TOP)),
        )
        .rule(
            RuleSelector::on(WidgetState::NONE).orientation(Orientation::Vertical),
            std::iter::once(PartProp::MinSize([None, Some(SLIDER_TICK_WIDTH)]))
                .chain(apart(EdgeFlags::LEFT)),
        )
        .build();
    let mut slider = SliderWidget::new(
        WidgetOrigin::Native,
        track,
        active_track,
        thumb,
        tick,
        g.slider_tick_length,
        // `slider.disabled_opacity`: platform-facts.md (§2.9, §2.1.6)
        Some(roles.disabled_opacity),
    );
    // `slider.interaction`: NSSlider's keys, and no focus by a press (measured,
    // measured/macos-rows.md F2I-9.1, MAC-48.2, F2F-2.1)
    slider.interaction = Some(SliderInteraction::NsSlider);
    slider
}

/// The progress bar: a groove of an exact height in its measured fill, with
/// no line but Increase Contrast's ([`ContrastEdges::progress_bar`]) and no
/// shadow, round at its ends, unpadded; the progress in the accent's fill
/// ([`AccentPaints::progress`]), on its way to a new length
/// ([`Motions::progress_advances`]). The
/// indeterminate bar's run takes its generation's time, under Reduce Motion
/// too, as AppKit's keeps running (measured, macos.md E49).
fn progress_bar(
    c: &SchemeColors,
    g: &Generation,
    paints: &AccentPaints,
    motion: Motion,
) -> ProgressBarWidget {
    // In the other control sizes both parts are as high as the bar and round at their ends too;
    // the cap of an empty bar was read in the regular one alone.
    let in_sizes = |rules: RuleBuilder<PartStyle, PartProp>| {
        g.progress_bar_sizes
            .iter()
            .fold(rules, |rules, &(size, height)| {
                rules.rule(
                    RuleSelector::on(WidgetState::NONE).size(size),
                    [
                        PartProp::Corners(Corners::uniform(height / 2.0)),
                        PartProp::MinSize([None, Some(height)]),
                        PartProp::MaxSize([None, Some(height)]),
                    ],
                )
            })
    };
    let track = RuleBuilder::new(PartStyle::default())
        .base([
            fill(c.progress_bar_track),
            c.contrast_edges
                .progress_bar
                .map_or(PartProp::Stroke(Stroke::None), |edge| edge.stroke(1.0)),
            // `progress_bar.track.corners`: half the height, 3 and 4 (measured,
            // measured/macos-rows.md MAC-CTL-9.1, 9.2); on macOS 26 and 27 circle and curve are
            // not told apart (fits.md C23)
            PartProp::Corners(Corners::uniform(g.progress_bar_track_height / 2.0)),
            PartProp::Padding(Edges::symmetric(
                g.progress_bar_padding_vertical,
                g.progress_bar_padding_horizontal,
            )),
            PartProp::MinSize([None, Some(g.progress_bar_track_height)]),
            PartProp::MaxSize([None, Some(g.progress_bar_track_height)]),
        ])
        .base(no_shadow(g.progress_bar_shadow_enabled));
    let track = in_sizes(track).build();
    let progress = RuleBuilder::new(PartStyle::default())
        .base([
            painted(&paints.progress),
            // `progress_bar.fill`, stroke, corners, min_size, max_size: no line, as high as the
            // groove, round at both ends wherever it ends, and never shorter than its cap, which an
            // empty bar shows (measured, measured/macos-rows.md MAC-60.17, MAC-CTL-9.3, 9.4); its
            // ends are circles on macOS 26 and 27 too (fits.md C23)
            PartProp::Stroke(Stroke::None),
            PartProp::Corners(Corners::uniform(g.progress_bar_track_height / 2.0)),
            PartProp::MinSize([
                Some(g.progress_bar_cap_width),
                Some(g.progress_bar_track_height),
            ]),
            PartProp::MaxSize([None, Some(g.progress_bar_track_height)]),
        ])
        .base([PartProp::Transition(Some(transition(
            g.motions.progress_advances,
            motion,
        )))]);
    let progress = in_sizes(progress).build();
    let mut bar = ProgressBarWidget::new(
        WidgetOrigin::Native,
        track,
        progress,
        Some(g.progress_bar_period_ms),
    );
    bar.indeterminate_motion = Some(
        g.progress_bar_slide
            .map_or(IndeterminateMotion::GrowShrink, |length| {
                IndeterminateMotion::Slide { length }
            }),
    );
    bar.indeterminate_rest_ms = Some(g.progress_bar_rest_ms);
    bar.indeterminate_ignores_motion = Some(true);
    bar
}

/// The split view's divider: its handle in its colour, hovered and pressed as
/// at rest, and the dot in its middle.
fn splitter(c: &SchemeColors, g: &Generation) -> SplitterWidget {
    // Hovered (os-probe run 45198750893, macOS 15 and 26, `*.hovered.split_divider` differs from
    // the normal capture in 0 pixels; macos.md 76) and pressed (run 45231684209, macOS 15 and 26,
    // `*.pressed.split_divider` differs in 0 pixels), the divider is drawn as at rest.
    let handle = RuleBuilder::new(PartStyle::default())
        .base([fill(g.splitter_divider)])
        .rules(
            [WidgetState::HOVER, WidgetState::PRESSED]
                .map(|state| RuleSelector::on(state).except(WidgetState::DISABLED)),
            [fill(g.splitter_divider)],
        )
        .build();
    let mut splitter = SplitterWidget::new(WidgetOrigin::Native, handle, g.splitter_divider_width);
    // `splitter.grip`: a dot 6 across (measured, macos.md 77, E27), hovered and pressed as at rest
    // (the readings of the divider, above)
    splitter.grip = RuleBuilder::new(PartStyle::default())
        .base([
            fill(c.splitter_grip),
            PartProp::MinSize([Some(SPLITTER_GRIP_SIZE); 2]),
            PartProp::MaxSize([Some(SPLITTER_GRIP_SIZE); 2]),
            PartProp::Corners(Corners::pill()),
        ])
        .build();
    splitter
}

/// The separator: the default border colour at the default border width
/// (0.7.2: `separator.line_color` and `line_width` are
/// `defaults.border.color` and `line_width` where unstated).
fn separator(c: &SchemeColors, layout: &LayoutMetrics) -> SeparatorWidget {
    SeparatorWidget::new(
        WidgetOrigin::Native,
        c.border,
        // `separator.line_width`: platform-facts.md (§2.18, §2.1.6)
        layout.border_width,
        // `separator.inset`, `separator.margin`: none: the line runs the whole length of its box,
        // and a stack's spacing counts from the line itself (measured, measured/macos-rows.md
        // MAC-61.13)
        Some(0.0),
        Some(0.0),
    )
}

/// The spinner, a wheel of spokes in its colour, of its sizes, one turn in
/// its time, under Reduce Motion too (measured, macos.md E49,
/// measured/macos-rows.md MAC-33.4). It has no ring, so its stroke's width
/// is the crate's default, unstated ([`resolve`]).
fn spinner(c: &SchemeColors, g: &Generation) -> SpinnerWidget {
    let mut spinner = SpinnerWidget::new(
        WidgetOrigin::Native,
        c.spinner,
        g.spinner_diameter,
        g.spinner_min_diameter,
        RequiredValue::DEFAULT_SPINNER_STROKE_WIDTH,
        Some(SPINNER_PERIOD_MS),
    );
    spinner.kind = Some(SpinnerKind::Spokes);
    spinner.spokes = Some(SpinnerSpokes::new(
        SPINNER_SPOKE_LENGTH,
        SPINNER_SPOKE_WIDTH,
        SPINNER_SPOKE_OPACITIES,
    ));
    spinner.ignores_motion = Some(true);
    spinner
}

/// The menu: its panel in its measured composite, rounded, with its space
/// above and below; items of an exact height and padding in from the panel's
/// sides, hovered in the accent's highlight ([`AccentPaints::menu_row`]) or
/// a palette's selection, rounded; the UI font in
/// the window's text (0.7.2: `menu.font` is
/// `defaults.font` where unstated) with the system's menu font `os` laid over
/// it, hovered in its own colour, the disabled text when disabled
/// (`defaults.disabled_text_color`), which a shortcut and a section's heading
/// take too, or a palette's muted text; icons at their size; marks, and no boxes, for checked items;
/// separators in the default border colour (`menu.separator_color`:
/// `defaults.border.color` where unstated) or their own
/// ([`SchemeColors::menu_separator`]); a submenu beside its item, with
/// its arrow. The line outside the panel's edge is the first layer of its
/// shadow, the one inside it its rim where that was read.
fn menu(
    c: &SchemeColors,
    g: &Generation,
    paints: &AccentPaints,
    roles: &ColorRoles,
    typography: &Typography,
    os: Option<&OsFont>,
    units: FontUnits,
) -> MenuWidget {
    let panel = RuleBuilder::new(PartStyle::default())
        .base([
            fill(c.menu_background),
            shadows(Some(c.menu_shadow)),
            fitted_corners(g, g.menu_corner_radius),
            PartProp::Padding(Edges::symmetric(MENU_PANEL_PADDING, 0.0)),
        ])
        .base(c.menu_rim.stroke())
        .base(at_once())
        .build();
    let item = RuleBuilder::new(PartStyle::default())
        .base([
            PartProp::Margin(Edges::symmetric(0.0, MENU_ITEM_INSET)),
            PartProp::Corners(Corners::uniform(g.menu_item_radius)),
            PartProp::Padding(Edges::symmetric(
                g.menu_padding_vertical,
                g.menu_padding_horizontal,
            )),
            PartProp::MinSize([None, Some(g.menu_row_height)]),
            PartProp::MaxSize([None, Some(g.menu_row_height)]),
            // `menu.item`, fill, stroke, shadows: at rest the panel shows; the highlight is its fill
            // alone (measured, measured/macos-rows.md MENUS-3.1)
            PartProp::Fill(Paint::None),
            PartProp::Stroke(Stroke::None),
            PartProp::Shadows(None),
        ])
        .base(at_once())
        .rule(
            RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
            [fill(c.menu_hover.or(c.menu_row).unwrap_or(paints.menu_row))],
        )
        .build();
    let rest_label = laid_over(label(&typography.body, None), os, units);
    let (pt, weight) = MENU_HEADING_FONT;
    let heading = resized(rest_label.clone(), Some(FontSize::Pt(pt)), weight, units);
    let heading = standing(heading, g.menu_heading_baseline);
    // `menu.shortcut.color`, `menu.section_label.color`: disabledControlTextColor (measured,
    // measured/macos.md A5, measured/macos-rows.md MENUS-4.1, MAC-58.18)
    let disabled = disabled_text(c, roles);
    let quiet = c.menu_quiet_foreground.unwrap_or(disabled);
    // `menu.shortcut`, font: the menu's, 13 pt (measured, measured/macos-rows.md MENUS-2.3); its
    // baseline is the label's (MAC-60.7)
    let shortcut = RuleBuilder::new(rest_label.clone())
        // `menu.shortcut.color`: disabledControlTextColor at rest (measured, measured/macos.md A5,
        // measured/macos-rows.md MENUS-4.1), or a palette's muted text
        .base([TextProp::Color(quiet)])
        .rule(
            RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
            // `menu.shortcut(HOVER).color`: the highlighted label's (measured,
            // measured/macos-rows.md MAC-60.22)
            [TextProp::Color(c.menu_hover_foreground)],
        )
        .rules(
            c.menu_quiet_foreground
                .map(|_| RuleSelector::on(WidgetState::DISABLED)),
            // `menu.disabled_text_color`: platform-facts.md (§2.6, §2.1.3)
            [TextProp::Color(disabled)],
        )
        .build();
    let item_label = RuleBuilder::new(rest_label)
        .rule(
            RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
            [TextProp::Color(c.menu_hover_foreground)],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            // `menu.disabled_text_color`: platform-facts.md (§2.6, §2.1.3)
            [TextProp::Color(disabled)],
        )
        .build();
    // An icon and a mark are drawn in the item's label: at rest and hovered (measured,
    // measured/macos-rows.md MAC-60.15, MENUS-4.2), disabled as the label (derived, MENUS-4.6).
    let in_label = |icon: RuleBuilder<IconStyle, IconProp>| {
        // `menu.icon.color`, `menu.check.color`: the label's (measured, measured/macos-rows.md
        // MAC-60.15, MENUS-4.2)
        icon.base(roles.window.foreground.map(IconProp::Color))
            .rule(
                RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
                [IconProp::Color(c.menu_hover_foreground)],
            )
            .rule(
                RuleSelector::on(WidgetState::DISABLED),
                // `menu.disabled_text_color`: platform-facts.md (§2.6, §2.1.3)
                [IconProp::Color(disabled)],
            )
            .build()
    };
    let icon = in_label(RuleBuilder::new(IconStyle::default()).base([
        IconProp::Size(g.menu_icon_size),
        // `menu.icon`, opacity, rendering_mode: one colour, at its full strength, 1 (measured,
        // measured/macos-rows.md MAC-60.15)
        IconProp::Opacity(1.0),
        IconProp::RenderingMode(IconRenderingMode::Monochrome),
    ]));
    // `menu.submenu_arrow`: in the item's label, hovered too (measured, measured/macos-rows.md
    // MENUS-4.4)
    let submenu_arrow = RuleBuilder::new(IconStyle::default())
        .base([
            IconProp::Size(MENU_SUBMENU_ARROW_SIZE),
            IconProp::StrokeWidth(Some(g.menu_submenu_arrow_stroke)),
        ])
        .base(roles.window.foreground.map(IconProp::Color))
        .rule(
            RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
            [IconProp::Color(c.menu_hover_foreground)],
        )
        .build();
    let separator = RuleBuilder::new(PartStyle::default())
        .base([
            fill(c.menu_separator.unwrap_or(c.border)),
            PartProp::MinSize([None, Some(MENU_SEPARATOR_WIDTH)]),
            PartProp::MaxSize([None, Some(MENU_SEPARATOR_WIDTH)]),
            PartProp::Margin(Edges::symmetric(
                MENU_SEPARATOR_MARGIN,
                g.menu_separator_inset,
            )),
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
        g.menu_icon_text_gap,
    );
    menu.check_style = Some(MenuCheckStyle::Mark);
    menu.check_column = Some(g.menu_check_column);
    // `menu.check`: derived: the check box's mark (fits.md M9, M12) in the box's square, whose ink,
    // 9.4 x 9 (15) and 9.8 x 9.4 (26), is the 9 x 9 read in a menu at the same height
    // (measured/macos-rows.md MENUS-4.2); in the item's text colour, hovered too
    menu.check = in_label(RuleBuilder::new(IconStyle::default()).base([
        IconProp::Size(g.checkbox_indicator_width),
        IconProp::StrokeWidth(Some(MENU_CHECK_MARK_STROKE_WIDTH)),
    ]));
    menu.submenu_offset = Some(MENU_SUBMENU_OFFSET);
    // `menu.section_label`: a disabled item's colour (measured, macos.md E31), in its own font
    for prop in [
        TextProp::Color(quiet),
        TextProp::SizePx(heading.size_px),
        TextProp::Weight(heading.weight),
    ]
    .into_iter()
    .chain(line_props(&heading))
    {
        menu.section_label.apply(&prop);
    }
    menu.section_label.defined_size = heading.defined_size;
    // `menu.interaction`: NSMenu's keys and presses (measured, measured/macos-rows.md F2I-11.1)
    menu.interaction = Some(MenuInteraction::NsMenu);
    menu
}

/// The menu bar: the toolbar's background (0.7.2's
/// `toolbar.background_color`, `defaults.background_color` where unstated);
/// 0.7.2 states nothing of its titles.
fn menu_bar(c: &SchemeColors) -> MenuBarWidget {
    let bar = RuleBuilder::new(PartStyle::default())
        .base([fill(c.background)])
        .build();
    MenuBarWidget::new(
        WidgetOrigin::Native,
        bar,
        RuleBuilder::new(PartStyle::default()).build(),
        RuleBuilder::new(TextStyle::default()).build(),
        None,
    )
}

/// The tab bar: the bar with no fill, the tabs standing on the window
/// (measured, macos.md 109); a tab of a least height and padded, in the generation's
/// measured fill ([`SchemeColors::tab_fill`]), as at rest hovered, an
/// unselected one pressed in its measured fill ([`SchemeColors::tab_pressed`]);
/// the selected tab in its measured fill and label
/// ([`SchemeColors::tab_selected_off_accent`]), else in the window's
/// background (`tab.active_background`: `defaults.background_color` where
/// unstated), or where the generation draws it on the accent, in its
/// measured fill ([`SchemeColors::tab_selected`], the accent's fill under
/// another accent) lettered in the accent's text; the UI font in the
/// window's text, which a hovered and a pressed tab keep, and a selected one
/// off the accent without a measured label (0.7.2: `tab.font` is
/// `defaults.font`, `hover_text_color` `tab.font.color` and
/// `active_text_color` `defaults.text_color` where unstated).
/// The selected tab's line where it was read ([`SchemeColors::tab_selected_edge`])
/// and its shadow ([`SchemeColors::tab_selected_shadow`]); 0.7.2 states no
/// outline, corners, shadow or indicator.
fn tab(
    c: &SchemeColors,
    g: &Generation,
    paints: &AccentPaints,
    roles: &ColorRoles,
    typography: &Typography,
    motion: Motion,
) -> TabWidget {
    // `tab.bar`, stroke, padding: none: the tabs alone are drawn (measured, macos.md 109)
    let bar = RuleBuilder::new(PartStyle::default())
        .base([
            PartProp::Fill(Paint::None),
            PartProp::Stroke(Stroke::None),
            PartProp::Padding(Edges::all(0.0)),
        ])
        .build();
    let cast: Option<Arc<[ShadowLayer]>> = c
        .tab_selected_shadow
        .map(|layer| Arc::from([layer]))
        .or_else(|| c.segment_shadow.map(Arc::from));
    let tab = RuleBuilder::new(PartStyle::default())
        .base(at_once())
        .base([
            fill(c.tab_fill),
            // `tab.tab.margin`: none: a tab begins where the one before it ends (measured,
            // macos.md 82)
            PartProp::Margin(Edges::all(0.0)),
            // `tab.tab.stroke`, `tab.tab.shadows`: an unselected tab has neither (measured,
            // measured/macos-rows.md MAC-60.19), under Increase Contrast the line read there
            c.tab_edge
                .map_or(PartProp::Stroke(Stroke::None), |edge| edge.stroke(1.0)),
            PartProp::Shadows(None),
            PartProp::MinSize([None, Some(g.tab_min_height)]),
            PartProp::Padding(Edges::symmetric(
                g.tab_padding_vertical,
                g.tab_padding_horizontal,
            )),
            PartProp::Corners(g.tab_corners),
        ])
        // `tab.tab.focus`: round the chosen one, which has the focus (measured,
        // measured/macos-rows.md MAC-63.11, MAC-65.48)
        .base([PartProp::Focus(Some(Arc::new(FocusIndicator {
            offset: g.tab_ring_offset,
            ..control_ring(g, roles, motion)
        })))])
        // Selected, its own shadow, else the selected segment's, its pixels the same (measured,
        // measured/macos-rows.md MAC-60.19, MAC-60.24).
        .rules(
            cast.as_ref()
                .map(|_| RuleSelector::on(WidgetState::SELECTED)),
            cast.map(|layers| PartProp::Shadows(Some(layers))),
        )
        // Hovered, the fill as at rest (the label's measurement below), where 0.7.2
        // macos-monterey.toml states an uncited hover fill (#e8e8ed / #3a3a3c); an unselected tab
        // pressed, the measured fill.
        .rule(
            RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
            [fill(c.tab_fill)],
        )
        .rule(
            RuleSelector::on(WidgetState::PRESSED)
                .except(WidgetState::DISABLED)
                .except(WidgetState::SELECTED),
            std::iter::once(fill(c.tab_pressed)).chain(c.contrast_edges.held_stroke_in_bars()),
        )
        .rule(
            RuleSelector::on(WidgetState::SELECTED),
            // `tab.active_background`: platform-facts.md (§2.11); under another accent its fill
            if g.tab_selected_on_accent {
                Some(fill(c.tab_selected.unwrap_or(roles.accent.fill)))
            } else {
                // `tab.active_background`: platform-facts.md (§2.11); the window's background where
                // no fill was read
                c.tab_selected_off_accent
                    .map(|(selected, _)| selected)
                    .or(roles.window.background)
                    .map(fill)
            },
        )
        .rules(
            c.tab_selected_edge
                .map(|_| RuleSelector::on(WidgetState::SELECTED)),
            c.tab_selected_edge.map(|edge| edge.stroke(1.0)),
        )
        // Under Increase Contrast, the line of what holds the accent.
        .rules(
            paints
                .edge
                .filter(|_| g.tab_selected_on_accent)
                .map(|_| RuleSelector::on(WidgetState::SELECTED)),
            [paints.contrast_stroke()],
        )
        .build();
    // Hovered and pressed, the label as at rest: the hovered tab differs from its normal capture
    // in 0 pixels (os-probe run 45198750893, macOS 15 and 26, `*.hovered.tab`); pressed, labelColor
    // (macOS 15: #242424 over the opaque pressed fill #f0f0f0, which labelColor over it gives;
    // macOS 26: #000000d8 / #ffffffd8, `*.pressed.tab` `label`, the reads of os-probe run
    // 45208260830).
    let rest_label = standing(label(&typography.body, None), g.bar_baseline);
    let rest_color = rest_label
        .stated
        .contains(TextStated::COLOR)
        .then_some(rest_label.color);
    TabWidget::new(
        WidgetOrigin::Native,
        bar,
        tab,
        RuleBuilder::new(rest_label)
            .rules(
                rest_color.into_iter().flat_map(|_| {
                    [WidgetState::HOVER, WidgetState::PRESSED]
                        .map(|state| RuleSelector::on(state).except(WidgetState::DISABLED))
                }),
                rest_color.map(TextProp::Color),
            )
            .rules(
                g.tab_selected_on_accent
                    .then(|| RuleSelector::on(WidgetState::SELECTED)),
                // `defaults.accent_text_color`: platform-facts.md (§2.1.3), on the accent's fill
                [TextProp::Color(roles.accent.foreground)],
            )
            .rules(
                c.tab_selected_off_accent
                    .filter(|_| !g.tab_selected_on_accent)
                    .map(|_| RuleSelector::on(WidgetState::SELECTED)),
                c.tab_selected_off_accent
                    .filter(|_| !g.tab_selected_on_accent)
                    .map(|(_, label)| TextProp::Color(label)),
            )
            .build(),
        RuleBuilder::new(PartStyle::default()).build(),
        RuleBuilder::new(PartStyle::default()).build(),
        RuleBuilder::new(IconStyle::default()).build(),
        // `tab.item_gap`: none (measured, macos.md 82)
        Some(0.0),
        None,
        None,
    )
}

/// The sidebar: its pane in its own background with its own line, where it has
/// one ([`SchemeColors::sidebar_line`]); a
/// selected item in the selection's colours (0.7.2:
/// `sidebar.selection_background` and `selection_text_color` are the
/// selection's where unstated); the UI font (0.7.2: `sidebar.font` is
/// `defaults.font` where unstated) in the measured source-list row's label
/// ([`SchemeColors::sidebar_foreground`]), or in the palette's text where a
/// palette is laid over ([`lay_palette_over`]). No hover fill (0.7.2:
/// `sidebar.hover_background` unset is the pane's fill, "no tint"); a
/// pressed item in its measured fill and the selection's text, or as at rest
/// where the release selects it ([`Generation::row_selected_at_press`]).
fn sidebar(
    c: &SchemeColors,
    g: &Generation,
    roles: &ColorRoles,
    typography: &Typography,
    units: FontUnits,
    direction: Direction,
) -> SidebarWidget {
    let line = match (c.sidebar_line, direction) {
        (None, _) => Stroke::None,
        (Some(line), _) if g.sidebar_line_all_round => Stroke::uniform(1.0, line),
        (Some(line), direction) => {
            let none = StrokeSide::default;
            let line = StrokeSide {
                width: 1.0,
                paint: Paint::Solid(line),
            };
            let [right, left] = match direction {
                Direction::Ltr => [line, none()],
                Direction::Rtl => [none(), line],
            };
            Stroke::sides(none(), right, none(), left, StrokeAlign::Inside)
        }
    };
    let container = RuleBuilder::new(PartStyle::default())
        .base([
            fill(c.sidebar_background),
            PartProp::Stroke(line),
            // `sidebar.container.focus`: no ring, as the table's (measured,
            // measured/macos-rows.md MAC-30.3, F2F-4.1)
            PartProp::Focus(None),
        ])
        .build();
    // Hovered, transparent: the hovered source-list row differs from its normal capture in 0 pixels
    // (os-probe run 45198750893, macOS 15 and 26, `*.hovered.source_list_row`); chosen, and pressed
    // where the press chooses it, the scheme's measured fill (measured/macos-rows.md MAC-61.8,
    // MAC-60.3), else the selection's.
    // `sidebar.selection_background`: platform-facts.md (§2.12, §2.1.3)
    let selected = c.sidebar_selected.unwrap_or(roles.selection.background);
    let pressed = if g.row_selected_at_press {
        c.sidebar_pressed.unwrap_or(selected)
    } else {
        Color::TRANSPARENT
    };
    // A chosen row in a list without the focus has a fill, a text and an icon of its own
    // (measured, measured/macos-rows.md MAC-61.8), else the selection's without the focus.
    let unfocused_selected = WidgetState::SELECTED.union(WidgetState::UNFOCUSED_VIEW);
    let own = &c.source_list;
    // `sidebar.item.fill`: measured/macos-rows.md MAC-61.8; else `defaults`' (§2.1.3)
    let unfocused_fill = own.unfocused.or(roles.selection.unfocused_background);
    // `sidebar.item_label.color`: measured/macos-rows.md MAC-61.8; else `defaults`' (§2.1.3)
    let unfocused_ink = own
        .unfocused_label
        .map(SourceInk::color)
        .or(roles.selection.unfocused_foreground)
        .unwrap_or(c.sidebar_foreground);
    let item = RuleBuilder::new(PartStyle::default())
        // `sidebar.item`, margin, corners, stroke, padding: the selection 10 in from the pane's
        // sides, with no line, the label 8 inside it (measured,
        // measured/macos-rows.md MAC-60.14, MAC-CTL-12.1); its corners are circles on macOS 26
        // (fits.md C15), and on macOS 27 they were not fitted; no ring, the focus changes nothing
        // but the chosen row's colours (MAC-61.8)
        .base([
            PartProp::Margin(Edges::symmetric(0.0, LIST_HIGHLIGHT_INSET)),
            PartProp::Corners(Corners::uniform(g.list_highlight_radius)),
            PartProp::Stroke(Stroke::None),
            PartProp::Padding(Edges::symmetric(LIST_PADDING_VERTICAL, LIST_LABEL_INSET)),
            PartProp::MinSize([None, Some(g.sidebar_row_height)]),
            PartProp::Focus(None),
        ])
        .base(at_once())
        .rule(
            RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
            [fill(Color::TRANSPARENT)],
        )
        .rule(
            RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
            [fill(pressed)],
        )
        .rule(RuleSelector::on(WidgetState::SELECTED), [fill(selected)])
        .rules(
            unfocused_fill.map(|_| RuleSelector::on(unfocused_selected)),
            unfocused_fill.map(fill),
        )
        .build();
    // Hovered, the label as at rest (the same capture); pressed, the selection's text, white over
    // the pressed fill (`*.pressed.source_list_row` `label`, the reads of os-probe run
    // 45208260830).
    let rest_label = label(&typography.body, Some(c.sidebar_foreground));
    let pressed_label = if g.row_selected_at_press {
        // `sidebar.selection_text_color`: platform-facts.md (§2.12, §2.1.3), a pressed item's
        roles.selection.foreground
    } else {
        c.sidebar_foreground
    };
    let (selectors, color) = rest_color_rules(&rest_label, [WidgetState::HOVER]);
    let item_label = RuleBuilder::new(rest_label)
        .rules(selectors, color)
        .rule(
            RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
            [TextProp::Color(pressed_label)],
        )
        .rule(
            RuleSelector::on(WidgetState::SELECTED),
            // `sidebar.selection_text_color`: platform-facts.md (§2.12, §2.1.3)
            [TextProp::Color(roles.selection.foreground)],
        )
        .rule(
            RuleSelector::on(unfocused_selected),
            [TextProp::Color(unfocused_ink)],
        )
        .build();
    // `sidebar.item_icon`: at rest the scheme's, where the accent in force has one, else the
    // text's; the selection's text on a chosen row (measured, measured/macos-rows.md MAC-61.8)
    let selected_icon = IconProp::Color(roles.selection.foreground);
    let item_icon = RuleBuilder::new(IconStyle::default())
        .base([
            IconProp::Size(g.sidebar_icon.size),
            IconProp::Color(own.icon.map_or(c.sidebar_foreground, SourceInk::color)),
        ])
        .rules(
            g.row_selected_at_press
                .then(|| RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED)),
            [selected_icon.clone()],
        )
        .rule(RuleSelector::on(WidgetState::SELECTED), [selected_icon])
        .rule(
            RuleSelector::on(unfocused_selected),
            [IconProp::Color(
                own.unfocused_icon.map_or(unfocused_ink, SourceInk::color),
            )],
        )
        .build();
    let section_header = resized(
        label(&typography.body, own.heading),
        Some(FontSize::Pt(SIDEBAR_HEADING_FONT_PT)),
        SIDEBAR_HEADING_WEIGHT,
        units,
    );
    let mut sidebar = SidebarWidget::new(
        WidgetOrigin::Native,
        container,
        item,
        item_label,
        item_icon,
        RuleBuilder::new(section_header).build(),
        None,
    );
    sidebar.section_header_height = Some(SIDEBAR_HEADING_HEIGHT);
    sidebar.section_header_room_above = Some(SIDEBAR_HEADING_ROOM_ABOVE);
    sidebar.section_header_inset = Some(SIDEBAR_HEADING_INSET);
    sidebar.icon_text_gap = Some(g.sidebar_icon.text_gap);
    sidebar.icon_inset = g.sidebar_icon.inset;
    // `sidebar.width`: a sidebar's split view item, 0.15 of the window, at least 140, with no
    // greatest width (measured, measured/macos-rows.md MAC-RDS-5.3)
    sidebar.width = Some(SidebarWidth::Fraction {
        of_window: 0.15,
        min: 140.0,
        max: None,
    });
    // `sidebar.interaction`: the source list's keys and presses (measured,
    // measured/macos-rows.md F2I-3.1)
    sidebar.interaction = Some(SidebarInteraction::NsOutlineView);
    sidebar.selects_at_press = Some(g.row_selected_at_press);
    // `sidebar.item_gap`: a row begins where the one above it ends (measured,
    // measured/macos-rows.md MAC-CTL-12.1, MAC-60.14)
    sidebar.item_gap = Some(0.0);
    sidebar
}

/// The toolbar: the window's background (0.7.2: `toolbar.background_color`
/// is `defaults.background_color` where unstated), no line and no radius
/// stated (no source gives them), of a least height, with `macos-monterey`'s padding and item gap;
/// its buttons of a least height, their labels in the UI font (`toolbar.font`: `defaults.font` where unstated)
/// and their measured colours,
/// their icons at the toolbar's size (`toolbar.icon_size`:
/// `defaults.icon_sizes.toolbar` where unstated) in their measured colours
/// at rest, hovered, checked and disabled; the button (the toolbar-bezel
/// `NSButton` set as a toolbar item's view) in its measured corners, at rest
/// in its measured fill or, where it draws none, no fill
/// ([`SchemeColors::toolbar_button_rest`]), with its line where one is
/// stated ([`SchemeColors::toolbar_button_edge`]),
/// a hovered and a pressed button in its measured fill (0.7.2 states no
/// button fill); checked, as an on `NSButtonTypePushOnPushOff` toggle, with
/// no outline, its measured fills and labels, or where the generation draws
/// it on the accent the accent's fills ([`AccentPaints::toolbar`]), hovered
/// the fill measured on the default accent
/// ([`SchemeColors::toolbar_checked_hover`]); disabled, the rest fill
/// or none, and its measured label. Its buttons are Tab stops while the
/// system has full keyboard access on.
fn toolbar(
    c: &SchemeColors,
    g: &Generation,
    paints: &AccentPaints,
    typography: &Typography,
    system: Option<&SystemOverrides>,
    motion: Motion,
    direction: Direction,
) -> ToolbarWidget {
    let bar = RuleBuilder::new(PartStyle::default())
        // `toolbar.bar` stroke and corners unstated: platform-facts.md (§2.13) `border.color`,
        // `border.line_width`, `border.corner_radius` ❓: the bar's lower edge is the title bar's
        // separator, whose style the system chooses (`NSWindow.titlebarSeparatorStyle`
        // `.automatic`), and no source gives its colour, width or the bar's radius; 0.7.2's default
        // line and radius had none
        .base([
            fill(c.background),
            PartProp::Padding(physical_edges(
                Edges::new(
                    g.toolbar_padding_vertical,
                    g.toolbar_padding_end,
                    g.toolbar_padding_vertical,
                    g.toolbar_padding_start,
                ),
                direction,
            )),
            PartProp::MinSize([None, Some(TOOLBAR_BAR_HEIGHT)]),
        ])
        .build();
    let checked = |state: WidgetState| RuleSelector::on(WidgetState::CHECKED | state);
    // The icon at rest and hovered its measured colours (M2.FS4c13), pressed where the generation
    // states it; checked, in each of the three its measured colour, over those; disabled, the
    // measured colour, over every other (M2.FS4c14).
    let (icon_rest, icon_hover) = c.toolbar_icon;
    let (checked_icon, checked_hover_icon, checked_pressed_icon) = c.toolbar_checked_icon;
    let button_icon = RuleBuilder::new(IconStyle::default())
        .base([IconProp::Size(g.icon_toolbar), IconProp::Color(icon_rest)])
        .rule(
            RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
            [IconProp::Color(icon_hover)],
        )
        .rules(
            c.toolbar_icon_pressed
                .map(|_| RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED)),
            c.toolbar_icon_pressed.map(IconProp::Color),
        )
        .rule(checked(WidgetState::NONE), [IconProp::Color(checked_icon)])
        .rule(
            checked(WidgetState::HOVER).except(WidgetState::DISABLED),
            [IconProp::Color(checked_hover_icon)],
        )
        .rule(
            checked(WidgetState::PRESSED).except(WidgetState::DISABLED),
            [IconProp::Color(checked_pressed_icon)],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [IconProp::Color(c.toolbar_icon_disabled)],
        )
        .build();
    // At rest, the measured label; hovered, the scheme's hovered label where it states one, else
    // as at rest, measured so; pressed, the measured label; checked, in each of the three its
    // measured label; disabled, the measured label, over every other by egui's order.
    let rest_label = standing(
        label(&typography.body, Some(c.toolbar_label)),
        g.bar_baseline,
    );
    let hover_label = rest_label.color;
    let (checked_label, checked_hover_label, checked_pressed_label) = c.toolbar_checked_label;
    let button_label = RuleBuilder::new(rest_label)
        .rule(
            RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
            [TextProp::Color(
                c.toolbar_label_hover.unwrap_or(hover_label),
            )],
        )
        .rule(
            RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
            [TextProp::Color(c.toolbar_label_pressed)],
        )
        .rule(checked(WidgetState::NONE), [TextProp::Color(checked_label)])
        .rule(
            checked(WidgetState::HOVER).except(WidgetState::DISABLED),
            [TextProp::Color(checked_hover_label)],
        )
        .rule(
            checked(WidgetState::PRESSED).except(WidgetState::DISABLED),
            [TextProp::Color(checked_pressed_label)],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [TextProp::Color(c.toolbar_label_disabled)],
        )
        .build();
    // Checked, the measured fills, or the accent's; hovered, no other accent than the default was
    // fitted, and another keeps the rest fill.
    let (checked_fill, checked_hover, checked_pressed) =
        match (c.toolbar_checked_off_accent, &paints.toolbar) {
            (Some((rest, hover, pressed)), _) => {
                (Some(fill(rest)), Some(fill(hover)), Some(fill(pressed)))
            }
            (None, Some([rest, pressed])) => (
                Some(painted(rest)),
                c.toolbar_checked_hover.map(fill),
                Some(painted(pressed)),
            ),
            (None, None) => (None, None, None),
        };
    // At rest and disabled, the rest fill where the generation states one, else no fill, as
    // measured absent ([`SchemeColors::toolbar_button_rest`]).
    let rest_fill = c
        .toolbar_button_rest
        .map_or(PartProp::Fill(Paint::None), fill);
    // `toolbar.text_button_stroke`: 1 wide inside, #dfdfdf and #414141 (measured,
    // measured/macos-rows.md MAC-54.2)
    let titled = c
        .toolbar_button_shape
        .map(|line| Stroke::uniform(1.0, line));
    // `toolbar.button(HOVER)`, `(PRESSED)` stroke: the whole body filled, a title or none
    // (measured, measured/macos-rows.md MAC-17.2): no line of the titled button's there
    let filled = titled
        .as_ref()
        .filter(|_| c.toolbar_button_edge.is_none())
        .map(|_| PartProp::Stroke(Stroke::None));
    let [hover_edge, pressed_edge] = match c.toolbar_button_active_edges {
        // the line it has there (measured, measured/macos-rows.md MAC-62.16)
        Some(edges) => edges.map(|line| Some(PartProp::Stroke(Stroke::uniform(1.0, line)))),
        None => [filled.clone(), filled],
    };
    let hover_comes = g.motions.toolbar_button_hovered;
    let button = RuleBuilder::new(PartStyle::default())
        .base([
            PartProp::Corners(g.toolbar_button_corners),
            PartProp::MinSize([None, Some(g.toolbar_button_min_height)]),
            // `toolbar.button.padding`, above and below: 0. The button has one height, `min_size`,
            // whatever it holds, a title or an image: its content adds nothing to it and stands in
            // its middle (measured, measured/macos-rows.md MAC-17.1, MAC-57.16, MAC-60.59)
            PartProp::Padding(Edges::symmetric(0.0, g.toolbar_button_padding_horizontal)),
            rest_fill.clone(),
        ])
        .base(c.toolbar_button_edge.map(|edge| edge.stroke(1.0)))
        .base(at_once())
        .rule(
            RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
            std::iter::once(fill(c.toolbar_button_hover)).chain(hover_edge),
        )
        .rules(
            hover_comes.map(|_| {
                RuleSelector::on(WidgetState::HOVER).except(
                    WidgetState::PRESSED
                        .union(WidgetState::CHECKED)
                        .union(WidgetState::DISABLED),
                )
            }),
            hover_comes.map(|change| PartProp::Transition(Some(transition(change, motion)))),
        )
        .rule(
            RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
            std::iter::once(fill(c.toolbar_button_pressed))
                .chain(pressed_edge)
                .chain(
                    c.toolbar_button_held
                        .map(|change| PartProp::Transition(Some(transition(change, motion)))),
                ),
        )
        .rule(
            checked(WidgetState::NONE),
            checked_fill.into_iter().chain([PartProp::Stroke(
                c.toolbar_checked_edge
                    .map_or(Stroke::None, |line| Stroke::uniform(1.0, line)),
            )]),
        )
        .rules(
            checked_hover
                .as_ref()
                .map(|_| checked(WidgetState::HOVER).except(WidgetState::DISABLED)),
            checked_hover,
        )
        .rules(
            checked_pressed
                .as_ref()
                .map(|_| checked(WidgetState::PRESSED).except(WidgetState::DISABLED)),
            checked_pressed,
        )
        .rule(RuleSelector::on(WidgetState::DISABLED), [rest_fill])
        .build();
    let mut toolbar = ToolbarWidget::new(
        WidgetOrigin::Native,
        bar,
        button,
        button_label,
        button_icon,
        RuleBuilder::new(PartStyle::default()).build(),
        Some(g.toolbar_item_gap),
    );
    toolbar.image_button_width = g.toolbar_image_button_width;
    toolbar.text_button_stroke = titled;
    // `toolbar.button_focus`: no Tab stop until Full Keyboard Access is on, and a click leaves the
    // focus where it is (measured, measured/macos-rows.md MAC-30.1, F2F-2.1)
    toolbar.button_focus = Some(if full_keyboard_access(system) {
        ToolbarButtonFocus::Tab
    } else {
        ToolbarButtonFocus::Never
    });
    toolbar
}

/// The status bar: the window's background (0.7.2:
/// `status_bar.background_color` is `defaults.background_color` where
/// unstated) with no line stated; its text in the UI font
/// (`status_bar.font`: `defaults.font` where unstated). AppKit has no such
/// control (platform-facts.md §2.14), so it is synthesized.
fn status_bar(c: &SchemeColors, typography: &Typography) -> StatusBarWidget {
    let mut bar = PartStyle::default();
    // `status_bar.bar` stroke unstated: platform-facts.md (§2.14) `border.padding_horizontal`:
    // macOS has no window status-bar widget, so `← defaults.border` is no source for its line,
    // where 0.7.2's partial border inheritance drew it all round
    bar.apply(&fill(c.background));
    StatusBarWidget::new(
        WidgetOrigin::Synthesized,
        bar,
        label(&typography.body, None),
        PartStyle::default(),
    )
}

/// The popover: the popover's background where a palette states it, else
/// its measured composite, with its shadow, whose first layer is the line
/// round it, and its own corners, with its arrow's size; its text in the UI font (`popover.font`: `defaults.font` where
/// unstated). It grows from `entrance_scale` as it comes over the first of
/// `transitions` and shrinks back to it as it goes over the second.
fn popover(
    c: &SchemeColors,
    g: &Generation,
    roles: &ColorRoles,
    typography: &Typography,
    entrance_scale: f32,
    transitions: [Transition; 2],
) -> PopoverWidget {
    let [comes, goes] = transitions;
    let mut panel = PartStyle::default();
    // `popover.background_color`: platform-facts.md (§2.16)
    let palette = roles.popover.background;
    let background = palette.unwrap_or(c.popover_background);
    let end = c.popover_background_end.filter(|_| palette.is_none());
    for prop in [
        PartProp::Fill(accents::top_to_bottom([
            background,
            end.unwrap_or(background),
        ])),
        shadows(Some(c.popover_shadow)),
        fitted_corners(g, g.popover_corner_radius),
        // `popover.panel.padding`: none, the content fills the panel (measured,
        // measured/macos-rows.md MAC-60.18)
        PartProp::Padding(Edges::all(0.0)),
        PartProp::Transition(Some(comes)),
    ]
    .into_iter()
    .chain(c.popover_rim.stroke())
    {
        panel.apply(&prop);
    }
    // `popover.arrow`, fill, stroke, shadows: the panel's run on into it without a break
    // (measured, measured/macos-rows.md MAC-60.18); its shadow is the panel's, no second one.
    let mut arrow = PartStyle::default();
    for prop in [
        fill(background),
        PartProp::Shadows(None),
        PartProp::MinSize(g.popover_arrow.map(Some)),
    ]
    .into_iter()
    .chain(c.popover_rim.stroke())
    {
        arrow.apply(&prop);
    }
    let mut popover = PopoverWidget::new(
        WidgetOrigin::Native,
        panel,
        arrow,
        label(&typography.body, None),
    );
    popover.entrance_scale = Some(entrance_scale);
    popover.exit_transition = Some(goes);
    popover
}

/// The switch: a track of exact sizes and corners with no outline (0.7.2's
/// track outlines unset: "`None` draws no outline") but Increase Contrast's
/// ([`ContrastEdges::switch`]), off in its fill,
/// `macos-monterey`'s hovered off fill, on in the accent's fill
/// ([`AccentPaints::switch`]), whether hovered or not, pressed and disabled
/// in its own; disabled, off in its fill; a knob of an exact size, on and
/// off (0.7.2: `unchecked_thumb_diameter` and `unchecked_thumb_background` are
/// `thumb_diameter` and `thumb_background` where unset), in its colour with
/// no outline but Increase Contrast's ([`ContrastEdges::switch_thumb`]),
/// disabled in the preset's disabled colour where the scheme states one; its
/// marks for on and off where `state_glyphs`, the user's setting to
/// differentiate without colour; the track's colour and the knob's place
/// each on its own curve ([`Generation::switch_track_transitions`],
/// [`Generation::switch_thumb_transition`]) under `motion`, a press at once.
fn switch(
    c: &SchemeColors,
    g: &Generation,
    paints: &AccentPaints,
    roles: &ColorRoles,
    typography: &Typography,
    state_glyphs: bool,
    motion: Motion,
) -> SwitchWidget {
    let size = [Some(g.switch_track_width), Some(g.switch_track_height)];
    let edge = c.contrast_edges.switch;
    let [stroke, disabled_stroke] = ContrastEdges::strokes(edge);
    let (on_stroke, on_disabled_stroke) = match c.contrast_edges.switch_on {
        Some(lines) => {
            let [on, disabled] = lines.map(|line| PartProp::Stroke(Stroke::uniform(1.0, line)));
            (Some(on), Some(disabled))
        }
        None => (
            edge.map(|_| paints.contrast_stroke()),
            paints.disabled_switch_stroke(),
        ),
    };
    // `switch.track.transition`: off as `to_off`, on as `to_on`, pressed in one frame (measured,
    // measured/macos-rows.md MAC-60.39, MAC-60.40, macOS 15's press MAC-60.54).
    let [to_off, to_on] = g.switch_track_transitions;
    let at_once = || PartProp::Transition(Some(AT_ONCE));
    let track = RuleBuilder::new(PartStyle::default()).base([
        PartProp::Transition(Some(transition(to_off, motion))),
        fill(c.switch_unchecked),
        stroke,
        PartProp::Corners(Corners::uniform(g.switch_track_radius)),
        PartProp::MinSize(size),
        PartProp::MaxSize(size),
        // `switch.track.focus` (measured, measured/macos-rows.md F2F-3.1, F2F-3.2)
        part_ring(g, roles, motion),
    ]);
    // In the other control sizes the track's ends are half circles too.
    let track = g
        .switch_sizes
        .iter()
        .fold(track, |track, &(size, [width, height], _)| {
            track.rule(
                RuleSelector::on(WidgetState::NONE).size(size),
                std::iter::once(PartProp::Corners(Corners::uniform(height / 2.0)))
                    .chain(exact([width, height])),
            )
        })
        // Hovered, the off track as at rest (os-probe run 45208260830, macOS 15, and 45217592058,
        // macOS 26, `*.hovered.switch_off` differs from the normal capture in 0 pixels), where
        // 0.7.2 macos-monterey.toml states an uncited hover fill (#c8c8cd / #4a4a4c); pressed, the
        // measured fill.
        .rule(
            RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
            [fill(c.switch_unchecked)],
        )
        .rule(
            RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
            [fill(c.switch_pressed_unchecked), at_once()]
                .into_iter()
                .chain(c.contrast_edges.held_stroke()),
        )
        .rule(
            RuleSelector::on(WidgetState::CHECKED),
            [
                painted(&paints.switch),
                PartProp::Transition(Some(transition(to_on, motion))),
            ]
            .into_iter()
            .chain(on_stroke),
        )
        .rule(
            RuleSelector::on(WidgetState::CHECKED | WidgetState::PRESSED)
                .except(WidgetState::DISABLED),
            [painted(&paints.switch_pressed), at_once()]
                .into_iter()
                .chain(c.contrast_edges.held_stroke_over(&paints.switch_pressed)),
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            std::iter::once(fill(c.switch_disabled_unchecked)).chain(edge.map(|_| disabled_stroke)),
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED | WidgetState::CHECKED),
            std::iter::once(painted(&paints.switch_disabled)).chain(on_disabled_stroke),
        )
        .build();
    let thumb_edge = c.contrast_edges.switch_thumb;
    let [thumb_stroke, thumb_disabled_stroke] = ContrastEdges::strokes(thumb_edge);
    let thumb = RuleBuilder::new(PartStyle::default())
        .base([
            fill(c.switch_thumb),
            thumb_stroke,
            PartProp::Transition(Some(transition(g.switch_thumb_transition, motion))),
        ])
        .base(exact(g.switch_thumb));
    // `switch.thumb.shadows`: on and off alike (measured, measured/macos-rows.md MAC-60.42,
    // MAC-60.44), held too: over the pressed track the pixels beside the knob are as much darker as
    // at rest (measured, MAC-60.54, MAC-65.46)
    let outside = c.contrast_edges.thumbs_outside.map(|[_, switch]| switch);
    let thumb = match c.switch_thumb_shadow {
        Some(layers) => knob_shadow(thumb, g, layers, outside),
        None => thumb,
    };
    let thumb = thumb
        // The on thumb, `switch.thumb_background`: platform-facts.md (§2.21), white, in the dark
        // scheme at an alpha (measured), and its size (the generation's citation), stated for
        // `CHECKED` (spec §2, `from_state`), before the disabled rule.
        .rule(
            RuleSelector::on(WidgetState::CHECKED),
            std::iter::once(fill(c.switch_thumb)).chain(exact(g.switch_thumb)),
        );
    let thumb = g
        .switch_sizes
        .iter()
        .fold(thumb, |thumb, &(size, _, knob)| {
            // On too: the size's rule stands after the on thumb's.
            thumb.rules(
                [WidgetState::NONE, WidgetState::CHECKED]
                    .map(|state| RuleSelector::on(state).size(size)),
                exact(knob),
            )
        })
        .rules(
            c.switch_pressed_thumb
                .map(|_| RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED)),
            c.switch_pressed_thumb.map(fill),
        )
        // `switch.thumb(PRESSED).transition`: the held colour stands in one frame, as the track's
        // (measured, measured/macos-rows.md MAC-60.54)
        .rule(
            RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
            [at_once()],
        )
        .rules(
            c.switch_disabled_thumb
                .map(|_| RuleSelector::on(WidgetState::DISABLED)),
            c.switch_disabled_thumb.map(fill),
        )
        .rules(
            thumb_edge.map(|_| RuleSelector::on(WidgetState::DISABLED)),
            [thumb_disabled_stroke],
        )
        .build();
    // The label: a text label in labelColor (platform-facts.md (§2.1.1) `color`), the system font
    // at its size and weight (platform-facts.md (§2.1.1) `family`, `size`, `weight`; AppKit's
    // `NSTextField(labelWithString:)` "uses the system default font"). It leads and keeps to the
    // switch: "A toggle style that displays a leading label and a trailing switch", "In macOS, the
    // style uses a minimum of horizontal space by aligning the trailing edge of the label with the
    // leading edge of the switch" (Apple, SwiftUI `ToggleStyle.switch`, developer.apple.com, read
    // 2026-11-23). Hovered, pressed, on and disabled, labelColor as at rest, 13 px, 8 px before
    // the switch (measured, os-probe run 45210835145, SwiftUI `Toggle` with `.toggleStyle(.switch)`,
    // macOS 15 and 26: `switch-label-macos-{15,26}/measure.toml` `*.hovered_toggle_*`,
    // `*.pressed_toggle_*` `label_changed_from_rest_px` 0, `*.normal.toggle_on`,
    // `*.normal.toggle_*_disabled` `same_as` / `within_3_levels_of` the 13 pt labelColor
    // references; `switch-label.toml` `[[item]] toggle_off` fitting width 33 + 8 + the switch).
    let rest_label = label(&typography.body, None);
    let (selectors, color) = rest_color_rules(
        &rest_label,
        [
            WidgetState::HOVER,
            WidgetState::PRESSED,
            WidgetState::CHECKED,
            WidgetState::DISABLED,
            WidgetState::CHECKED | WidgetState::DISABLED,
        ],
    );
    let bar = g.switch_on_mark;
    let shown = RuleSelector::on(WidgetState::CHECKED);
    let mut switch = SwitchWidget::new(
        WidgetOrigin::Native,
        track,
        thumb,
        RuleBuilder::new(rest_label).rules(selectors, color).build(),
        Some(LabelSide::Leading),
        Some(SWITCH_LABEL_GAP),
        Some(false),
        // `switch.show_state_glyphs`: a bar in the switch that is on and a ring in the one that is
        // off, with the setting alone (measured, measured/macos-rows.md MAC-53.1, MAC-56.3)
        Some(state_glyphs),
        // `switch.disabled_opacity`: platform-facts.md (§2.21, §2.1.6)
        Some(roles.disabled_opacity),
    );
    // `switch.on_mark`: measured/macos-rows.md MAC-53.2, MAC-56.3 (measured)
    switch.on_mark = RuleBuilder::new(PartStyle::default())
        .base([
            PartProp::MinSize(bar.size.map(Some)),
            PartProp::Corners(Corners::uniform(bar.corner_radius)),
            PartProp::Margin(Edges::new(0.0, 0.0, 0.0, bar.left)),
        ])
        .rule(
            if bar.when_disabled {
                shown
            } else {
                shown.except(WidgetState::DISABLED)
            },
            [fill(c.switch_on_mark)],
        )
        .build();
    // `switch.off_mark`: a ring of 6, its line inside it (measured, measured/macos-rows.md MAC-63.8,
    // MAC-65.44); none in a switch that is on
    let ring = g.switch_off_mark;
    switch.off_mark = RuleBuilder::new(PartStyle::default())
        .base([
            PartProp::MinSize([Some(SWITCH_OFF_MARK_SIZE); 2]),
            PartProp::Corners(Corners::uniform(SWITCH_OFF_MARK_SIZE / 2.0)),
            PartProp::Margin(Edges::new(0.0, ring.right, 0.0, 0.0)),
            PartProp::Stroke(Stroke::uniform(ring.line, c.switch_off_mark)),
        ])
        .rules(
            std::iter::once(WidgetState::CHECKED)
                .chain((!ring.when_disabled).then_some(WidgetState::DISABLED))
                .map(RuleSelector::on),
            [PartProp::Stroke(Stroke::None)],
        )
        .build();
    switch
}

/// The alert: its panel in the dialog's background where a palette states
/// it, else in its measured fill, with the active window's shadow, whose
/// first layer is the line round it (fits.md S9, S15), and its own corners,
/// of a least width, in the middle of its window; the message, the
/// informative text and the button row each in their own space; its title and
/// its body in the UI font at their own sizes, the title in its weight
/// (0.7.2:
/// `dialog.title_font` and `body_font` are `defaults.font` where unstated);
/// its icon's size, button gap and order, its buttons without icons
/// (macos.md E35); it grows and fades in and goes the same way back under
/// `motion`, which no motion and Reduce Motion collapse (spec §6, resolution
/// step 2; [`resolve`]).
fn dialog(
    c: &SchemeColors,
    g: &Generation,
    roles: &ColorRoles,
    typography: &Typography,
    motion: Motion,
    units: FontUnits,
) -> DialogWidget {
    let mut panel = PartStyle::default();
    for prop in [
        // `dialog.background_color`: platform-facts.md (§2.22)
        fill(roles.dialog.background.unwrap_or(c.dialog_background)),
        shadows(Some(c.dialog_shadow.unwrap_or(c.window_shadow))),
        fitted_corners(g, g.dialog_corner_radius),
        PartProp::MinSize([Some(DIALOG_MIN_WIDTH), None]),
        // none below: the footer's own padding is the whole room from the last text to the buttons
        PartProp::Padding(Edges::new(
            DIALOG_TITLE_BODY_GAP,
            DIALOG_PADDING,
            0.0,
            DIALOG_PADDING,
        )),
    ]
    .into_iter()
    .chain(c.dialog_rim.stroke())
    {
        panel.apply(&prop);
    }
    let mut icon = IconStyle::default();
    icon.apply(&IconProp::Size(g.dialog_icon_size));
    let mut dialog = DialogWidget::new(
        WidgetOrigin::Native,
        panel,
        resized(
            // `defaults.text_color`: platform-facts.md (§2.1.3)
            label(&typography.body, roles.window.foreground),
            Some(FontSize::Pt(g.alert_title_size_pt)),
            g.alert_title_weight,
            units,
        ),
        resized(
            label(&typography.body, None),
            Some(FontSize::Pt(g.alert_body_size_pt)),
            typography.body.weight,
            units,
        ),
        icon,
        DIALOG_BUTTON_GAP,
        Some(g.dialog_button_order),
        // `dialog.entrance` (measured, measured/macos-rows.md MAC-60.36)
        dialog_entrance(Some(DialogEntranceStyle::ScaleFade), motion),
    );
    dialog.entrance_scale = Some(DIALOG_ENTRANCE_SCALE);
    // `dialog.entrance_distance`: none, its middle stays where it is (measured,
    // measured/macos-rows.md MAC-60.36)
    dialog.entrance_distance = Some(0.0);
    dialog.entrance_transition = Some(transition(DIALOG_COMES, motion));
    dialog.entrance_fade_transition = Some(transition(DIALOG_FADES_IN, motion));
    dialog.exit_transition = Some(transition(DIALOG_GOES, motion));
    dialog.scrim_transition = Some(transition(
        Transition {
            duration_ms: g.dialog_scrim_ms,
            delay_ms: 0,
            timing: Timing::Linear,
        },
        motion,
    ));
    dialog.placement = Some(DialogPlacement::Centered);
    dialog.button_icons = Some(false);
    dialog.button_row_shares = Some(DialogButtonShares::Equal { min_shares: 1 });
    dialog.button_row_max = Some(DIALOG_BUTTONS_IN_A_ROW);
    dialog.button_stack_gap = Some(DIALOG_BUTTON_STACK_GAP);
    dialog.button_stack_cancel_gap = g.dialog_button_stack_cancel_gap;
    // `dialog.button`: 28 high (measured, measured/macos-rows.md F2D-2.1, F2D-2.2), which is the
    // large push button, on 26 a capsule (MAC-RDS-2.1) in that button's curve (fits.md C2)
    for &(_, height, radius) in g
        .button_sizes
        .iter()
        .filter(|(size, ..)| *size == ControlSize::Large)
    {
        dialog
            .button
            .apply(&PartProp::MinSize([None, Some(height)]));
        if let Some(radius) = g.dialog_button_radius.or(radius) {
            dialog.button.apply(&fitted_corners(g, radius));
        }
    }
    dialog.text_align = Some(g.dialog_text_align);
    dialog.header_padding = Some(Edges::new(
        DIALOG_PADDING_TOP,
        DIALOG_PADDING,
        0.0,
        DIALOG_PADDING,
    ));
    dialog.footer_padding = Some(Edges::new(
        DIALOG_FOOTER_GAP,
        DIALOG_PADDING,
        DIALOG_PADDING,
        DIALOG_PADDING,
    ));
    dialog
}

/// The pop-up button: its fill with no line, in the default radius (0.7.2:
/// `combo_box.border` is `defaults.border` where unstated), with the push
/// button's shadow where it casts one, of a least height, padded above, below and on the left, the side away from the
/// arrow (the left one mirrored from right to left); hovered as at rest, its
/// disabled fill; the UI font in its colour (0.7.2:
/// `combo_box.font` is `defaults.font` where unstated), the disabled text
/// when disabled (`combo_box.disabled_text_color`:
/// `defaults.disabled_text_color` where unstated); its double chevron, on
/// `macos-monterey` on the accent square, and an editable one's arrow; in the
/// other control sizes its height and, where they were read, its corners, the
/// room before its title and the title's size. Its list
/// is the `menu` (measured, measured/macos.md R15; measured/macos-rows.md
/// MENUS-5.1).
#[expect(
    clippy::too_many_arguments,
    reason = "one caller, which has each of these at hand"
)]
fn combo_box(
    c: &SchemeColors,
    g: &Generation,
    paints: &AccentPaints,
    roles: &ColorRoles,
    typography: &Typography,
    layout: &LayoutMetrics,
    menu: &MenuWidget,
    direction: Direction,
) -> ComboBoxWidget {
    // No stroke, its shadow alone, the push button's: the same pixels lie outside the two bezels
    // on macOS 15 (measured, macos.md 25, 43; os-probe run 45198750893, `*.normal.{popup,push}`
    // `edge_*`), and on macOS 26 the pop-up's edge pixels are its fill (the same run). Under
    // Increase Contrast, the line of [`ContrastEdges::control`].
    let edge = c.contrast_edges.control;
    let [stroke, disabled_stroke] = ContrastEdges::strokes(edge);
    // Hovered and pressed, the edge as at rest: the hovered pop-up differs from its normal
    // capture in 0 pixels, the highlighted one's edge pixels are the rest ones (macOS 15), the
    // pressed one's uncovered edge is its fill (macOS 26) (os-probe runs 45198750893 and
    // 45208260830, `*.hovered.popup`, `*.highlighted.popup`, `*.pressed.popup` `edge_*`).
    // Hovered, the fill as at rest too (`*.hovered.popup` differs in 0 pixels, macOS 15 and 26),
    // where 0.7.2 macos-monterey.toml states an uncited hover fill (#e0e0e5 / #444446).
    let field = RuleBuilder::new(PartStyle::default()).base([
        fill(c.combo_background),
        stroke.clone(),
        // `combo_box.border.corner_radius`: platform-facts.md (§2.24, §2.1.6)
        fitted_corners(g, layout.corner_radius),
        PartProp::Padding(physical_edges(
            Edges::new(
                g.combo_padding_top,
                g.combo_padding_right,
                g.combo_padding_bottom,
                g.combo_padding_left,
            ),
            direction,
        )),
        PartProp::MinSize([None, Some(g.combo_min_height)]),
        shadows(c.button_shadow),
        // `combo_box.field.margin`: none, as the push button's (measured, measured/macos-rows.md
        // MAC-RDS-1.3, MAC-RDS-1.4)
        PartProp::Margin(Edges::all(0.0)),
    ]);
    let field = field.base(at_once());
    let field = g
        .button_sizes
        .iter()
        .fold(field, |field, &(size, height, radius)| {
            field.rule(
                RuleSelector::on(WidgetState::NONE).size(size),
                radius
                    .map(|r| fitted_corners(g, r))
                    .into_iter()
                    .chain([PartProp::MinSize([None, Some(height)])]),
            )
        });
    let leading = match direction {
        Direction::Ltr => EdgeFlags::LEFT,
        Direction::Rtl => EdgeFlags::RIGHT,
    };
    let field = g
        .combo_side_sizes
        .iter()
        .fold(field, |field, &(size, room)| {
            field.rule(
                RuleSelector::on(WidgetState::NONE).size(size),
                [PartProp::PaddingSides(Edges::symmetric(0.0, room), leading)],
            )
        })
        .rule(
            RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
            [fill(c.combo_background), stroke.clone()],
        )
        .rule(
            RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
            [fill(c.combo_pressed), stroke],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            std::iter::once(fill(c.combo_disabled))
                .chain(
                    c.button_shadow
                        .map(|layers| shadows(Some(disabled_shadow(layers)))),
                )
                .chain(edge.map(|_| disabled_stroke)),
        )
        .build();
    // Hovered, the label as at rest (`*.hovered.popup` differs in 0 pixels, the same runs);
    // pressed too: the highlighted cell's label is labelColor within 1 level (macOS 15: #242424 /
    // #ffffffd9 over the opaque pressed fill, which #000000d9 over it gives; macOS 26: #000000d7 /
    // #ffffffd9, os-probe runs 45208260830 and 45217592058, `*.highlighted.popup` `label`).
    let label = RuleBuilder::new(label(&typography.body, Some(c.combo_foreground)));
    let label = in_control_sizes(label, g, &typography.body)
        .rules(
            [WidgetState::HOVER, WidgetState::PRESSED]
                .map(|state| RuleSelector::on(state).except(WidgetState::DISABLED)),
            [TextProp::Color(c.combo_foreground)],
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            // `combo_box.disabled_text_color`: platform-facts.md (§2.24, §2.1.3)
            [TextProp::Color(disabled_text(c, roles))],
        )
        .build();
    // On the accent square ([`arrow_button`]) as the check mark ([`on_accent`]); without one in
    // the label's colour: over the button's fill it gives the #000000db and #ffffffdb read under
    // every accent (fits-accents.md, 2.2; macos-run-e-accents.toml, `popup_arrow_cell`). Disabled,
    // in the disabled text (measured, macos.md 112, measured/macos-rows.md MAC-CTL-3.1; macOS 26:
    // os-probe run 51618929382, `popup_disabled`, whose arrows and label share their strongest
    // pixel, #00000049 and #ffffff47).
    let arrows = match g.combo_arrow_square {
        Some(_) => paints.button_text.unwrap_or(on_accent(c, roles)),
        None => c.combo_foreground,
    };
    let mut chevron = RuleBuilder::new(IconStyle::default())
        .base([
            IconProp::Size(COMBO_ARROW_SIZE),
            IconProp::StrokeWidth(Some(g.combo_chevron_stroke)),
            IconProp::Color(arrows),
        ])
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            // `combo_box.disabled_text_color`: platform-facts.md (§2.24, §2.1.3), the arrows' too
            [IconProp::Color(disabled_text(c, roles))],
        );
    if let Some(square) = g.combo_arrow_square {
        for (size, side, _, stroke) in square.sizes {
            if let Some(stroke) = stroke {
                chevron = chevron.rule(
                    RuleSelector::on(WidgetState::NONE).size(size),
                    [IconProp::Size(side), IconProp::StrokeWidth(Some(stroke))],
                );
            }
        }
    }
    let chevron = chevron.build();
    let mut combo = ComboBoxWidget::new(
        WidgetOrigin::Native,
        field,
        label,
        chevron,
        None,
        // `combo_box.disabled_opacity`: platform-facts.md (§2.24, §2.1.6)
        Some(roles.disabled_opacity),
    );
    // `combo_box.interaction`: NSPopUpButton's keys (measured, measured/macos-rows.md F2I-5.1)
    combo.interaction = Some(ComboBoxInteraction::NsPopUpButton);
    combo.list = menu.panel.clone();
    combo.list_exit_transition = menu.exit_transition;
    combo.item = menu.item.clone();
    combo.item_label = menu.item_label.clone();
    // the pop-up's list is a menu, its chosen item checked in the menu's own column
    // (measured/macos-rows.md MENUS-4.2, MENUS-5.1); an editable combo box's list was not read
    // (MENUS-5.2)
    combo.item_check = menu.check.clone();
    let [inset, room] = g.menu_check_column;
    combo.item_check_placement = Some(RowCheckPlacement::Leading { inset, room });
    // A row's icon is a menu item's, as the list is a menu.
    combo.item_icon = menu.icon.clone();
    combo.item_icon_text_gap = Some(g.menu_icon_text_gap);
    combo.chevron_shape = Some(MarkShape::Lines {
        lines: Arc::from(g.combo_chevron.map(Arc::<[[f32; 2]]>::from)),
        round: g.combo_chevron_round,
    });
    let [size, stroke] = g.combo_edit_chevron;
    // `combo_box.edit_chevron.color`: the plain one's in every state, but held where the scheme has
    // one of its own (measured, measured/macos-rows.md MAC-61.4)
    let held = c.combo_edit_held.and_then(|held| held.arrow);
    combo.edit_chevron = RuleBuilder::new(IconStyle::default())
        .base([
            IconProp::Size(size),
            IconProp::StrokeWidth(Some(stroke)),
            IconProp::Color(arrows),
        ])
        .rules(
            held.map(|_| RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED)),
            held.map(IconProp::Color),
        )
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            // `combo_box.edit_chevron.color`: disabledControlTextColor (measured,
            // measured/macos-rows.md MAC-61.4)
            [IconProp::Color(roles.disabled_text)],
        )
        .build();
    // `combo_box.placeholder`: placeholderTextColor in every state, as a text field's (measured,
    // measured/macos-rows.md MAC-61.5)
    combo.placeholder = RuleBuilder::new(TextStyle::default())
        .base([TextProp::Color(c.placeholder)])
        .build();
    combo.arrow_area_width = Some(COMBO_ARROW_SIZE);
    combo.arrow_inset = Some(g.combo_arrow_inset);
    combo.text_end_room = Some(g.combo_text_end_room);
    combo.edit_arrow_inset = Some(g.combo_edit_arrow_inset);
    let [mini, small, regular, large] = g.combo_edit_radii;
    combo.edit_field = [
        (ControlSize::Mini, mini),
        (ControlSize::Small, small),
        (ControlSize::Large, large),
    ]
    .into_iter()
    .fold(
        RuleBuilder::new(PartStyle::default()).base([fitted_corners(g, regular)]),
        |field, (size, radius)| {
            field.rule(
                RuleSelector::on(WidgetState::NONE).size(size),
                [fitted_corners(g, radius)],
            )
        },
    )
    .build();
    combo
}

/// The square behind a pop-up button's arrows in the accent's paint
/// ([`AccentPaints::arrow_square`]), where the generation draws one, at the
/// trailing end, in each control size; disabled, none (measured, macos.md
/// 112, measured/macos-rows.md MAC-CTL-3.1). The column it stands in is the
/// regular one's ([`COMBO_ARROW_SIZE`]), and every square ends where the
/// column does (MAC-RDS-1.3): a smaller one begins that much after it, the
/// large one that much before it, by a margin below 0.
fn arrow_button(
    g: &Generation,
    paints: &AccentPaints,
    direction: Direction,
) -> RuleSet<PartStyle, PartProp> {
    let Some((square, paint)) = g.combo_arrow_square.zip(paints.arrow_square.as_ref()) else {
        return RuleBuilder::new(PartStyle::default()).build();
    };
    arrow_square(square, paint, |side| {
        physical_edges(
            Edges::new(0.0, 0.0, 0.0, COMBO_ARROW_SIZE - side),
            direction,
        )
    })
    .rule(
        RuleSelector::on(WidgetState::DISABLED),
        [PartProp::Fill(Paint::None)],
    )
    .build()
}

/// The box behind an editable combo box's arrow (measured,
/// measured/macos-rows.md MAC-61.4): the accent square ([`arrow_button`])
/// with its paint while it is held, where the scheme has one
/// ([`HeldSquare`]), and a disabled push button's fill; else a button of its
/// own in the pop-up button's fills. The square was read in the regular
/// size; in the small ones it stands round the middle of the arrow's column,
/// as the arrow does.
fn edit_arrow_button(
    c: &SchemeColors,
    g: &Generation,
    paints: &AccentPaints,
    direction: Direction,
) -> RuleSet<PartStyle, PartProp> {
    let Some((square, paint)) = g.combo_arrow_square.zip(paints.arrow_square.as_ref()) else {
        return RuleBuilder::new(PartStyle::default())
            .base([
                fill(c.combo_background),
                PartProp::MinSize(COMBO_EDIT_BUTTON_SIZE.map(Some)),
                PartProp::MaxSize(COMBO_EDIT_BUTTON_SIZE.map(Some)),
                fitted_corners(g, COMBO_EDIT_BUTTON_RADIUS),
                PartProp::Margin(physical_edges(COMBO_EDIT_BUTTON_MARGIN, direction)),
            ])
            .rule(
                RuleSelector::on(WidgetState::DISABLED),
                [fill(c.combo_disabled)],
            )
            .build();
    };
    let held = c
        .combo_edit_held
        .map(|held| painted(&accents::top_to_bottom(held.fill)));
    arrow_square(square, paint, |side| {
        let beside = (COMBO_ARROW_SIZE - side).max(0.0) / 2.0;
        physical_edges(
            Edges::new(0.0, g.combo_edit_arrow_inset + beside, 0.0, 0.0),
            direction,
        )
    })
    .rules(
        held.as_ref()
            .map(|_| RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED)),
        held,
    )
    .rule(
        RuleSelector::on(WidgetState::DISABLED),
        [fill(c.button_disabled)],
    )
    .build()
}

/// `square` filled with `paint`, in each control size in the margins
/// `margin` gives for its side.
fn arrow_square(
    square: ArrowSquare,
    paint: &Paint,
    margin: impl Fn(f32) -> Edges,
) -> RuleBuilder<PartStyle, PartProp> {
    let sized = |side: f32, radius| {
        [
            PartProp::MinSize([Some(side); 2]),
            PartProp::MaxSize([Some(side); 2]),
            PartProp::Corners(Corners::uniform(radius)),
            PartProp::Margin(margin(side)),
        ]
    };
    let regular = RuleBuilder::new(PartStyle::default())
        .base([painted(paint)])
        .base(sized(COMBO_ARROW_SIZE, square.radius));
    square
        .sizes
        .into_iter()
        .fold(regular, |area, (size, side, radius, _)| {
            area.rule(
                RuleSelector::on(WidgetState::NONE).size(size),
                sized(side, radius),
            )
        })
}

/// The segmented control: a track in its measured fill, in its rim's line
/// where the scheme states one (`macos-tahoe`: none, measured), at the default
/// radius (`segmented_control.border`: `defaults.border` where unstated), no
/// shadow; segments of a least height with no gap between them (macos.md
/// E30) but their separator, `macos-monterey`'s padding above and
/// below, an unselected one pressed in its measured fill, the selected one,
/// at rest and pressed, in `macos-monterey`'s own fills, else the accent's
/// ([`AccentPaints::segment`]); the UI font in the window's text (`segmented_control.font`:
/// `defaults.font` where unstated), the selected one's in
/// `macos-monterey`'s own colour, else the accent's text
/// (`active_text_color`: `defaults.accent_text_color` where unstated).
fn segmented_control(
    c: &SchemeColors,
    g: &Generation,
    paints: &AccentPaints,
    roles: &ColorRoles,
    typography: &Typography,
    layout: &LayoutMetrics,
    motion: Motion,
) -> SegmentedControlWidget {
    // A segment's stroke: none, the line being the track's (measured, measured/macos-rows.md
    // MAC-60.19); hovered too (os-probe run 45198750893, macOS 15 and 26, `*.hovered.segment`
    // differs from the normal capture in 0 pixels; under Increase Contrast too,
    // measured/macos-rows.md MAC-CTC-5.1). Pressed, none on macOS 26 (the edge pixels are the
    // fill, `*.pressed.segment` `edge_*`); macOS 15 changes the rows above and below it, the
    // track's line, and the separators beside it (measured/macos-rows.md MAC-51.2), which are no
    // stroke of the segment's either.
    let track_edge = c
        .segmented_rim
        // `segmented_control.border.line_width`: platform-facts.md (§2.25, §2.1.6)
        .map_or(PartProp::Stroke(Stroke::None), |rim| {
            rim.stroke(layout.border_width)
        });
    let separator = RuleBuilder::new(PartStyle::default())
        .base([
            PartProp::MinSize([
                Some(g.segment_separator_width),
                Some(g.segment_separator_height),
            ]),
            PartProp::MaxSize([
                Some(g.segment_separator_width),
                Some(g.segment_separator_height),
            ]),
            PartProp::Stroke(Stroke::None),
            fill(c.segment_separator),
        ])
        // `segmented_control.separator(SELECTED).fill`: none: a line stands between two unselected
        // segments alone, under Increase Contrast too (macos.md E28, E30; measured,
        // measured/macos-rows.md MAC-60.31)
        .rule(
            RuleSelector::on(WidgetState::SELECTED),
            [PartProp::Fill(Paint::None)],
        )
        .build();
    let track = RuleBuilder::new(PartStyle::default())
        .base([
            fill(c.segmented_track),
            track_edge,
            // `segmented_control.border.corner_radius`: platform-facts.md (§2.25, §2.1.6), on
            // macOS 26 and 27 in the continuous curve (fits.md C9)
            fitted_corners(g, layout.corner_radius),
            // `segmented_control.track.padding`: none: the first segment begins where the control
            // does (measured, measured/macos-rows.md MAC-60.19)
            PartProp::Padding(Edges::all(0.0)),
        ])
        .base(no_shadow(g.segmented_shadow_enabled));
    let track = g
        .segment_sizes
        .iter()
        .filter_map(|&(size, _, radius)| Some((size, radius?)))
        .fold(track, |track, (size, radius)| {
            track.rule(
                RuleSelector::on(WidgetState::NONE).size(size),
                [fitted_corners(g, radius)],
            )
        })
        .rules(
            c.contrast_edges
                .segmented_disabled
                .map(|_| RuleSelector::on(WidgetState::DISABLED)),
            c.contrast_edges
                .segmented_disabled
                .map(|edge| edge.stroke(1.0)),
        )
        .build();
    let (selected, selected_pressed) = match c.segmented_active {
        Some((rest, pressed)) => (Some(fill(rest)), Some(fill(pressed))),
        None => (
            paints.segment.as_ref().map(painted),
            paints.segment_pressed.as_ref().map(painted),
        ),
    };
    let segment = g.segment_sizes.iter().fold(
        RuleBuilder::new(PartStyle::default()).base([
            PartProp::MinSize([None, Some(g.segment_height)]),
            // `segmented_control.segment`, fill, stroke, shadows, margin: none of its own at rest,
            // the track's fill shows; corners: the selected one's, which are the track's
            // (measured, measured/macos-rows.md MAC-60.19)
            PartProp::Fill(Paint::None),
            PartProp::Stroke(Stroke::None),
            PartProp::Margin(Edges::all(0.0)),
            // `segmented_control.border.corner_radius`: platform-facts.md (§2.25, §2.1.6), on
            // macOS 26 and 27 in the continuous curve (fits.md C10)
            fitted_corners(g, layout.corner_radius),
            // `segmented_control.segment.transition` (measured, measured/macos-rows.md MAC-60.10)
            PartProp::Transition(Some(AT_ONCE)),
            // `segmented_control.segment.focus`: round the selected one, which has the focus
            // (measured, measured/macos-rows.md F2F-3.1, F2F-3.2)
            part_ring(g, roles, motion),
        ]),
        |segment, &(size, height, radius)| {
            segment.rule(
                RuleSelector::on(WidgetState::NONE).size(size),
                std::iter::once(PartProp::MinSize([None, Some(height)]))
                    .chain(radius.map(|radius| fitted_corners(g, radius))),
            )
        },
    );
    let segment = segment
        .base([PartProp::Padding(Edges::symmetric(
            g.segment_padding_vertical,
            g.segment_padding_horizontal,
        ))])
        .base((!c.segment_shadow_unread).then_some(PartProp::Shadows(None)))
        .rules(
            c.segment_shadow_unread
                .then(|| RuleSelector::on(WidgetState::NONE).except(WidgetState::SELECTED)),
            [PartProp::Shadows(None)],
        )
        // Pressed, an unselected segment's measured fill. Hovered, no fill of its own: the
        // hovered segment differs from its normal capture in 0 pixels (the label's measurement
        // below), where 0.7.2 macos-monterey.toml states an uncited hover fill (#e0e0e5 /
        // #444446).
        .rule(
            RuleSelector::on(WidgetState::PRESSED)
                .except(WidgetState::DISABLED)
                .except(WidgetState::SELECTED),
            std::iter::once(fill(c.segment_pressed)).chain(c.contrast_edges.held_stroke_in_bars()),
        )
        .rule(
            RuleSelector::on(WidgetState::SELECTED),
            selected
                .into_iter()
                .chain(c.segment_shadow.map(|layers| shadows(Some(layers))))
                .chain(
                    paints
                        .segment_edge
                        .map(|edge| accents::edge_stroke(Some(edge))),
                ),
        )
        .rule(
            RuleSelector::on(WidgetState::SELECTED | WidgetState::PRESSED)
                .except(WidgetState::DISABLED),
            selected_pressed.into_iter().chain(
                paints
                    .segment_edge_pressed
                    .map(|edge| accents::edge_stroke(Some(edge))),
            ),
        )
        // `segmented_control.segment(SELECTED | DISABLED)`: where its own fill was read
        .rules(
            paints
                .segment_disabled
                .as_ref()
                .map(|_| RuleSelector::on(WidgetState::SELECTED | WidgetState::DISABLED)),
            paints
                .segment_disabled
                .as_ref()
                .map(painted)
                .into_iter()
                .chain(paints.segment_edge_disabled.map(accents::whole_stroke)),
        )
        .build();
    // Hovered, the label as at rest (`*.hovered.segment` differs in 0 pixels, macOS 15 and 26);
    // pressed too (macOS 15: #242424 over the opaque pressed fill #f0f0f0, which labelColor over
    // it gives, dark #ffffffd9 as at rest; macOS 26: #000000d8 / #ffffffd8, `*.pressed.segment`
    // `label`, the reads of os-probe run 45208260830).
    let rest_label = standing(label(&typography.body, None), g.bar_baseline);
    let (selectors, color) =
        rest_color_rules(&rest_label, [WidgetState::HOVER, WidgetState::PRESSED]);
    // `segmented_control.active_text_color`: platform-facts.md (§2.25); else the accent's text, on
    // the accent's fill (§2.1.3)
    let active = c
        .segmented_active_foreground
        .unwrap_or(roles.accent.foreground);
    let segment_label = in_control_sizes(RuleBuilder::new(rest_label), g, &typography.body)
        .rules(selectors, color)
        .rule(
            RuleSelector::on(WidgetState::SELECTED),
            [TextProp::Color(active)],
        )
        // Disabled, an unselected segment's own label and the chosen one's, the same or on the
        // accent at half its strength.
        .rule(
            RuleSelector::on(WidgetState::DISABLED),
            [TextProp::Color(c.segment_disabled_label)],
        )
        .rule(
            RuleSelector::on(WidgetState::SELECTED | WidgetState::DISABLED),
            [TextProp::Color(if c.segmented_active.is_some() {
                c.segment_disabled_label
            } else {
                active.mul_alpha(SEGMENT_DISABLED_LABEL_ALPHA)
            })],
        )
        .build();
    let mut control = SegmentedControlWidget::new(
        WidgetOrigin::Native,
        track,
        segment,
        segment_label,
        separator,
        g.segment_separator_width,
        // `segmented_control.disabled_opacity`: platform-facts.md (§2.25, §2.1.6)
        Some(roles.disabled_opacity),
    );
    control.segment_gap = Some(0.0);
    control
}

/// The box: its measured fill where a palette states no card's (0.7.2:
/// `card.background_color` is `defaults.surface_color` where unstated),
/// padded, in its measured outline and corners (0.7.2 states no outline,
/// corners or shadow of it).
fn card(c: &SchemeColors, g: &Generation, roles: &ColorRoles) -> CardWidget {
    let container = box_frame(c, g, roles)
        .base([PartProp::Padding(Edges::symmetric(
            g.card_padding_vertical,
            g.card_padding_horizontal,
        ))])
        .build();
    CardWidget::new(WidgetOrigin::Native, container)
}

/// The frame of AppKit's box: its fill, its line where its generation draws
/// one, and its corners.
fn box_frame(
    c: &SchemeColors,
    g: &Generation,
    roles: &ColorRoles,
) -> RuleBuilder<PartStyle, PartProp> {
    let stroke = match (c.card_border, g.card_border_width) {
        // its edge's pixels, the fill under them included
        (Some(color), Some(width)) => Stroke::uniform_aligned(width, color, StrokeAlign::Outside),
        _ => Stroke::None,
    };
    RuleBuilder::new(PartStyle::default()).base([
        // `card.background_color`: platform-facts.md (§2.26)
        fill(roles.card.background.unwrap_or(c.card_fill)),
        PartProp::Stroke(stroke),
        fitted_corners(g, g.card_corner_radius),
        // `card.container.shadows`, `group_box.container.shadows`: none (measured,
        // measured/macos-rows.md MAC-60.20)
        PartProp::Shadows(None),
    ])
}

/// The titled box: the box's frame (measured, macos.md 109;
/// measured/macos-rows.md MAC-CTL-13.1). Its title stands on top of the frame
/// at its leading side ([`Generation::group_box_title`]). Of the title's font
/// the size alone is stated: the rest is the body's.
fn group_box(
    c: &SchemeColors,
    g: &Generation,
    roles: &ColorRoles,
    typography: &Typography,
    units: FontUnits,
) -> GroupBoxWidget {
    let sized = resized(
        label(&typography.body, None),
        Some(FontSize::Pt(GROUP_BOX_TITLE_SIZE_PT)),
        typography.body.weight,
        units,
    );
    let title = TextStyle {
        size_px: sized.size_px,
        defined_size: sized.defined_size,
        centre_baseline: sized.centre_baseline,
        line_gap: sized.line_gap,
        stated: TextStated::SIZE_PX,
        ..TextStyle::default()
    };
    let [title_side, title_below] = g.group_box_title;
    let mut group_box = GroupBoxWidget::new(
        WidgetOrigin::Native,
        // `group_box.container.padding`: 5, `NSBox.contentViewMargins` "By default, these are both
        // 5.0" (documented, macos.md 96)
        box_frame(c, g, roles)
            .base([PartProp::Padding(Edges::all(GROUP_BOX_PADDING))])
            .build(),
        // `group_box.title.color`: labelColor (measured, measured/macos-rows.md MAC-60.23)
        RuleBuilder::new(title)
            .base(roles.window.foreground.map(TextProp::Color))
            .build(),
        // `group_box.title_align`: on the left (measured, measured/macos-rows.md MAC-CTL-13.1,
        // MAC-CTL-13.2, MAC-61.2)
        Some(TitleAlign::Start),
        // the same distance at the other side, where the title begins from right to left
        Some(Edges::new(0.0, title_side, title_below, title_side)),
    );
    // `group_box.title_placement`: the body begins under the title (measured,
    // measured/macos-rows.md MAC-CTL-13.1, MAC-CTL-13.2, MAC-61.2)
    group_box.title_placement = Some(TitlePlacement::Above);
    group_box
}

/// The token of a token field (measured, measured/macos.md A17;
/// measured/macos-rows.md MAC-CTL-6.1): on the default accent its tint of it
/// ([`drop_accent_measurements`]), no line (on macOS 26 as macOS 27's
/// comparison read it again, after MAC-57.39), its height, its corners and
/// its text's colour.
fn tag(c: &SchemeColors, typography: &Typography) -> TagWidget {
    TagWidget::new(
        WidgetOrigin::Native,
        RuleBuilder::new(PartStyle::default())
            .base(c.tag_fill.map(fill))
            .base([
                PartProp::Stroke(Stroke::None),
                PartProp::Corners(Corners::uniform(TAG_RADIUS)),
                PartProp::MinSize([None, Some(TAG_HEIGHT)]),
                // `tag.container.padding` (measured, measured/macos-rows.md MAC-61.12)
                PartProp::Padding(Edges::symmetric(0.0, TAG_PADDING_HORIZONTAL)),
            ])
            .build(),
        RuleBuilder::new(standing(
            // `tag.label.color`: labelColor: over each token's fill it gives the pixels read
            // (derived, measured/macos-rows.md MAC-CTL-6.1); in the field's font, the UI font
            // (measured, measured/macos-rows.md MAC-60.21)
            label(&typography.body, Some(c.foreground)),
            TAG_BASELINE,
        ))
        .build(),
    )
}

/// The path control: every item in the UI font (MAC-60.21) and the muted
/// text, the last one too, and the room of its chevron (measured,
/// measured/macos.md A17; measured/macos-rows.md MAC-CTL-7.1).
fn breadcrumb(roles: &ColorRoles, typography: &Typography) -> BreadcrumbWidget {
    // `breadcrumb.container`, `breadcrumb.item`, fill, stroke, corners, shadows: the text and the
    // chevrons alone are drawn (measured, measured/macos-rows.md MAC-60.20); the control 22 high,
    // the whole room between two items its chevron's (MAC-CTL-7.1).
    let no_frame = [
        PartProp::Fill(Paint::None),
        PartProp::Stroke(Stroke::None),
        PartProp::Corners(Corners::uniform(0.0)),
        PartProp::Shadows(None),
        PartProp::Padding(Edges::all(0.0)),
    ];
    BreadcrumbWidget::new(
        WidgetOrigin::Native,
        RuleBuilder::new(PartStyle::default())
            .base(no_frame.clone())
            .base([PartProp::MinSize([None, Some(BREADCRUMB_HEIGHT)])])
            .build(),
        RuleBuilder::new(PartStyle::default())
            .base(no_frame)
            .build(),
        RuleBuilder::new(label(
            &typography.body,
            // `defaults.muted_color`: platform-facts.md (§2.1.3), every item's (macos-rows.md
            // MAC-CTL-7.1)
            roles.window.foreground_muted,
        ))
        .build(),
        Some(BREADCRUMB_ARROW_ROOM),
    )
}

/// The graphical date picker (measured, measured/macos-rows.md MAC-61.15):
/// its ground, the title in labelColor, the weekdays' letters in
/// secondaryLabelColor, rows 18 apart; the days in labelColor, another
/// month's and today's in their own; the chosen day's box. It was read
/// without the focus, where today keeps its colour while it is chosen: with
/// it the chosen day is the list's ([`list`]), and so is one that cannot be
/// chosen, which was not read either.
fn calendar(c: &SchemeColors, g: &Generation, roles: &ColorRoles) -> CalendarWidget {
    let text = |color: Color| TextStyle {
        color,
        stated: TextStated::COLOR,
        ..TextStyle::default()
    };
    let mut calendar = CalendarWidget::new(
        WidgetOrigin::Native,
        None,
        text(c.foreground),
        Some(CALENDAR_ROW_HEIGHT),
        None,
        None,
    );
    calendar.weekday_label = text(c.muted);
    if let Some(ground) = c.calendar.ground {
        calendar.container.apply(&fill(ground));
    }
    if let Some(panel) = c.calendar.panel {
        // `calendar.popup`: the line outside it and its shadow are the popover's to the pixel
        // (measured, measured/macos-rows.md MAC-63.2, MAC-65.43), and it has no other line
        for prop in [
            fill(panel),
            shadows(Some(c.popover_shadow)),
            PartProp::Corners(Corners::uniform(g.calendar_panel_radius)),
            PartProp::Stroke(Stroke::None),
        ] {
            calendar.popup.apply(&prop);
        }
    }
    let chosen = WidgetState::SELECTED.union(WidgetState::UNFOCUSED_VIEW);
    // `calendar.day.fill`: the chosen one's, a list's chosen row's without the focus
    // (measured, measured/macos-rows.md MAC-61.15)
    let fill_of_chosen = roles.selection.unfocused_background;
    calendar.day = RuleBuilder::new(PartStyle::default())
        .base([
            PartProp::MinSize(CALENDAR_DAY_SIZE.map(Some)),
            PartProp::Corners(Corners::uniform(CALENDAR_DAY_RADIUS)),
        ])
        .rules(
            fill_of_chosen.map(|_| RuleSelector::on(chosen)),
            fill_of_chosen.map(fill),
        )
        .build();
    let at_rest = || {
        RuleSelector::on(WidgetState::NONE)
            .except(WidgetState::SELECTED.union(WidgetState::DISABLED))
    };
    calendar.day_label = RuleBuilder::new(TextStyle::default())
        .rules(
            [at_rest(), RuleSelector::on(chosen)],
            [TextProp::Color(c.foreground)],
        )
        .rules(
            c.calendar
                .other_month
                .map(|_| at_rest().matcher(Some(CalendarDay::OtherMonth))),
            c.calendar.other_month.map(TextProp::Color),
        )
        .rules(
            c.calendar.today.into_iter().flat_map(|_| {
                [at_rest(), RuleSelector::on(chosen)]
                    .map(|selector| selector.matcher(Some(CalendarDay::Today)))
            }),
            c.calendar.today.map(TextProp::Color),
        )
        .build();
    calendar
}

/// The disclosure group: no frame of its own, no line and no shadow
/// (measured, macos.md 47); a
/// header of a least height with no fill; its title in the UI font
/// (`expander.font`: `defaults.font` where unstated); the arrow's size,
/// colour, gap to the title and side, pressed in its measured colour where
/// the scheme states one.
///
/// The control the model's expander stands for is SwiftUI's
/// `DisclosureGroup`, a chevron and a title over collapsible content, not
/// AppKit's push disclosure button (`NSBezelStylePushDisclosure`): that one
/// draws no title, only its chevron on a bezel, so its measured pressed
/// fills are not the header's.
fn expander(
    c: &SchemeColors,
    g: &Generation,
    roles: &ColorRoles,
    typography: &Typography,
    motion: Motion,
) -> ExpanderWidget {
    let container = RuleBuilder::new(PartStyle::default())
        .base([
            // `expander.container.fill`: none (measured, macos.md 47)
            PartProp::Fill(Paint::None),
            PartProp::Stroke(Stroke::None),
            PartProp::Corners(Corners::uniform(0.0)),
        ])
        .base(no_shadow(g.expander_shadow_enabled))
        .build();
    // SwiftUI's `DisclosureGroup`, collapsed, draws no fill behind its title (its label's core
    // pixel lies on the window's background), at rest, hovered or pressed, and its title in
    // labelColor at 13 px as at rest: 0 of its pixels change hovered or pressed, at the chevron or
    // at the label (os-probe run 45214606115, macOS 15 and 26,
    // `switch-label-macos-{15,26}/measure.toml` `*.normal.disclosure` `label_ink`,
    // `label_within_3_levels_of`, `*.hovered_disclosure_*`, `*.pressed_disclosure_*`
    // `label_changed_from_rest_px`), where 0.7.2 macos-monterey.toml states an uncited hover fill
    // (#e0e0e5 / #444446). Hovered, its chevron as at rest (`chevron_changed_from_rest_px` 0);
    // pressed, darker in light and unchanged in dark ([`SchemeColors::expander_arrow_pressed`]).
    let no_fill = fill(Color::TRANSPARENT);
    let header = RuleBuilder::new(PartStyle::default())
        .base([
            PartProp::MinSize([None, Some(EXPANDER_HEADER_HEIGHT)]),
            PartProp::Padding(Edges::symmetric(EXPANDER_HEADER_PADDING_VERTICAL, 0.0)),
            no_fill.clone(),
        ])
        .rules(
            [WidgetState::HOVER, WidgetState::PRESSED]
                .map(|state| RuleSelector::on(state).except(WidgetState::DISABLED)),
            [no_fill],
        )
        .build();
    let rest_label = label(&typography.body, None);
    let (selectors, color) =
        rest_color_rules(&rest_label, [WidgetState::HOVER, WidgetState::PRESSED]);
    let arrow = RuleBuilder::new(IconStyle::default())
        .base([
            IconProp::Size(EXPANDER_ARROW_SIZE),
            IconProp::StrokeWidth(Some(EXPANDER_ARROW_STROKE)),
            IconProp::Color(c.expander_arrow),
        ])
        .rule(
            RuleSelector::on(WidgetState::HOVER).except(WidgetState::DISABLED),
            [IconProp::Color(c.expander_arrow)],
        )
        .rule(
            RuleSelector::on(WidgetState::PRESSED).except(WidgetState::DISABLED),
            [IconProp::Color(
                c.expander_arrow_pressed.unwrap_or(c.expander_arrow),
            )],
        )
        .build();
    let mut expander = ExpanderWidget::new(
        WidgetOrigin::Native,
        container,
        header,
        RuleBuilder::new(rest_label).rules(selectors, color).build(),
        arrow,
        Some(g.expander_arrow_side),
        Some(EXPANDER_ARROW_GAP),
        // `expander.content_indent`: none, the content stands in the group's whole width
        // (measured, measured/macos-rows.md MAC-61.14)
        Some(0.0),
        // `expander.frame_enabled` (macos.md 47)
        Some(false),
    );
    expander.arrow_shape = Some(MarkShape::Lines {
        lines: Arc::from([Arc::from(EXPANDER_ARROW_LINE)]),
        round: true,
    });
    // `expander.arrow_focus`: the usual ring, its inner edge square, round the arrow alone
    // (measured, measured/macos-rows.md MAC-61.14); 59 wide round our square of 9, where AppKit's
    // is 58 round a view of 8 x 9
    let mut ring = control_ring(g, roles, motion);
    ring.offset = EXPANDER_ARROW_RING_OFFSET;
    ring.offset_sides = Some(EXPANDER_ARROW_RING_SIDES);
    ring.corners = Some(Corners::NONE);
    expander.arrow_focus = Some(ring);
    expander
}

#[cfg(all(test, feature = "serde"))]
mod snapshots;
#[cfg(test)]
mod tests;
