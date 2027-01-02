//! The widgets of a resolved theme and the [`ResolvedTheme`] that holds them
//! (spec §5): the first slice's six, `button`, `checkbox`, `radio`,
//! `scrollbar`, `list` and `tooltip`, here, and the other 28 in the modules
//! below (`text_area` is an `InputWidget`).
//!
//! A ruled widget holds one rule set per part and answers a query with the
//! part's concrete style, through a getter per part and a combined
//! `parts(query)`; a static widget holds its parts as public fields. Nothing
//! outside the crate constructs a widget or a resolved theme (spec §6).

use std::collections::BTreeMap;
use std::sync::Arc;

use super::color::Color;
use super::geometry::ShadowLayer;
use super::icons::IconThemeSpec;
use super::layout::{HeaderLinePlacement, LayoutMetrics, TitleAlign};
use super::marks::Marks;
use super::motion::{CaretSpec, MotionTokens, Transition, UiTimings};
use super::preset::Preset;
use super::query::{ButtonQuery, ListQuery, Scheme, StyleQuery, ThemeContext};
use super::required::Unstated;
use super::roles::ColorRoles;
use super::rules::{
    ButtonMatcher, IconProp, ListMatcher, PartProp, RuleBuilder, RuleSet, TextProp,
};
use super::style::{FocusIndicator, IconStyle, PartStyle, TextStyle};
use super::typography::Typography;
use super::window::WindowChrome;

/// Whether a widget is the platform's own control or one the crate
/// synthesizes for a platform that lacks it (spec §5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize),
    serde(rename_all = "snake_case")
)]
pub enum WidgetOrigin {
    /// The platform's own control, styled from its sources.
    Native,
    /// A control the platform does not have, styled by the crate from the
    /// platform's own roles, typography and corners (its labelled estimate).
    Synthesized,
}

/// A rule set of part styles.
type PartRules<M = ()> = RuleSet<PartStyle, PartProp, M>;
/// A rule set of text styles.
type TextRules<M = ()> = RuleSet<TextStyle, TextProp, M>;
/// A rule set of icon styles.
type IconRules<M = ()> = RuleSet<IconStyle, IconProp, M>;

mod badge;
mod breadcrumb;
mod calendar;
mod card;
mod combo_box;
mod dialog;
mod expander;
mod group_box;
mod input;
mod link;
mod menu;
mod menu_bar;
mod message;
mod popover;
mod progress_bar;
mod rich_text;
mod segmented_control;
mod separator;
mod sidebar;
mod slider;
mod spinner;
mod splitter;
mod status_bar;
mod switch;
mod tab;
mod tag;
mod toolbar;
mod tree;
#[cfg(feature = "text-search")]
mod win_ui_search;

pub use badge::{BadgeParts, BadgeWidget};
pub use breadcrumb::{BreadcrumbParts, BreadcrumbWidget};
pub use calendar::{
    BevelFrame, CalendarInteraction, CalendarParts, CalendarWidget, DateTablePlacement, DayStrike,
};
pub use card::{CardParts, CardWidget};
pub use combo_box::{
    ColorSwatch, ComboBoxInteraction, ComboBoxParts, ComboBoxWidget, RowCheckPlacement,
};
pub use dialog::{DialogButtonPlaces, DialogInteraction, DialogWidget};
pub use expander::{ExpanderParts, ExpanderWidget};
pub use group_box::{GroupBoxParts, GroupBoxWidget};
pub use input::{CaretTyping, InputInteraction, InputParts, InputWidget, StepButtons};
pub use link::{LinkParts, LinkWidget};
pub use menu::{MenuInteraction, MenuParts, MenuSection, MenuWidget};
pub use menu_bar::{MenuBarParts, MenuBarWidget};
pub use message::{MessageParts, MessageWidget};
pub use popover::PopoverWidget;
pub use progress_bar::{
    IndeterminateMotion, IndeterminateSegment, ProgressBarParts, ProgressBarWidget,
    ProgressLabelLayout, ProgressShortFill, ProgressStripes,
};
pub use rich_text::{RichTextLayout, RichTextWidget};
pub use segmented_control::{SegmentedControlParts, SegmentedControlWidget};
pub use separator::SeparatorWidget;
pub use sidebar::{SidebarInteraction, SidebarParts, SidebarWidget, SidebarWidth};
pub use slider::{SliderInteraction, SliderParts, SliderWidget};
pub use spinner::{
    ArcMotion, ArcTurns, SpinnerDiameters, SpinnerKind, SpinnerSpokes, SpinnerWidget,
};
pub use splitter::{SplitterParts, SplitterWidget};
pub use status_bar::StatusBarWidget;
pub use switch::{SlideFill, SwitchParts, SwitchWidget};
pub use tab::{TabInteraction, TabLayout, TabParts, TabWidget};
pub use tag::{TagParts, TagWidget};
pub use toolbar::{ToolbarButtonFocus, ToolbarLayout, ToolbarParts, ToolbarWidget};
pub use tree::{TreeParts, TreeWidget};
#[cfg(feature = "text-search")]
pub use win_ui_search::win_ui_search_key;

/// A part rule set that states nothing: an empty base style, no rule.
fn unstated_part<M>() -> PartRules<M> {
    RuleBuilder::new(PartStyle::default()).build()
}

/// A text rule set that states nothing.
fn unstated_text<M>() -> TextRules<M> {
    RuleBuilder::new(TextStyle::default()).build()
}

/// An icon rule set that states nothing.
fn unstated_icon<M>() -> IconRules<M> {
    RuleBuilder::new(IconStyle::default()).build()
}

// ---------------------------------------------------------------------------
// button
// ---------------------------------------------------------------------------

/// How a button-like widget answers the keyboard and the pointer
/// ([`ButtonWidget::interaction`]): a push or tool button, a check box, a
/// radio button, a switch, a segment of a segmented control, a tag's remove
/// button and an expander's header.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// no `Default`: the type stands only in `Option` fields, where a default would be an invented value
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum ButtonInteraction {
    /// Qt's buttons (`QAbstractButton`, and the Qt Quick controls KDE draws
    /// with them), as KDE runs them (Qt 6.12.1, Breeze 6.8.4):
    ///
    /// * **The keys** (kde-more.md K177): Space and Select press every
    ///   button-like widget; Enter and Return press none of them. Only where
    ///   [`DialogWidget::interaction`](crate::DialogWidget::interaction) is
    ///   [`DialogInteraction::QDialog`] do they press a push button that stands in the dialog (K234's
    ///   `autoDefault` button, or the dialog's default button), and does a
    ///   check box pass them on to the dialog, which presses its default
    ///   button (K234). Under
    ///   [`DialogInteraction::KirigamiDialog`] they press no button (K234, K377).
    /// * **Space held** (K177): the button goes down at the key's press, a
    ///   repeat of the held key is no further press, and the button acts at
    ///   the key's release; the Qt Quick controls act at the release too.
    ///   While Space holds it down the button is drawn pressed and not
    ///   hovered: a check box's fill darkens and no hover line is drawn
    ///   (K166).
    /// * **A press of the pointer** gives a push button and a check box the
    ///   focus (K205, K731); a date picker's tool buttons take none (K272,
    ///   K330), as a tool bar's buttons state by
    ///   [`ToolbarWidget::button_focus`](crate::ToolbarWidget::button_focus).
    /// * **An expander's header** (KDE's `KCollapsibleGroupBox`, K928) acts
    ///   at the press, not the release: a press of any button on its title
    ///   row, the row's empty part too, opens or closes it and gives no
    ///   focus, and Space, Return and the keypad's Enter open or close it at
    ///   the key's press, nothing at its release; the arrows, Plus, Minus,
    ///   Asterisk and Escape do nothing. It takes the focus by Tab alone,
    ///   after the widget before it, its children after it while it is open.
    ///   From right to left the same, the title at the right. Closed, its
    ///   children leave the Tab order, Tab going from the header to the
    ///   widget after the expander and Shift+Tab back, and they come back
    ///   to it when it opens again (K1177, probe Q63, light: the children
    ///   kept visible and enabled at no height, their focus taken away).
    /// * **Space held, then interrupted** (K973): Escape, a Tab away, the
    ///   window made inactive, or a press on another control while Space
    ///   holds a push button or a check box down lets it go without acting:
    ///   it comes up at once, with no click and no toggle, and the later
    ///   release of Space does nothing. Tab moves the focus on, the press
    ///   gives the other control the focus.
    ///
    /// Not measured: the interruption under Plasma's own window manager (the
    /// window made inactive by Qt alone, K973).
    QAbstractButton,
    /// GTK 4's buttons (`GtkButton`, `GtkCheckButton`, `GtkSwitch`,
    /// `GtkToggleButton`, `AdwToggleGroup`), as libadwaita 1.10 runs them
    /// (gnome-rows.md):
    ///
    /// * **The keys** (GN-89.26): Space and Return act at the key's press on
    ///   a button, a check box, a switch and a toggle, and the release does
    ///   nothing; on the chosen radio button or toggle of a group they do
    ///   nothing. In a group of radio buttons the arrows move the focus and
    ///   choose; in a group of toggles Right and Left move the focus alone.
    /// * **The pointer** (GN-89.25): the control changes at the primary
    ///   button's release over it, however long it was held; let go outside,
    ///   nothing changes, and dragged off and back it does. The other buttons
    ///   do nothing. The press gives the focus to a button, a check box, a
    ///   radio button and a toggle; a switch takes none.
    /// * **A switch is dragged too** (GN-89.25): let go on its other half it
    ///   changes, back where it was pressed it stays.
    ///
    /// Not measured: a held key's repeats, touch, an expander's header.
    GtkButton,
    /// WinUI 3's buttons (`Button`, `ToggleButton`, `CheckBox`,
    /// `RadioButton`, `ToggleSwitch`, `RadioButtons`), as WinUI 2.7.2 runs
    /// them (windows.md E144, from its source; the rings
    /// measured/windows-rows.md W-51):
    ///
    /// * **The keys**: Space presses the control at the key's press, drawn
    ///   pressed, a repeat of the held key no further press, and acts at the
    ///   key's release; another key pressed between the two drops it, with no
    ///   action, and so does the loss of the focus. Enter does the same on a
    ///   push button and a toggle button and
    ///   nothing on a check box, a radio button or a switch. A switch acts at
    ///   Space's release too, but the key does not draw it pressed. On a check
    ///   box of two states the keypad's `+` checks and its `-` unchecks, each
    ///   at the key's press.
    /// * **The pointer**: a left press gives the control the focus, whose ring
    ///   does not show, and acts at the release over the control.
    /// * **A group of radio buttons** (`RadioButtons`) is one Tab stop, at the
    ///   chosen one. Down and Up move the focus to the next and the previous
    ///   button, Right and Left to the one that lies there, none in a single
    ///   column, and choose it; with Ctrl they move the focus alone. At either
    ///   end they do not go round.
    /// * **Radio buttons by themselves** (`RadioButton`s of one `GroupName` or
    ///   one parent, outside such a group): the four arrows move the focus
    ///   among them, round the ends, and choose nothing.
    WinUiButton,
    /// AppKit's buttons (`NSButton`, its check boxes and radio buttons,
    /// `NSSwitch`, `NSSegmentedControl`), on macOS 15 and 26
    /// (measured/macos-rows.md):
    ///
    /// * **The pointer** (F2F-2.1): a press gives the control no focus, with
    ///   Full Keyboard Access on or off.
    /// * **Tab** (F2F-1.1, F2F-1.2) reaches the control as
    ///   [`takes_tab`](ButtonWidget::takes_tab) says.
    /// * **Space** (MAC-63.17, on macOS 26) acts at the key's press, and the
    ///   control is drawn held for 110 to 150 ms whenever the key goes up; on
    ///   the chosen radio button it does nothing, and in a segmented control,
    ///   where Left and Right move the focus alone, it chooses the focused
    ///   segment. **Return** does nothing.
    ///
    /// Not measured, and so left to the toolkit's own under this rule: the
    /// arrows among radio buttons.
    NsButton,
}

/// A push button.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ButtonWidget {
    /// Native or synthesized.
    pub origin: WidgetOrigin,
    /// The space between the icon and the label, in logical pixels.
    pub icon_text_gap: f32,
    /// The distance from the body's edge to the icon's box where the icon
    /// leads the label or stands alone, counted as the body's padding is, in
    /// logical pixels: at the leading side, and at both sides where the icon
    /// stands alone; the body's own padding stays at every other side.
    /// `None` where no source states it (the icon stands at the padding).
    pub icon_inset: Option<f32>,
    /// The opacity of the disabled button; `None` where no source states it.
    /// A part for which the theme states a disabled colour of its own, other
    /// than the enabled one, is drawn in that colour as stated and not faded
    /// again; the opacity fades every other part, those drawn as one group.
    pub disabled_opacity: Option<f32>,
    /// Whether the label's box, all its lines together, is rounded up to an
    /// even number of logical pixels in height and in width; beside an icon
    /// the larger of the rounded box and the icon counts. `None` where no
    /// source states it: the box is as large as its lines.
    ///
    /// The lines' height before it is rounded is the label's `line_height` for
    /// each line and its [`line_gap`](crate::TextStyle::line_gap) between two.
    pub even_label_box: Option<bool>,
    /// How every button-like widget answers the keyboard and the pointer:
    /// which keys press it, when it acts, its look while a key holds it and
    /// whether a press gives it the focus; `None` where no source states it
    /// (the toolkit's own). A connector runs the stated model on each
    /// button-like widget whatever its look. Where it is `None` the
    /// connector leaves the keys and presses to its toolkit's own widget
    /// (egui clicks a focused widget at the press of Space or Enter,
    /// `Context::get_response`; gpui's elements click at the release of
    /// Enter or Space, gpui-base's `Checkbox`, `Radio`, `Switch` and
    /// `Toggle` act on both keys; iced's `button`, `checkbox`, `radio` and
    /// `toggler` answer the left button alone and no key), and a widget its
    /// toolkit lacks (iced's segmented control and expander) keeps a press
    /// choosing it, the application's callbacks and the toolkit's focus
    /// traversal, and binds no platform key.
    pub interaction: Option<ButtonInteraction>,
    /// Whether Tab reaches the controls [`interaction`](Self::interaction)
    /// speaks of, the slider and the drop-down that is no text field; `None`
    /// where no source states it: it does. Whether a press gives one of them
    /// the focus is its interaction's. A tool bar's buttons have a rule of
    /// their own, [`ToolbarWidget::button_focus`](crate::ToolbarWidget::button_focus).
    pub takes_tab: Option<bool>,
    pub(crate) body: PartRules<ButtonMatcher>,
    pub(crate) label: TextRules<ButtonMatcher>,
    pub(crate) icon: IconRules<ButtonMatcher>,
}

/// The parts of a button for one query.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ButtonParts {
    /// The button's body.
    pub body: PartStyle,
    /// Its label.
    pub label: TextStyle,
    /// Its icon.
    pub icon: IconStyle,
}

impl ButtonWidget {
    /// A button of these rule sets and metrics.
    pub(crate) fn new(
        origin: WidgetOrigin,
        body: PartRules<ButtonMatcher>,
        label: TextRules<ButtonMatcher>,
        icon: IconRules<ButtonMatcher>,
        icon_text_gap: f32,
        disabled_opacity: Option<f32>,
    ) -> Self {
        Self {
            origin,
            icon_text_gap,
            icon_inset: None,
            disabled_opacity,
            even_label_box: None,
            interaction: None,
            takes_tab: None,
            body,
            label,
            icon,
        }
    }

    /// Whether the button is the platform's own control.
    #[must_use]
    pub fn is_native(&self) -> bool {
        self.origin == WidgetOrigin::Native
    }

    /// The body's style for `query`.
    ///
    /// Its `min_size[0]`, the least width, holds only where the button shows
    /// text: a button that shows its icon alone takes no least width, and is
    /// as wide as its icon, the padding and the lines; its least height holds.
    #[must_use]
    pub fn body(&self, query: impl Into<ButtonQuery>) -> PartStyle {
        self.body.eval(&query.into())
    }

    /// The label's style for `query`.
    #[must_use]
    pub fn label(&self, query: impl Into<ButtonQuery>) -> TextStyle {
        self.label.eval(&query.into())
    }

    /// The icon's style for `query`.
    #[must_use]
    pub fn icon(&self, query: impl Into<ButtonQuery>) -> IconStyle {
        self.icon.eval(&query.into())
    }

    /// Every part's style for `query`.
    #[must_use]
    pub fn parts(&self, query: impl Into<ButtonQuery>) -> ButtonParts {
        let query = query.into();
        ButtonParts {
            body: self.body.eval(&query),
            label: self.label.eval(&query),
            icon: self.icon.eval(&query),
        }
    }
}

// ---------------------------------------------------------------------------
// checkbox
// ---------------------------------------------------------------------------

/// How a check box's check mark comes as the box is checked
/// ([`CheckboxWidget::check_reveal`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// no `Default`: the type stands only in `Option` fields, where a default would be an invented value
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum MarkReveal {
    /// Breeze's, under Qt (kde-more.md K178, light, scale 1, and its second
    /// run, light and dark, scales 1 and 2; K318, light and dark, scales 1
    /// and 2; K52): from
    /// unchecked to checked the mark is drawn along its lines from its first
    /// end at the fade's progress and fades in with the fill at the same
    /// time, the drawn part ahead of the opacity (coverage over the settled
    /// mark's 0.10 on the left arm at 32 ms, 0.50 on the whole mark at 67
    /// ms, 1.00 from 117 ms by `setCheckState` and 132 ms by Space); from
    /// partly checked to checked the mark is there at once, whole; from
    /// unchecked to partly checked the partial mark shows only at the end.
    /// Checked and partly checked change into each other at once, nothing
    /// fading (measured from partly checked to checked, K178; the other way
    /// is K178's reading of the same branch, not measured). While the fill
    /// fades in or out the box's line stays the unchecked one, its inner
    /// half tinted as [`indicator_passes`](crate::indicator_passes) lays it
    /// (K208). How the fill's fade runs is the indicator's fade's
    /// ([`FadeDrawn`](crate::FadeDrawn) says which way).
    ///
    /// Where
    /// [`check_reveal_transition`](CheckboxWidget::check_reveal_transition)
    /// is stated, WinUI's (windows.md E146), the mark is drawn along its
    /// lines by that, at its whole opacity from the first moment, and the
    /// partial mark is there at once; the box changes by its own transitions.
    DrawnAlong,
}

/// A check box.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CheckboxWidget {
    /// Native or synthesized.
    pub origin: WidgetOrigin,
    /// The space between the indicator and the label, in logical pixels.
    pub label_gap: f32,
    /// The opacity of the disabled check box; `None` where no source states
    /// it. A part for which the theme states a disabled colour of its own,
    /// other than the enabled one, is drawn in that colour as stated and not
    /// faded again; the opacity fades every other part, those drawn as one
    /// group.
    pub disabled_opacity: Option<f32>,
    /// The alpha at which the platform lays the checked line's colour over
    /// the unchecked fill to make the checked fill, where it paints the
    /// checked state as that layer with the line stroked again over it;
    /// `None` where no source states it. State it only where that layer over
    /// the unchecked fill gives the stated checked fill. Read by
    /// [`indicator_passes`](crate::indicator_passes).
    pub checked_fill_alpha: Option<f32>,
    /// `Some(true)` where the platform strokes the hover line over the
    /// indicator's line instead of recolouring the line; `None` where no
    /// source states it, read as `Some(false)`: the line is recoloured. Read
    /// by [`indicator_passes`](crate::indicator_passes).
    pub hover_line_over: Option<bool>,
    /// How the check mark comes as the box is checked. A connector draws the
    /// mark by the stated rule whatever the mark's shape and the indicator's
    /// fade. `None` where nothing is revealed: beside an indicator whose
    /// [`transition`](PartStyle::transition) is stated the mark is whole in
    /// its first frame and gone at once, however long the box behind it
    /// fades; where that is unstated too, the mark comes as the toolkit's own.
    pub check_reveal: Option<MarkReveal>,
    /// How long [`check_reveal`](Self::check_reveal) draws the mark, from
    /// unchecked to checked alone, apart from the indicator's fade; the mark
    /// goes with the fill. Read only where `check_reveal` is stated; `None`
    /// where no source states it: the mark is drawn by the indicator's fade.
    pub check_reveal_transition: Option<Transition>,
    pub(crate) indicator: PartRules,
    pub(crate) checkmark: IconRules,
    pub(crate) label: TextRules,
    pub(crate) container: PartRules,
}

/// The parts of a check box for one query.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CheckboxParts {
    /// The box.
    pub indicator: PartStyle,
    /// The check mark.
    pub checkmark: IconStyle,
    /// The label.
    pub label: TextStyle,
    /// The box of the whole control: its indicator and label stand inside
    /// its padding; it is as high as the taller of the indicator and the
    /// label's line plus the padding above and below, and at least
    /// `min_size`.
    pub container: PartStyle,
}

impl CheckboxWidget {
    /// A check box of these rule sets and metrics, its
    /// [`checked_fill_alpha`](Self::checked_fill_alpha),
    /// [`hover_line_over`](Self::hover_line_over) and
    /// [`check_reveal`](Self::check_reveal) unstated.
    pub(crate) fn new(
        origin: WidgetOrigin,
        indicator: PartRules,
        checkmark: IconRules,
        label: TextRules,
        container: PartRules,
        label_gap: f32,
        disabled_opacity: Option<f32>,
    ) -> Self {
        Self {
            origin,
            label_gap,
            disabled_opacity,
            checked_fill_alpha: None,
            hover_line_over: None,
            check_reveal: None,
            check_reveal_transition: None,
            indicator,
            checkmark,
            label,
            container,
        }
    }

    /// Whether the check box is the platform's own control.
    #[must_use]
    pub fn is_native(&self) -> bool {
        self.origin == WidgetOrigin::Native
    }

    /// The box's style for `query`.
    #[must_use]
    pub fn indicator(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.indicator.eval(&query.into())
    }

    /// The check mark's style for `query`.
    #[must_use]
    pub fn checkmark(&self, query: impl Into<StyleQuery>) -> IconStyle {
        self.checkmark.eval(&query.into())
    }

    /// The label's style for `query`.
    #[must_use]
    pub fn label(&self, query: impl Into<StyleQuery>) -> TextStyle {
        self.label.eval(&query.into())
    }

    /// The style of the box of the whole control for `query`. A
    /// [`Ring`](crate::FocusKind::Ring) in its `focus` lies round this box,
    /// the box and the label together; one on the
    /// [`indicator`](Self::indicator) round the box alone.
    #[must_use]
    pub fn container(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.container.eval(&query.into())
    }

    /// Every part's style for `query`.
    #[must_use]
    pub fn parts(&self, query: impl Into<StyleQuery>) -> CheckboxParts {
        let query = query.into();
        CheckboxParts {
            indicator: self.indicator.eval(&query),
            checkmark: self.checkmark.eval(&query),
            label: self.label.eval(&query),
            container: self.container.eval(&query),
        }
    }
}

// ---------------------------------------------------------------------------
// radio
// ---------------------------------------------------------------------------

/// How a radio button's dot comes and goes as the button is checked and
/// unchecked ([`RadioWidget::dot_reveal`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// no `Default`: the type stands only in `Option` fields, where a default would be an invented value
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum DotReveal {
    /// Breeze's, under Qt (kde-more.md K179, light and dark, scales 1 and 2;
    /// K53): both ways the dot grows and fades in, or shrinks and fades out,
    /// together, drawn at `c` of its settled radius and at opacity `c`, `c`
    /// the indicator's fade's progress, the fill fading with it; the
    /// circle's line leaves the checked colour in the first frame when the
    /// button is unchecked and takes it with the last step when it is
    /// checked. How the fade runs is the indicator's fade's.
    BreezeGrow,
}

/// A radio button.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct RadioWidget {
    /// Native or synthesized.
    pub origin: WidgetOrigin,
    /// The space between the indicator and the label, in logical pixels.
    pub label_gap: f32,
    /// The opacity of the disabled radio button; `None` where no source
    /// states it. A part for which the theme states a disabled colour of its
    /// own, other than the enabled one, is drawn in that colour as stated and
    /// not faded again; the opacity fades every other part, those drawn as
    /// one group.
    pub disabled_opacity: Option<f32>,
    /// The alpha at which the platform lays the checked line's colour over
    /// the unchecked fill to make the checked fill, where it paints the
    /// checked state as that layer with the line stroked again over it;
    /// `None` where no source states it. State it only where that layer over
    /// the unchecked fill gives the stated checked fill. Read by
    /// [`indicator_passes`](crate::indicator_passes).
    pub checked_fill_alpha: Option<f32>,
    /// `Some(true)` where the platform strokes the hover line over the
    /// indicator's line instead of recolouring the line; `None` where no
    /// source states it, read as `Some(false)`: the line is recoloured. Read
    /// by [`indicator_passes`](crate::indicator_passes).
    pub hover_line_over: Option<bool>,
    /// How the dot comes and goes as the button is checked and unchecked. A
    /// connector draws the dot by the stated rule whatever the dot's look and
    /// the indicator's fade. `None` where nothing is revealed: a dot whose
    /// [`transition`](PartStyle::transition) takes no time is whole in its
    /// first frame and gone at once; where that is unstated too, the dot
    /// comes and goes as the toolkit's own.
    pub dot_reveal: Option<DotReveal>,
    pub(crate) indicator: PartRules,
    pub(crate) dot: PartRules,
    pub(crate) label: TextRules,
    pub(crate) container: PartRules,
}

/// The parts of a radio button for one query.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct RadioParts {
    /// The circle.
    pub indicator: PartStyle,
    /// The dot inside it.
    pub dot: PartStyle,
    /// The label.
    pub label: TextStyle,
    /// The box of the whole control: its indicator and label stand inside
    /// its padding; it is as high as the taller of the indicator and the
    /// label's line plus the padding above and below, and at least
    /// `min_size`.
    pub container: PartStyle,
}

impl RadioWidget {
    /// A radio button of these rule sets and metrics, its
    /// [`checked_fill_alpha`](Self::checked_fill_alpha) and
    /// [`hover_line_over`](Self::hover_line_over) unstated.
    pub(crate) fn new(
        origin: WidgetOrigin,
        indicator: PartRules,
        dot: PartRules,
        label: TextRules,
        container: PartRules,
        label_gap: f32,
        disabled_opacity: Option<f32>,
    ) -> Self {
        Self {
            origin,
            label_gap,
            disabled_opacity,
            checked_fill_alpha: None,
            hover_line_over: None,
            dot_reveal: None,
            indicator,
            dot,
            label,
            container,
        }
    }

    /// Whether the radio button is the platform's own control.
    #[must_use]
    pub fn is_native(&self) -> bool {
        self.origin == WidgetOrigin::Native
    }

    /// The circle's style for `query`.
    #[must_use]
    pub fn indicator(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.indicator.eval(&query.into())
    }

    /// The dot's style for `query`.
    #[must_use]
    pub fn dot(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.dot.eval(&query.into())
    }

    /// The label's style for `query`.
    #[must_use]
    pub fn label(&self, query: impl Into<StyleQuery>) -> TextStyle {
        self.label.eval(&query.into())
    }

    /// The style of the box of the whole control for `query`. A
    /// [`Ring`](crate::FocusKind::Ring) in its `focus` lies round this box,
    /// the circle and the label together; one on the
    /// [`indicator`](Self::indicator) round the circle alone.
    #[must_use]
    pub fn container(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.container.eval(&query.into())
    }

    /// Every part's style for `query`.
    #[must_use]
    pub fn parts(&self, query: impl Into<StyleQuery>) -> RadioParts {
        let query = query.into();
        RadioParts {
            indicator: self.indicator.eval(&query),
            dot: self.dot.eval(&query),
            label: self.label.eval(&query),
            container: self.container.eval(&query),
        }
    }
}

// ---------------------------------------------------------------------------
// scrollbar
// ---------------------------------------------------------------------------

/// How a scroll bar answers the pointer ([`ScrollbarWidget::interaction`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// no `Default`: the type stands only in `Option` fields, where a default would be an invented value
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum ScrollbarInteraction {
    /// Qt's `QScrollBar` in a view, as KDE runs it (Qt 6.12.1, Breeze
    /// 6.8.4):
    ///
    /// * **A press on the groove** moves the value to the press, the handle
    ///   jumping under the pointer, and holds the handle for dragging, so it
    ///   follows the pointer until the release; nothing steps or repeats
    ///   while it is held (kde-more.md K299, K345, K923). A left press with
    ///   Shift, Ctrl or Alt held, and a middle press, do the same as a plain
    ///   left press; a right press opens the bar's context menu, the value
    ///   unchanged (K923).
    /// * **The focus**: a press on the bar, on the groove or the handle,
    ///   gives its view the keyboard focus from the press, so the handle is
    ///   drawn as the focused view's (K212); a view that refuses a press's
    ///   focus keeps it where it was (K345).
    /// * **A held handle** keeps its hovered look until the release,
    ///   wherever the pointer is, and has no pressed look of its own; the
    ///   value stays where the drag put it when the pointer leaves the bar
    ///   sideways (K206, K922). At a release off the bar it fades at once to
    ///   the look without the pointer (K238): the focused view's, as the
    ///   press gave the view the focus (K212, K922).
    /// * **The wheel** (K77, K823): a notch scrolls three lines, 20 logical
    ///   pixels each in a scroll area (60), three rows in a list or a table,
    ///   at most one page, one page with Ctrl or Shift, at once, with no
    ///   gliding. As in [`SliderInteraction`]'s doc, three is measured where
    ///   the system's wheel lines (`wheelScrollLines`) are 3, the only
    ///   setting run.
    ///
    /// Not measured, and so left to the toolkit's own under this rule: the
    /// context menu's entries.
    QScrollBar,
}

/// What shows a hidden scroll bar ([`ScrollbarWidget::reveal`]).
///
/// Under every variant a bar that is shown does not hide while the pointer is
/// on it, moving or not (WinUI, windows-rows.md W-99; GTK, whose bar fades as
/// soon as the pointer leaves it where its wait is over, gnome-rows.md
/// GN-84.19).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// no `Default`: the type stands only in `Option` fields, where a default would be an invented value
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum ScrollbarReveal {
    /// The view scrolls.
    Scroll,
    /// The view scrolls, or the pointer comes onto the bar's own strip, the
    /// groove of the hidden bar; a move elsewhere in the view shows nothing.
    ScrollOrBar,
    /// The view scrolls, or the pointer moves within it, the bar's strip
    /// included.
    ScrollOrPointer,
}

/// A scroll bar. The groove's thickness is exact: `track.min_size` equals
/// `max_size` across the bar's axis; the thumb's likewise on `thumb`.
///
/// The handle stands across the bar where its `margin` says: the distance
/// between it and the groove's side at the edge of the view, of the two sides
/// across the bar the one stated ([`PartStated`](crate::PartStated)): the
/// right one of an upright bar, the left one from right to left, and the
/// bottom one of a flat bar. Where neither is stated the handle is centred in
/// the groove.
///
/// The groove's own `margin` on that same side is the space between the
/// groove and the edge of its view; where it is unstated the groove stands at
/// the edge. What a bar takes of its view across is its groove's thickness
/// and that margin.
///
/// Where a view has both bars and each leaves the other its place, each one's
/// view ends where what the other takes begins, and the margin at its end
/// counts from there: WinUI's two grooves of 12, 1 from every edge, each end
/// 14 before the edge and leave a corner of 14 by 14 between them
/// (windows-rows.md W-158).
///
/// Along the bar the groove's own `margin` is the space between each end of
/// the groove and the end of its view: top and bottom of an upright bar, left
/// and right of a flat one. Where it is unstated the groove has the view's
/// whole length. The handle runs within the groove, whether the groove is
/// painted or not:
///
/// - The groove's `padding` at those two ends is the room in the groove that
///   the handle does not enter (WinUI's bar keeps its arrows' there,
///   windows-rows.md W-133). The groove's length less that padding is the
///   handle's run, from one end of which to the other it goes.
/// - The handle's length is the part of its run that the view is of the
///   content, and at least [`min_thumb_length`](Self::min_thumb_length).
/// - The handle's `margin` at those two ends is room of the handle's own that
///   is not drawn, and it counts in that length: what is drawn is the length
///   less the margin, and a press within the margin is one on the handle.
///
/// Where the padding or the margin is unstated there it is 0.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ScrollbarWidget {
    /// Native or synthesized.
    pub origin: WidgetOrigin,
    /// The thumb's least length along the bar, in logical pixels, its `margin`
    /// at the bar's ends counted in: what is drawn of it is that much shorter
    /// (WinUI's is 30 long and 24 of it drawn, windows-rows.md W-133).
    pub min_thumb_length: f32,
    /// Whether the bar overlays the content instead of taking layout space.
    pub overlay_mode: bool,
    /// The weight of the handle's line in a view without the focus, neither
    /// hovered nor pressed, against an opaque line it fades with, where the
    /// platform mixes the two colours premultiplied before it sets the
    /// line's alpha; `None` where no source states it. Read for one thing:
    /// while a fade of the handle's line runs, the share of that line in the
    /// mix ([`scrollbar_thumb_line_states`](crate::scrollbar_thumb_line_states)).
    pub idle_line_weight: Option<f32>,
    /// The width across the bar in which the groove's fill and line are
    /// painted, in logical pixels, centred in the groove's own width
    /// ([`track`](Self::track)'s `min_size`), which the handle and the
    /// pointer keep; one wider than the groove is cut to it. `None` where no
    /// source states it: the groove's whole width. GNOME's hovered overlay
    /// bar paints 8 of a groove 24 wide (gnome-rows.md GN-84.19).
    pub track_painted_width: Option<f32>,
    /// How the bar answers the pointer: a press on its groove, the focus a
    /// press gives and a held handle's look; `None` where no source states
    /// it (the toolkit's own). A connector runs the stated model whatever
    /// the bar's look, and where it is `None` leaves the presses to the
    /// toolkit's own bar, whatever that toolkit does (of the audited
    /// toolkits' bars, gpui-base's `Scrollbar` moves the handle's centre to
    /// a press on the groove with no hold and focuses nothing, and iced's
    /// `Scrollable` takes no focus; egui's was not recorded).
    pub interaction: Option<ScrollbarInteraction>,
    /// What shows a bar that hides while its view rests; each such event
    /// starts again the wait after which it hides
    /// ([`UiTimings::scrollbar_auto_hide_ms`](crate::UiTimings::scrollbar_auto_hide_ms)).
    /// `None` where no source states it (the toolkit's own). A bar that does
    /// not hide reads nothing of it.
    pub reveal: Option<ScrollbarReveal>,
    /// How a bar that hides comes: its opacity, the groove's and the handle's
    /// as one, from nothing to the whole as it is shown. An event while it
    /// goes turns it round from where it stands. `None` where no source
    /// states it: at once. A bar that does not hide reads nothing of it.
    pub reveal_transition: Option<Transition>,
    /// How a bar that hides goes, after
    /// [`UiTimings::scrollbar_auto_hide_ms`](crate::UiTimings::scrollbar_auto_hide_ms):
    /// the same opacity back to nothing. `None` where no source states it: at
    /// once. A bar that does not hide reads nothing of it.
    pub hide_transition: Option<Transition>,
    pub(crate) track: PartRules,
    pub(crate) thumb: PartRules,
}

/// The parts of a scroll bar for one query.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ScrollbarParts {
    /// The groove.
    pub track: PartStyle,
    /// The handle.
    pub thumb: PartStyle,
}

impl ScrollbarWidget {
    /// A scroll bar of these rule sets and metrics, its
    /// [`idle_line_weight`](Self::idle_line_weight) unstated.
    pub(crate) fn new(
        origin: WidgetOrigin,
        track: PartRules,
        thumb: PartRules,
        min_thumb_length: f32,
        overlay_mode: bool,
    ) -> Self {
        Self {
            origin,
            min_thumb_length,
            overlay_mode,
            idle_line_weight: None,
            track_painted_width: None,
            interaction: None,
            reveal: None,
            reveal_transition: None,
            hide_transition: None,
            track,
            thumb,
        }
    }

    /// Whether the scroll bar is the platform's own control.
    #[must_use]
    pub fn is_native(&self) -> bool {
        self.origin == WidgetOrigin::Native
    }

    /// The groove's style for `query`.
    #[must_use]
    pub fn track(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.track.eval(&query.into())
    }

    /// The handle's style for `query`.
    #[must_use]
    pub fn thumb(&self, query: impl Into<StyleQuery>) -> PartStyle {
        self.thumb.eval(&query.into())
    }

    /// Every part's style for `query`.
    #[must_use]
    pub fn parts(&self, query: impl Into<StyleQuery>) -> ScrollbarParts {
        let query = query.into();
        ScrollbarParts {
            track: self.track.eval(&query),
            thumb: self.thumb.eval(&query),
        }
    }
}

// ---------------------------------------------------------------------------
// list
// ---------------------------------------------------------------------------

/// The edge of a row: the one toward the view's top or the one toward its
/// bottom.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum RowEdge {
    /// The row's top edge, toward the row above it.
    Top,
    /// The row's bottom edge, toward the row below it.
    Bottom,
}

/// The colour of the device row that holds a selected alternate row's edge in
/// a table, at one display scale, one edge of the row and one share of that
/// device row the selected row covers, for a view with the focus and for one
/// without it (see [`ListWidget::selected_edge_fills`]).
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(deny_unknown_fields)
)]
pub struct SelectedEdgeFill {
    /// The display scale, device pixels per logical pixel, above 0.
    pub scale: f32,
    /// The selected row's edge the device row holds.
    pub edge: RowEdge,
    /// The share of the device row the selected row covers, at least 1/2
    /// and below 1, on the window's device grid: with `y` the edge's logical
    /// y from the window's top (where the row is drawn, after scrolling; not
    /// from the view's or the content's top) and `s` the scale, the edge
    /// lies at `s × y` device pixels, a bottom edge's cover is
    /// `fract(s × y)` and a top edge's `1 − fract(s × y)`; where
    /// `fract(s × y)` is 0 the edge cuts no device row (kde-more.md K747:
    /// one colour per cover with the view moved and scrolled by 0 to 9
    /// logical pixels).
    pub cover: f32,
    /// The device row's colour in a view that holds the focus.
    pub focused: Color,
    /// The device row's colour in a view without the focus
    /// ([`WidgetState::UNFOCUSED_VIEW`](crate::query::WidgetState::UNFOCUSED_VIEW)).
    pub unfocused: Color,
}

impl SelectedEdgeFill {
    /// The colours of that device row at `scale`, at the selected row's
    /// `edge` where the row covers `cover` of the device row, in a view with
    /// the focus and in one without it.
    #[must_use]
    pub fn new(scale: f32, edge: RowEdge, cover: f32, focused: Color, unfocused: Color) -> Self {
        Self {
            scale,
            edge,
            cover,
            focused,
            unfocused,
        }
    }
}

/// A share rounded to whole hundredths, as
/// [`ListWidget::selected_edge_fill`] matches a cover; `NaN` for `NaN`,
/// which matches none.
pub(crate) fn hundredths(share: f32) -> f32 {
    (share * 100.0).round()
}

/// How a list or table view answers the keyboard and the pointer
/// ([`ListWidget::interaction`]): one toolkit's whole model of the view's
/// current item, its keys and its pairing of presses.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// no `Default`: the type stands only in `Option` fields, where a default would be an invented value
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum ListInteraction {
    /// A Qt item view that selects one item (`QListWidget`, `QTableWidget`,
    /// and a `QListView` or `QTableView` over a model, which act the same,
    /// kde-more.md K279), as KDE runs it (Qt 6.12.1, Breeze 6.8.4):
    ///
    /// * **The current item and its keys**: the item the focus gives the
    ///   view, a press on no item, the chosen item, the keys that move the
    ///   current item and select it, disabled rows skipped, the page a
    ///   Page key moves, Space, Control turning a row's selection over, Tab
    ///   in a table, rows inserted or removed and a sort (K267, K271 to
    ///   K277, K285 to K298, K300 to K303, K348, K349, K354, K361 to K364,
    ///   K444, K466 to K469, K474).
    /// * **Pairing presses** at Qt's two levels: the platform makes the
    ///   second of two presses within the double-click interval and distance
    ///   a double click, and the view takes one whose second press falls on
    ///   another row as a press there, and one on a disabled row as nothing
    ///   (K549, K550); a third press is never a double click (K537), and
    ///   further pairs as K500 to K502, K504 to K508 and K538 to K554 read.
    /// * **A row taller than the view** reached by Ctrl+End is shown at its
    ///   top in the first frame after the key (K569).
    /// * **Measured besides by probe Q35**: a removed current row with only
    ///   disabled rows after it hands the current item and the selection to
    ///   the nearest enabled row before it, selected or not before (K777);
    ///   the wait before a part-shown row is scrolled whole runs one
    ///   double-click interval from the press at 200, 400 and 1000 ms, a key
    ///   pressed in it, held past its end or not, ending it at its press,
    ///   and a Shift held from before the press not (K780, K781); of the
    ///   scrolls in that wait only the view's own ends it, by its scroll
    ///   bar's smallest step or a wheel step that moves it, either axis,
    ///   while a scroll of an area round the view does not, nor a wheel
    ///   step that moves nothing (kde-more.md K1065, probe Q47, at scale 1;
    ///   above 1 not read); in a list Left and Right, with Control or not, change nothing and go on to
    ///   the window, in a table they move the current cell's column first
    ///   (K790); a row whose items are made disabled loses its selection,
    ///   and a disabled view keeps its selection (K773) and is not scrolled
    ///   by the wheel, which goes on to what scrolls round it (K776).
    /// * **In a Kirigami dialog's content** the view's place in the Tab
    ///   order and Return accepting nothing are the dialog's
    ///   ([`DialogInteraction::KirigamiDialog`], K1099, K1100, K1104); a
    ///   table keeps Tab by this variant (K271 (5)) and the dialog does not
    ///   take it back; the view's other keys stay this variant's. Qt Quick's own
    ///   views, measured there, act otherwise, and this variant does not
    ///   state them: a `TableView` selects no cell and opens the current
    ///   cell's editor on Return, and the style's list delegates take no
    ///   focus (K1099 to K1103).
    /// * **Several selected rows** (kde-more.md K1172, K1173, probe Q63, a
    ///   list, a table and a tree selecting rows, `ExtendedSelection`):
    ///   * *The look*: each selected row is drawn as a lone selected row,
    ///     adjacent ones never joined: a list's highlight per row with its
    ///     margin, so two rows of the view's ground lie between two adjacent
    ///     selected rows, all four corners of each round; a table's fill
    ///     over each cell whole, the grid line kept between the rows, the
    ///     selected rows' vertical header sections tinted. K267's rectangle
    ///     on the current item is drawn on an unselected current row as with
    ///     nothing selected, and on a selected one not at all.
    ///   * *The keys*: Shift+Down and Shift+Up extend and shrink the
    ///     selection from the anchor (the row last clicked or moved to
    ///     without Shift), the selection always the range from the anchor to
    ///     the current row; Shift+Page Down and Shift+Page Up the same by a
    ///     page; Shift+Home and Shift+End to the first and the last row in a
    ///     list, to the first and the last column of the current row in a
    ///     table (the selection kept); Ctrl+Shift+Home and Ctrl+Shift+End
    ///     move the current item to the first and the last cell without
    ///     extending; Shift+Left and Shift+Right move a table's current
    ///     column and keep the selection, and do nothing in a list. Ctrl+A
    ///     selects every row and keeps the current item and the anchor; a
    ///     plain move then selects its row alone. After a Ctrl+click the
    ///     earlier rows stay selected and the range runs from the clicked
    ///     row; after Ctrl+arrows Shift+Down drops the earlier selection and
    ///     selects from the current row; Shift+click selects the range from
    ///     the anchor.
    /// * **An editable view** (K1174, probe Q63, light): Ctrl+Space turns
    ///   the current row's selection over (K281) in every view; a table
    ///   whose cells also start their editor on any key (`AnyKeyPressed`,
    ///   among the edit triggers Qt gives a `QTableView` by default, read
    ///   as double click, the edit key and any key) opens the current
    ///   cell's editor on it too, the editor taking the focus, and a second
    ///   Ctrl+Space selects the row again with the editor kept. A list or a
    ///   tree (Qt's default triggers double click and the edit key alone),
    ///   and a table with no edit trigger (`NoEditTriggers`), only turn the
    ///   selection over. A connector whose table edits its cells on any key
    ///   follows this; one whose table edits nothing has only the turn. Not
    ///   measured: a table editing on double click and the edit key alone,
    ///   and Space with other modifiers.
    /// * **A table that selects columns** (K1182, K1183, probe Q65) acts as
    ///   one that selects rows with rows and columns traded: its keys from
    ///   the Tab in and from a click as K274 reads them, a Control move
    ///   inside the current column deselecting it and one to another column
    ///   selecting that alone where one column is selected at a time (K277),
    ///   Ctrl+Home and Ctrl+End keeping the selection where several may be
    ///   selected (K256), a click on a horizontal header
    ///   section making row 0's cell current and selecting the column, one
    ///   on a vertical section giving the focus alone (with a current cell,
    ///   nothing); the selected column's horizontal section and every
    ///   vertical section in view tinted while a column is selected.
    /// * **A table that selects nothing** (K1184): no cell is ever selected
    ///   or filled and no header section tinted; K267's rectangle stands on
    ///   the current cell whenever the view has the focus; the current cell
    ///   moves by the keys as in the other tables, and a click on either
    ///   header's section makes that row's or column's first cell current.
    /// * **The context-menu keys** (K1185, probe Q65, a table selecting rows
    ///   on X11; K1218 to K1221, probe Q72, a list and a tree, both
    ///   directions): Shift+F10 opens no context menu (the key goes on to the
    ///   window); the Menu key opens one at its press, reason Keyboard,
    ///   whatever the pointer's place, at the centre of the current index's
    ///   rectangle, x + (w − 1) / 2 and y + (h − 1) / 2 rounded down: a
    ///   table's current cell, a list's current row, a tree's current cell
    ///   (its column's, after the indentation), not its row; the same point
    ///   a right click there gives; where the current item is scrolled out
    ///   of view, still its centre, outside the view, which does not scroll.
    ///   With no current index, at (w / 2, (h − 1) / 2) of the view, rounded
    ///   down, in both directions (K1220); after that menu closes the first
    ///   row is current, nothing selected. The menu's place from that point
    ///   is [`PopupPlacement::GlobalRounded`](crate::PopupPlacement::GlobalRounded)'s,
    ///   right to left as K1186 reads it (K1223). A view asking for its menu
    ///   by a signal in Qt's way gets the Menu key's point in the view's own
    ///   coordinates and a right click's in its content area's (K1222).
    /// * **A right click** (K300, a table; K1224, probe Q72, a list and a
    ///   tree): the right press makes the row under it current and selects
    ///   it alone before the context menu opens (in a tree the cell
    ///   clicked current, its row selected); with `ExtendedSelection` (a
    ///   list, a tree), a right click on a selected row makes it current and
    ///   keeps the selection, one on an unselected row selects it alone; on
    ///   the current row nothing changes; a row-selecting table the same
    ///   (K1270).
    /// * **The selection by mode** (kde-more.md K1258 to K1279, probes Q77
    ///   and Q78, a `QTableWidget` and a `QListWidget`, dark, scale 1, both
    ///   directions; right to left Left and Right, with Control too, trade
    ///   places, Tab, Ctrl+Tab, Home and End do not, and nothing else
    ///   differs but the Shift anchor with no current item and the vertical
    ///   header below):
    ///   * *Space* on the current row (K1260, K1273): `ExtendedSelection`
    ///     adds it and keeps it on a second Space, a selected one with other
    ///     rows unchanged; Ctrl+Space turns the current row alone over;
    ///     `MultiSelection` turns it alone over on both; `ContiguousSelection`
    ///     selects it alone on both, dropping the others; `SingleSelection`
    ///     with several rows selected (by code alone) selects it alone on
    ///     Space, dropping the others, while Ctrl+Space deselects it and
    ///     keeps the others, and a second Ctrl+Space, or Space after it,
    ///     selects it alone, dropping them. The current row never moves; a
    ///     table selecting columns the same with columns.
    ///   * *A table selecting columns* (K1258) follows the same rules with
    ///     columns: `ExtendedSelection` extends by Shift+Left and Shift+Right
    ///     from the anchor column, Ctrl+arrows move the current cell alone,
    ///     Space adds the current column and keeps it, Ctrl+Space turns it
    ///     over (after Ctrl+A too: every other column kept);
    ///     `MultiSelection` moves the current cell alone by Shift or Control
    ///     arrows and turns the current column over by Space and Ctrl+Space;
    ///     `ContiguousSelection` extends as `ExtendedSelection`, selects the
    ///     new column alone by Ctrl+Left and Ctrl+Right, and selects the
    ///     current column alone by Space and Ctrl+Space, never turning it
    ///     over. Ctrl+A selects every cell and never moves the current one.
    ///   * *Tab inside a table* (K1259) moves the current cell as Right does
    ///     and Shift+Tab as Left does, with that arrow's selection change
    ///     (none under `MultiSelection`), the focus kept; at a row's end Tab
    ///     wraps to the next row's first column and Shift+Tab at the first
    ///     column to the previous row's last, where the arrows stop; right to
    ///     left Tab still goes to the next column.
    ///   * *Ctrl+Tab and Ctrl+Shift+Tab inside a table* (K1274) move the
    ///     current cell as Tab and Shift+Tab do, wrapping at a row's end and
    ///     also round the table's ends ((11, 2) to (0, 0) and back), the
    ///     focus never leaving the table, with a Control move's selection
    ///     change: none under `ExtendedSelection` and `MultiSelection`; the
    ///     target's row, cell or column alone under `ContiguousSelection`,
    ///     and under `SingleSelection` in a table selecting cells or
    ///     columns; a row-selecting `SingleSelection` table turns the
    ///     current row over on a move inside it (K277) and selects another
    ///     row alone on a move to it.
    ///   * *The middle button* (K1261) acts as a plain left press under
    ///     `ExtendedSelection` and `ContiguousSelection` (a press inside a
    ///     selection keeps it, its release drops the other rows), and under
    ///     `MultiSelection` moves the current row alone. No context menu.
    ///   * *A right press with Shift or Control* (K1263) moves the current
    ///     row to the pressed one and keeps the selection exactly, in every
    ///     mode, the context menu following with the modifier; a plain right
    ///     press under `MultiSelection` the same. The row a plain right press
    ///     made current is the anchor of a following Shift+click or
    ///     Shift+Down, whose range replaces the selection under
    ///     `ExtendedSelection` and `ContiguousSelection`; under
    ///     `MultiSelection`, which has no Shift range, a Shift+click adds the
    ///     clicked row and Shift+Down moves the current row alone (K1267). In a table
    ///     selecting columns (K1276) every right press makes the pressed cell
    ///     current; a plain one keeps a selection it lands in and selects an
    ///     unselected column alone under `ExtendedSelection` and
    ///     `ContiguousSelection`, one with Shift or Control changes nothing,
    ///     `MultiSelection` changes nothing, and `SingleSelection` selects the
    ///     pressed column alone on every press, modifiers included.
    ///   * *Removing the current row* (K1262, K1278) under
    ///     `ExtendedSelection`, `MultiSelection` and `ContiguousSelection`
    ///     makes the row above current, its own selection kept (an
    ///     unselected row stays so), the other selected rows kept (the last
    ///     row's removal the same; under `ContiguousSelection` row 0's makes
    ///     the next row current); under `SingleSelection` the next row
    ///     becomes current and selected, the previous one for the last row
    ///     (K275, K277). Under `ExtendedSelection`, `MultiSelection` and
    ///     `ContiguousSelection` the current item's change is signalled first,
    ///     then the selection's, then the removal; under `SingleSelection`
    ///     the selection's change (the new row selected) first, then the
    ///     current item's, then an empty selection change, then the removal
    ///     (the last row's: the selection's, the current item's, the
    ///     removal) (K1262).
    ///   * *Ctrl+Shift+Home and Ctrl+Shift+End* (K1275) act as Ctrl+Home and
    ///     Ctrl+End in every mode: no range; under `ExtendedSelection` the
    ///     selection is kept and the anchor moves to the new current item,
    ///     while Shift+Home and Shift+End keep the anchor where it was.
    ///   * *A press on a column's resize handle* (K1277, K1279), with or
    ///     without a drag, changes neither the current item nor the
    ///     selection in any mode; in a table selecting columns or nothing,
    ///     without the focus and with no item current, it gives the focus and
    ///     leaves nothing current, the state Ctrl+A below starts from.
    ///   * *The Shift anchor* with nothing clicked (K1266) is the current
    ///     item, from the Tab in or set by code; with no current item a
    ///     Shift+click selects from the item at the viewport's top-left
    ///     corner as seen on screen, in both directions: right to left the
    ///     last column where the columns reach that corner, and nothing
    ///     where no column reaches it (columns narrower than the view), the
    ///     pressed cell then current alone.
    ///   * *Control and Shift with Up, Down and the page keys* under
    ///     `ExtendedSelection` (K1268): Control moves the current row and
    ///     keeps the selection, Ctrl+Page Up and Ctrl+Page Down by a page;
    ///     Shift selects from the anchor to there, rows selected by an
    ///     earlier Ctrl+click outside that range kept.
    ///   * *Ctrl+A with no current item* (K1269) selects every cell and
    ///     leaves nothing current; the next Down makes the first cell
    ///     current, selecting its row, cell or column alone except under
    ///     `MultiSelection`, which keeps everything.
    ///   * *A header press* (K1264, K1265), where the table takes that
    ///     header's presses (one selecting rows ignores the horizontal
    ///     header, one selecting columns the vertical one), makes the
    ///     section's first cell current, (0, column) or (row, 0), even a
    ///     disabled one, and selects the enabled cells of that column or
    ///     row; in a
    ///     column-selecting table Shift extends from the anchor column,
    ///     Control adds or removes a column under `ExtendedSelection`, gives
    ///     the range under `ContiguousSelection`, and every press turns the
    ///     column over under `MultiSelection`; the vertical header changes
    ///     nothing there, and a table selecting nothing takes a header press
    ///     with a modifier as a plain one. Right to left Qt 6.12.1 leaves
    ///     nothing current and nothing selected on a press on a
    ///     vertical-header section, and on `selectRow` by code (K1272); that
    ///     breaks `QTableView::selectRow`'s documented contract ("Selects the
    ///     given row in the table view if the current SelectionMode and
    ///     SelectionBehavior allows rows to be selected", doc.qt.io,
    ///     `QTableView`) in a table that selects rows, and holds right to
    ///     left alone, so it is a Qt defect: **a known deviation, not
    ///     copied**; the press acts as left to right, making (row, 0)
    ///     current and selecting the row where the table selects rows.
    /// * **A tree** that selects rows:
    ///   * *The keys* (K256): Right opens a closed folder and goes from an
    ///     open one to its first child, Left closes an open folder and goes
    ///     from any other child to its folder, both turned round where the
    ///     text runs right to left.
    ///   * *The arrow* (K1308): a press of the left or the right button in its
    ///     box opens or closes the folder at the press, with any key held
    ///     (K1304), and leaves the selection and the current row as they are
    ///     ([`TreeWidget::toggles_at_press`]). A double click there turns the
    ///     folder once, at its first press (K1311).
    ///   * *The text* (K1304): a click only selects, a double click opens or
    ///     closes the folder, with any key held.
    ///   * *A row without children* (K1311): a press where a folder has its
    ///     arrow is one on the row's text.
    ///
    /// Not measured: the look of several selected rows above
    /// scale 1 and their text colours; Control and Shift with Up, Down and
    /// the page keys under `ContiguousSelection` or `MultiSelection`, or in
    /// a table selecting columns; the
    /// context-menu keys on Wayland or above scale 1, with several rows
    /// selected, for an item partly in view, in a `QListView` in icon mode,
    /// a list of several columns or a tree without root decoration; a right
    /// click on the empty area or a header; the middle button with Shift or
    /// Control, or on the empty area under the rows (K1261); removing row 0
    /// while it is current under `ExtendedSelection` or `MultiSelection`;
    /// removing the current row in a scrolling view (K1262, K1278); the
    /// anchor after a right press with Shift or Control (K1263), and after
    /// any right press in a table selecting columns (K1276); Ctrl+Tab in a
    /// list (K1274) and in a table without Tab navigation; Ctrl+Shift+Home
    /// and Ctrl+Shift+End in a scrolling view or a table selecting columns
    /// (K1275); a double click on a resize handle; a header press with a modifier in a table
    /// selecting rows; Ctrl+A on a non-Latin key map (K1271: offscreen and
    /// on a spare X key code Ctrl with Cyrillic ef selects nothing, but the
    /// A key of a Russian layout was not set up); a column-selecting or
    /// empty-selecting table in light, unfocused or above scale 1.
    QtItemView,
    /// GTK 4's `GtkListBox` that selects one row, as libadwaita 1.10 runs it
    /// (gnome-rows.md GN-29, GN-89):
    ///
    /// * **The keys that select** (GN-29, GN-89.1, GN-89.3): Down and Up
    ///   select the next and the previous row, Home and End the first and the
    ///   last, Page Down and Page Up a row a page away, with Shift as
    ///   without; at an end nothing changes. Left, Right, Escape, a typed
    ///   letter, the Menu key and Shift+F10 do nothing (GN-89.6).
    /// * **The focus alone** (GN-89.2): each of them with Ctrl moves it and
    ///   leaves the selection.
    /// * **Space and Return** (GN-89.4, GN-89.5) select the focused row and
    ///   activate it; Ctrl+Space turns it over, the selected row too.
    /// * **Tab** (GN-89.7) goes to the next row and selects it, Shift+Tab to
    ///   the one before; Ctrl+Tab leaves the list. Into the list it goes to
    ///   the selected row, with none to the first, which is then selected.
    /// * **A click** (GN-89.8, GN-89.9) selects its row and takes the focus at
    ///   the release; while the button is held the row selected before stays
    ///   so, and a press let go on another row, or dragged off and back,
    ///   selects nothing. The other buttons select nothing and move no focus.
    ///
    /// A list that selects several rows, a table and a tree act as
    /// `GtkListView` and `GtkColumnView`:
    ///
    /// * **A click** (GN-89.8) takes the focus at the press and selects at the
    ///   release, where several can be selected the row alone, with Ctrl
    ///   turning it over, with Shift the range from the anchor in place of the
    ///   rest, with both that range beside it.
    /// * **The keys** (GN-89.3 to GN-89.7): Shift selects the range from the
    ///   anchor, Space turns the focused row over, or selects it where one
    ///   can be selected, Return activates it and leaves the selection, Ctrl+A
    ///   selects all and Ctrl+Shift+A none, and Tab moves the focus alone.
    /// * **A tree** (GN-89.11, GN-89.12): plus, asterisk and Shift+Right open
    ///   the row, minus and Shift+Left close it, Ctrl+Space turns it over;
    ///   plain Left and Right do nothing, and right to left Shift+Left opens.
    ///   Its arrow acts at the release and leaves the selection.
    ///
    /// Two things a connector does not take over (GN-89.9, GN-89.10): GTK's
    /// list box selects a disabled row that the keys reach, which a connector
    /// passes over, and forgets a press held longer than the system's
    /// double-click time, which the model does not hold.
    ///
    /// Not measured: the letters of a list with a search, a tree's keys on a
    /// `GtkColumnView`'s focused arrow.
    GtkListBox,
    /// AppKit's `NSTableView` and `NSOutlineView`, on macOS 15 and 26
    /// (macos-rows.md; what MAC-62, MAC-63 and MAC-64 read, on 26 alone):
    ///
    /// * **The keys** (F2I-3.1, F2I-3.2, MAC-63.19): Down and Up select the
    ///   next and the previous row and stay at the last and the first; with
    ///   nothing selected Down takes the first row and Up the last. Option
    ///   with Down or Up selects the last and the first row. Home, End, Page
    ///   Up and Page Down scroll and leave the selection, a page being the
    ///   visible height less 10. Space, Return and Escape do nothing, nor in
    ///   a table Left and Right.
    /// * **Typed letters** (F2I-3.3) select the first row that begins with
    ///   them, letters typed one soon after the other together; a pause of
    ///   about 1.25 s ends the word (MAC-62.4, MAC-63.21).
    /// * **Several selected rows** (F2I-3.4): Shift+click selects the range
    ///   from the row clicked before, and Shift with Down or Up extends it
    ///   and goes back over it (MAC-63.19); Command+click turns its row over,
    ///   and so does a second one (MAC-62.3).
    /// * **The pointer** (MAC-63.20): a press selects the row and takes the
    ///   focus; on one of several selected rows it drops the others about
    ///   0.55 s after the release. Dragged over the rows it selects the
    ///   range. The secondary button selects nothing.
    /// * **A header's press** (MAC-63.16), where columns can be selected,
    ///   selects the column and drops the selected rows; where they cannot,
    ///   the rows stay.
    /// * **A row shown in part** that is clicked is selected, and scrolled
    ///   whole 0.45 to 0.65 s later (MAC-48.1), on 26 at the release, in one
    ///   jump (MAC-64.9).
    /// * **A tree** (F2I-4.1, MAC-63.19): Right expands the selected row;
    ///   Left goes from a child to its parent and collapses an expanded row;
    ///   with Option either acts on every level below too, as Option+click on
    ///   the arrow does (MAC-63.14).
    ///
    /// Not measured: Command+A in a program with a main menu (F2I-3.5).
    NsTableView,
    /// WinUI 3's `ListView`, as the source of WinUI 2.7.2 has it
    /// (windows.md); by default it selects one row, the selection following
    /// the focus (E35):
    ///
    /// * **The keys that select** (E36): Down and Up focus and select the
    ///   next and the previous row, Home and End the first and the last
    ///   enabled one, disabled rows skipped. At an end nothing is chosen and
    ///   nothing wraps: the key scrolls what is left of the view and goes on
    ///   to the parent. Left and Right do nothing in one column and go on.
    /// * **Page Down and Page Up** (E37) go to the last and the first row
    ///   wholly shown; where the focus is there or past it, the view scrolls
    ///   by a page and the last or the first row then wholly shown is taken,
    ///   at least one row on. They select as Down does.
    /// * **The focus alone** (E36): with Ctrl these keys move it and leave
    ///   the selection.
    /// * **Shift** (E109) changes nothing where one row is selected at a
    ///   time: with a key that moves, with Ctrl and such a key, with Enter,
    ///   Space or a click it is as without it.
    /// * **Enter and Space** (E38) select the focused row at the press and
    ///   change nothing on a selected one; Ctrl+Space turns its selection
    ///   over, the one selected row's too. Alt+Space is the window's.
    /// * **Typed letters** do nothing (E39).
    /// * **A click** (E40) focuses and selects its row at the release; the
    ///   press shows the pressed look alone. Ctrl and a click turn the row's
    ///   selection over. The right button focuses the row and selects
    ///   nothing. The list makes no double click: a second click is one more
    ///   click.
    /// * **Tab** (E41): the list is one stop. Tab into it focuses the
    ///   selected row, and where none is, selects nothing; the next Tab
    ///   leaves it. With none selected (E107) Tab and Shift+Tab alike focus
    ///   the row that had the focus last, or, where none had it, the first
    ///   row that can take it, a disabled one passed. A header that can take
    ///   the focus comes before the rows, with Shift a footer. A list that
    ///   keeps its last row in view starts at that one.
    /// * **A row shown in part** is scrolled whole at once when the release
    ///   focuses it, and when a key does (E35, E42).
    /// * **Several selected rows** (E43), in the two modes WinUI has for
    ///   them. Extended: a click or a key that moves selects its row alone;
    ///   with Shift, the range from the anchor, the rest cleared, or kept
    ///   where Ctrl is held too; Ctrl with a click or Space turns one row
    ///   over. Multiple: a key that moves moves the focus alone, a click or
    ///   Space turns the row over, Shift selects the range and clears
    ///   nothing. In both Ctrl+A selects every row, or none where every row
    ///   is selected already; where one row is selected at a time it does
    ///   nothing.
    /// * **The context menu** (E44): Shift+F10 opens the focused row's at
    ///   the key's press, the Menu key at its release; a touch held for 500
    ///   ms opens it too.
    ///
    /// * **A tree** (E153): Right opens a closed folder and goes from an open
    ///   one to its first child, Left closes an open folder and goes from any
    ///   other row to its folder, both turned round where the text runs right
    ///   to left. A press of any button on the arrow opens or closes the
    ///   folder and leaves the selection as it is
    ///   ([`TreeWidget::toggles_at_press`]).
    ///
    /// WinUI has no table with columns (E102), so what a table adds to a list
    /// is not stated.
    WinUiListView,
}

/// A list or table view. A row's and a header's least heights are
/// `row.min_size[1]` and `header.min_size[1]`.
///
/// `row` is the row's whole rectangle (an alternate row's stripe, the
/// height, the content's padding); `highlight` is the box that marks a
/// hovered or selected row, drawn over `row` inset by its `margin`, with its
/// `corners`. A `highlight` whose margin and corners are unstated covers the
/// row's rectangle (spec §5, "The list's `row` and `highlight`").
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ListWidget {
    /// Native or synthesized.
    pub origin: WidgetOrigin,
    /// The colour of a table's grid lines.
    pub grid_color: Color,
    /// Whether a table shows its grid lines; `None` where no source states
    /// it.
    pub grid_shown: Option<bool>,
    /// The width of a table's grid lines, in logical pixels; `None` where no
    /// source states it (the toolkit's own width).
    pub grid_width: Option<f32>,
    /// Whether rows alternate their background; `None` where no source
    /// states it.
    pub alternate_rows: Option<bool>,
    /// Whether a column header's sort arrow points up for an ascending sort;
    /// `None` where no source states it.
    pub ascending_arrow_up: Option<bool>,
    /// The distance of a row's leading icon from the row's side, counted as
    /// the row's padding is, in logical pixels; `None` where no source
    /// states it (the icon stands at the row's padding).
    pub icon_inset: Option<f32>,
    /// The space between a row's leading icon and its text, in logical
    /// pixels; `None` where no source states it.
    pub icon_text_gap: Option<f32>,
    /// The size of a row's leading icon, in logical pixels; `None` where no
    /// source states it.
    pub icon_size: Option<f32>,
    /// The height a leading icon adds to its row, in logical pixels: the
    /// content of a row with an icon is as high as the larger of the text's
    /// line and the icon, plus this, and the row's padding comes on top;
    /// `None` where no source states it (the larger of the two alone).
    pub icon_room: Option<f32>,
    /// The space between a sorted column header's title room and its arrow,
    /// which stands flush with the header's trailing padding, in logical
    /// pixels; `None` where no source states it.
    pub sort_arrow_gap: Option<f32>,
    /// The weight of a sorted column's title, over
    /// [`header_label`](ListParts::header_label)'s, which the others keep;
    /// `None` where no source states it: the same.
    pub sorted_header_weight: Option<u16>,
    /// How a table's column header aligns its title in its section, between
    /// the header's side paddings and, in a sorted column, before the sort
    /// arrow's room; `None` where no source states it (the toolkit's own).
    /// A tree's header is not stated by this field.
    pub header_align: Option<TitleAlign>,
    /// The colour of the grid lines of a disabled view; `None` where no
    /// source states it ([`grid_color`](Self::grid_color)).
    pub grid_color_disabled: Option<Color>,
    /// Whether a table's shown grid has a vertical line at its last column's
    /// far edge (the right from left to right, the left from right to left)
    /// where the columns are narrower than the view, as it has one between
    /// two columns: each column's line on its far edge (`true`), or lines
    /// between two columns alone (`false`). `None` where no source states it
    /// (the toolkit's own).
    pub grid_line_after_last_column: Option<bool>,
    /// Whether a table's rows end at the last column's far edge where the
    /// columns are narrower than the view. `true`: an alternate row's fill,
    /// a selected row's highlight and the grid's lines between the rows
    /// reach no further, and the rest of each row keeps the container's
    /// fill. `false`: the alternate row's fill, the selected row's
    /// highlight and the grid's lines between the rows run across the
    /// view, to its far edge. In either case nothing of them is drawn below
    /// the last row, where the view keeps the container's fill; the grid's
    /// vertical lines are [`grid_line_after_last_column`]'s. `None` where no
    /// source states it (the toolkit's own).
    ///
    /// [`grid_line_after_last_column`]: Self::grid_line_after_last_column
    pub rows_end_at_last_column: Option<bool>,
    /// Whether in a list or a table that shows alternate rows or grid lines
    /// the highlight is the row's whole box with square corners, in place of
    /// [`highlight`](Self::highlight)'s margin and corners (`true`), or as in
    /// any other (`false`). AppKit's was read in a table of three columns
    /// with a header, both shown (macos-rows.md MAC-60.58); in one of one
    /// column without a header neither does it, on macOS 26 (MAC-63.6).
    /// `None` where no source states it: as in any other.
    pub striped_highlight_fills_row: Option<bool>,
    /// The colour of the device row that holds the edge between a selected
    /// alternate row of a table and its neighbour, where an edge cuts a
    /// device row, that device row goes to the selected row and no grid line
    /// takes it. A device row goes to the row holding its centre, and to the
    /// upper row where that centre lies exactly on the edge (a tie: a
    /// [`cover`](SelectedEdgeFill::cover) of 1/2 to the hundredth). So at a
    /// tie a top edge's device row is the neighbour's, and only a bottom
    /// edge's is looked up; at scales 0.7 and 0.95, and 1.15, 1.65, 1.7,
    /// 1.9, 2.05, 2.15, 2.3, 2.55 and 2.9, a tie goes to either row, and no
    /// entry states it (kde-more.md K748, K751, K752, K766, K998). During a
    /// drag the top edge's device row is the drop indicator's line, as
    /// [`drop_indicator`](Self::drop_indicator) draws it, blended with the
    /// row below 1.25, which no entry states (K999). One
    /// entry for each
    /// display scale, edge of the row ([`RowEdge`]) and share of the device
    /// row the selected row covers that a source states, each entry the
    /// colour read there or, under a palette other than the read ones, the
    /// colour computed from the share read there (kde-more.md K1069), with
    /// no blend between two shares. The same entry
    /// holds whether the neighbour is selected or not and whether it is
    /// hovered. At a scale, edge or share no entry names, and for a selected
    /// row that is not an alternate one, a connector draws that device row
    /// in the highlight's fill. It holds under the table's view, row and
    /// highlight fills it was stated with: a patch whose list rule states one of those
    /// fills takes it away ([`ResolvedTheme::apply_patch`]), unless the
    /// patch states edge fills of its own, the rule names a variant other
    /// than a table, or the fill is a row's or the highlight's and the rule
    /// requires a state [`selected_edge_fill`](Self::selected_edge_fill)
    /// gives `None` for. `None` where no source states it (the highlight's
    /// fill).
    /// [`selected_edge_fill`](Self::selected_edge_fill) reads it for a query.
    pub selected_edge_fills: Option<Arc<[SelectedEdgeFill]>>,
    /// How a table's column header lays its section separators and its
    /// bottom line on device pixels, and where its sections stand from
    /// right to left; `None` where no source states it (the toolkit's own).
    /// A connector draws the lines by its rule where it is stated, whatever
    /// the header's line colours, and not where it is `None`.
    pub header_line_placement: Option<HeaderLinePlacement>,
    /// The least width of a table's column header section, in logical
    /// pixels: a section sized to its contents is never narrower (the
    /// greater of it and the label's own width, as
    /// [`HeaderLinePlacement::AliasedClipped`] states the hint); `None`
    /// where no source states it (the toolkit's own).
    pub header_min_section_size: Option<f32>,
    /// How the view answers the keyboard and the pointer: its current item,
    /// its keys and its pairing of presses; `None` where no source states it
    /// (the toolkit's own). A connector runs the stated model whatever the
    /// view's look, and where it is `None` leaves the keys to its toolkit's
    /// own view, or, where the toolkit has none, binds no platform key,
    /// timer or pairing rule.
    pub interaction: Option<ListInteraction>,
    /// Whether the view takes the keyboard focus at a press on one of its
    /// rows. `Some(false)`: the focus stays where it was and the press still
    /// selects. `None` where no source states it (the toolkit's own).
    pub takes_focus_at_press: Option<bool>,
    /// Whether a row is chosen when it is pressed. `Some(false)`: the held
    /// row is drawn as at rest and is chosen at the release over the same
    /// row. `None` where no source states it (as [`Self::interaction`] says).
    pub selects_at_press: Option<bool>,
    pub(crate) container: PartRules<ListMatcher>,
    pub(crate) row: PartRules<ListMatcher>,
    pub(crate) highlight: PartRules<ListMatcher>,
    pub(crate) item_label: TextRules<ListMatcher>,
    pub(crate) header: PartRules<ListMatcher>,
    pub(crate) header_label: TextRules<ListMatcher>,
    pub(crate) header_separator: PartRules<ListMatcher>,
    pub(crate) sort_arrow: IconRules<ListMatcher>,
    pub(crate) item_icon: IconRules<ListMatcher>,
    pub(crate) header_rest: PartRules<ListMatcher>,
    pub(crate) item_focus: PartRules<ListMatcher>,
    pub(crate) item_check: PartRules<ListMatcher>,
    pub(crate) drop_indicator: PartRules<ListMatcher>,
    pub(crate) selection_indicator: PartRules<ListMatcher>,
}

/// The parts of a list for one query.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ListParts {
    /// The view's frame and background.
    pub container: PartStyle,
    /// A row.
    pub row: PartStyle,
    /// The box that marks a hovered or selected row.
    pub highlight: PartStyle,
    /// A row's text.
    pub item_label: TextStyle,
    /// A column header.
    pub header: PartStyle,
    /// A column header's text.
    pub header_label: TextStyle,
    /// The line between column headers.
    pub header_separator: PartStyle,
    /// A sorted column header's arrow.
    pub sort_arrow: IconStyle,
    /// A row's leading icon.
    pub item_icon: IconStyle,
    /// The column headers' row beyond the last section.
    pub header_rest: PartStyle,
    /// The frame round the current item of a focused view.
    pub item_focus: PartStyle,
    /// A checkable row's box.
    pub item_check: PartStyle,
    /// The mark of where a dragged item would drop.
    pub drop_indicator: PartStyle,
    /// The bar at the start of a selected row.
    pub selection_indicator: PartStyle,
}

impl ListWidget {
    /// A list of these rule sets and metrics.
    #[allow(
        clippy::too_many_arguments,
        reason = "one rule set per part of spec §5's table, and its metric"
    )]
    pub(crate) fn new(
        origin: WidgetOrigin,
        container: PartRules<ListMatcher>,
        row: PartRules<ListMatcher>,
        highlight: PartRules<ListMatcher>,
        item_label: TextRules<ListMatcher>,
        header: PartRules<ListMatcher>,
        header_label: TextRules<ListMatcher>,
        header_separator: PartRules<ListMatcher>,
        grid_color: Color,
    ) -> Self {
        Self {
            origin,
            grid_color,
            grid_shown: None,
            grid_width: None,
            alternate_rows: None,
            ascending_arrow_up: None,
            icon_inset: None,
            icon_text_gap: None,
            icon_size: None,
            icon_room: None,
            sort_arrow_gap: None,
            sorted_header_weight: None,
            header_align: None,
            grid_color_disabled: None,
            grid_line_after_last_column: None,
            rows_end_at_last_column: None,
            striped_highlight_fills_row: None,
            selected_edge_fills: None,
            header_line_placement: None,
            header_min_section_size: None,
            interaction: None,
            takes_focus_at_press: None,
            selects_at_press: None,
            container,
            row,
            highlight,
            item_label,
            header,
            header_label,
            header_separator,
            sort_arrow: unstated_icon(),
            item_icon: unstated_icon(),
            header_rest: unstated_part(),
            item_focus: unstated_part(),
            item_check: unstated_part(),
            drop_indicator: unstated_part(),
            selection_indicator: unstated_part(),
        }
    }

    /// Whether the list is the platform's own control.
    #[must_use]
    pub fn is_native(&self) -> bool {
        self.origin == WidgetOrigin::Native
    }

    /// The container's style for `query`, `FOCUSED` while the view holds the
    /// focus. Its padding lies between the line's inner edge and the rows and
    /// column headers, which count from inside it.
    #[must_use]
    pub fn container(&self, query: impl Into<ListQuery>) -> PartStyle {
        self.container.eval(&query.into())
    }

    /// A row's style for `query`. In a table
    /// ([`ListVariant::Table`](crate::query::ListVariant::Table)) the
    /// row's height holds its grid line where the grid is shown
    /// ([`grid_shown`](Self::grid_shown)): the cell is the height less the
    /// line's width. The two kinds of disabled rows:
    /// [`WidgetState::DISABLED`](crate::query::WidgetState::DISABLED).
    #[must_use]
    pub fn row(&self, query: impl Into<ListQuery>) -> PartStyle {
        self.row.eval(&query.into())
    }

    /// The style of the box that marks a hovered or selected row for
    /// `query`. The two kinds of disabled rows:
    /// [`WidgetState::DISABLED`](crate::query::WidgetState::DISABLED).
    #[must_use]
    pub fn highlight(&self, query: impl Into<ListQuery>) -> PartStyle {
        self.highlight.eval(&query.into())
    }

    /// The states of a row for which
    /// [`selected_edge_fill`](Self::selected_edge_fill) gives `None`.
    pub(crate) const EDGE_FILL_UNREAD: crate::query::WidgetState = crate::query::WidgetState::HOVER
        .union(crate::query::WidgetState::PRESSED)
        .union(crate::query::WidgetState::DISABLED)
        .union(crate::query::WidgetState::FOCUS_VISIBLE)
        .union(crate::query::WidgetState::DRAGGED)
        .union(crate::query::WidgetState::DROP_TARGET);

    /// The colour of the device row that holds a selected row's `edge` at
    /// `scale`, where the selected row covers `cover` of that device row, for
    /// `query`, from [`selected_edge_fills`](Self::selected_edge_fills):
    /// stated for an alternate row of a table
    /// ([`ListVariant::Table`](crate::query::ListVariant::Table)), `SELECTED`
    /// and neither hovered, pressed, disabled, showing the keyboard focus
    /// ([`FOCUS_VISIBLE`](crate::query::WidgetState::FOCUS_VISIBLE)),
    /// dragged nor a drop target, the view's focus by
    /// [`WidgetState::UNFOCUSED_VIEW`](crate::query::WidgetState::UNFOCUSED_VIEW),
    /// at an entry's scale, edge and cover. `scale` matches an entry's only
    /// where the two `f32` are equal, so a scale the connector computes (a
    /// product or a quotient, a value cast from `f64`) may miss by its last
    /// bit the entry it means, which the entries'
    /// [`scale`](SelectedEdgeFill::scale) let it look up itself. `cover`
    /// ([`SelectedEdgeFill::cover`] says how it is computed) matches an
    /// entry's where the two round to the same hundredth, so the share a
    /// connector computes from a row's place matches the entry it means; a
    /// share that lies between two hundredths takes the nearer one's entry.
    /// The hundredth is wider than `f32`'s error needs (about 5e-4 for an
    /// edge within 8192 logical pixels of the window's top at a scale up to
    /// 1.5), and is kept as the key entries are told apart by: at each
    /// scale an entry states, an edge at a whole logical y gives a cover on
    /// a multiple of 1/20, which the hundredth and that error match alike;
    /// an edge at a fractional logical y whose cover falls within half a
    /// hundredth of a stated one takes that entry's colour, which no probe
    /// read there (limits.md). A tie (a cover of 1/2) is looked up at a
    /// bottom edge alone, a top edge's device row being the neighbour's
    /// ([`selected_edge_fills`](Self::selected_edge_fills)). `None`
    /// elsewhere: a connector then draws that device row in the highlight's
    /// fill.
    #[must_use]
    pub fn selected_edge_fill(
        &self,
        query: impl Into<ListQuery>,
        scale: f32,
        edge: RowEdge,
        cover: f32,
    ) -> Option<Color> {
        use crate::query::{ListVariant, WidgetState};
        let query = query.into();
        let at_rest = !query.state.intersects(Self::EDGE_FILL_UNREAD);
        if query.variant.variant != ListVariant::Table
            || !query.variant.alternate
            || !query.state.contains(WidgetState::SELECTED)
            || !at_rest
        {
            return None;
        }
        let entry = self.selected_edge_fills.as_deref()?.iter().find(|entry| {
            entry.scale == scale
                && entry.edge == edge
                && hundredths(entry.cover) == hundredths(cover)
        })?;
        Some(if query.state.contains(WidgetState::UNFOCUSED_VIEW) {
            entry.unfocused
        } else {
            entry.focused
        })
    }

    /// A row's text style for `query`.
    #[must_use]
    pub fn item_label(&self, query: impl Into<ListQuery>) -> TextStyle {
        self.item_label.eval(&query.into())
    }

    /// A column header's style for `query`, `SELECTED` where its column holds
    /// a selected cell.
    #[must_use]
    pub fn header(&self, query: impl Into<ListQuery>) -> PartStyle {
        self.header.eval(&query.into())
    }

    /// A column header's text style for `query`, `SELECTED` where its section
    /// holds at least one selected cell of a table; a tree's header is never
    /// asked with it. A section is as wide as its title at the weight of
    /// `SELECTED`, so a selection moves no section.
    #[must_use]
    pub fn header_label(&self, query: impl Into<ListQuery>) -> TextStyle {
        self.header_label.eval(&query.into())
    }

    /// The header separator's style for `query`: its colour is the `fill`,
    /// its width across the line the first of its `min_size` where stated.
    #[must_use]
    pub fn header_separator(&self, query: impl Into<ListQuery>) -> PartStyle {
        self.header_separator.eval(&query.into())
    }

    /// The style for `query` of the arrow on a sorted column's header, which
    /// [`ListWidget::ascending_arrow_up`] turns; `HOVER` and `PRESSED` with
    /// the pointer on that header. Where it states no colour, the arrow
    /// takes the header's text colour; where it states no size or stroke,
    /// [`ComboBoxWidget::chevron`]'s.
    #[must_use]
    pub fn sort_arrow(&self, query: impl Into<ListQuery>) -> IconStyle {
        self.sort_arrow.eval(&query.into())
    }

    /// The style for `query` of a row's leading icon, asked with the flags of
    /// the row's text. Its size is [`icon_size`](Self::icon_size), which this
    /// part does not state. Where it states no colour, an icon painted in one
    /// colour takes the row's text colour.
    #[must_use]
    pub fn item_icon(&self, query: impl Into<ListQuery>) -> IconStyle {
        self.item_icon.eval(&query.into())
    }

    /// The style for `query` of the column headers' row beyond the last
    /// section, where the columns end before the view does: as high as a
    /// [`header`](Self::header), without text or separator of its own, the
    /// last section keeping its trailing one. It is asked with `DISABLED` in
    /// a disabled view and with no other flag. Where it states no fill or no
    /// stroke, the header's at the same query.
    #[must_use]
    pub fn header_rest(&self, query: impl Into<ListQuery>) -> PartStyle {
        self.header_rest.eval(&query.into())
    }

    /// The style for `query` of the frame round the current item, the one the
    /// keys act on, of a view that holds the focus: its stroke, and its fill
    /// where it states one, in the item's box inset by its `margin` and
    /// rounded by its `corners`, drawn over the row's
    /// [`highlight`](Self::highlight), a hover's too. The item's box is the
    /// row's rectangle, in a table the current cell without its grid lines;
    /// in a row with a leading icon it begins the row's leading padding
    /// before the text, the icon outside it. It is asked for the current item
    /// alone, with the flags its highlight is asked with and `FOCUSED`,
    /// `FOCUS_VISIBLE` too where the keys gave the focus, `DISABLED` where the
    /// item is disabled in a view that is not; never in a view without the
    /// focus, a disabled view among them. Where it states neither
    /// fill nor stroke, the toolkit's own way of showing the current item.
    #[must_use]
    pub fn item_focus(&self, query: impl Into<ListQuery>) -> PartStyle {
        self.item_focus.eval(&query.into())
    }

    /// The style for `query` of a checkable row's box: its size (`min_size`
    /// and `max_size`) and its place, its `margin` from the row's leading
    /// edge, above and below it, and before the row's text. Its look is
    /// [`CheckboxWidget::indicator`]'s at the row's check state; a row that
    /// holds one is at least its outer height. It is asked with the row's
    /// flags.
    #[must_use]
    pub fn item_check(&self, query: impl Into<ListQuery>) -> PartStyle {
        self.item_check.eval(&query.into())
    }

    /// The style for `query` of the mark where a dragged item would drop: on
    /// an item, its `stroke` round the item's box; between two items, one
    /// line of the stroke's width along their boundary, the items' width.
    #[must_use]
    pub fn drop_indicator(&self, query: impl Into<ListQuery>) -> PartStyle {
        self.drop_indicator.eval(&query.into())
    }

    /// The style for `query` of the bar at the start of a selected row, asked
    /// with the flags of the row's [`highlight`](Self::highlight) and drawn
    /// over it: its colour is the `fill`, its size the `min_size`, its
    /// `margin` its distance from the highlight's edges, the leading one from
    /// left to right the left side and mirrored from right to left. It is
    /// centred in the highlight's height where the margin states none above
    /// and below. A row whose indicator states no fill has no bar.
    #[must_use]
    pub fn selection_indicator(&self, query: impl Into<ListQuery>) -> PartStyle {
        self.selection_indicator.eval(&query.into())
    }

    /// Every part's style for `query`.
    #[must_use]
    pub fn parts(&self, query: impl Into<ListQuery>) -> ListParts {
        let query = query.into();
        ListParts {
            container: self.container.eval(&query),
            row: self.row.eval(&query),
            highlight: self.highlight.eval(&query),
            item_label: self.item_label.eval(&query),
            header: self.header.eval(&query),
            header_label: self.header_label.eval(&query),
            header_separator: self.header_separator.eval(&query),
            sort_arrow: self.sort_arrow.eval(&query),
            item_icon: self.item_icon.eval(&query),
            header_rest: self.header_rest.eval(&query),
            item_focus: self.item_focus.eval(&query),
            item_check: self.item_check.eval(&query),
            drop_indicator: self.drop_indicator.eval(&query),
            selection_indicator: self.selection_indicator.eval(&query),
        }
    }
}

// ---------------------------------------------------------------------------
// tooltip
// ---------------------------------------------------------------------------

/// What closes a shown tooltip ([`TooltipWidget::dismissal`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// no `Default`: the type stands only in `Option` fields, where a default would be an invented value
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum TooltipDismissal {
    /// Qt's `QToolTip`, as KDE runs it (Qt 6.12.1; kde-more.md K98, K930,
    /// K931): a click of the left or the right button, the wheel, or a
    /// change of the focus (by the application too, the pointer still on
    /// the control) or of the active window hides the tooltip at once; a
    /// key does not, Escape and a modifier alone included. Moving inside the
    /// control keeps it; leaving the control, or the rectangle the tooltip
    /// was given, hides it after
    /// [`UiTimings::tooltip_linger_ms`](crate::UiTimings::tooltip_linger_ms).
    /// The time in which the next tooltip comes quickly,
    /// [`UiTimings::tooltip_reshow_ms`](crate::UiTimings::tooltip_reshow_ms),
    /// counts from the moment the last tooltip was shown, not hidden, and a
    /// click, a key (a modifier alone too), the wheel or a change of the
    /// focus ends it.
    ///
    /// A key cancels a tooltip that is still to come (K1284): any key
    /// received before
    /// [`UiTimings::tooltip_show_ms`](crate::UiTimings::tooltip_show_ms) has
    /// passed, a letter wherever the focus is, a modifier alone and Escape.
    /// The tooltip comes neither at its time nor later, until the pointer
    /// moves inside the control, and then after the whole time again. Qt
    /// Quick's tooltip comes at its time whatever is pressed.
    ///
    /// A tooltip hidden by the window going inactive does not come back by
    /// itself when the window is active again with the pointer still on the
    /// control: it waits for a move of the pointer inside the control, and
    /// shows [`UiTimings::tooltip_show_ms`](crate::UiTimings::tooltip_show_ms)
    /// after that move; a move while the window is inactive shows nothing
    /// and does not stand in for it (K974). The window going inactive also
    /// ends the time in which the next tooltip comes quickly: after a move
    /// the whole `tooltip_show_ms` runs, even under
    /// [`UiTimings::tooltip_reshow_ms`](crate::UiTimings::tooltip_reshow_ms)
    /// from the last tooltip (K1063: a move 300 ms after the window came
    /// back, its tooltip 684 to 982 ms after the move, 0 of 12 shown at rest).
    ///
    /// Not measured: a window switch under Plasma's own window manager, and a
    /// key at the very end of the wait.
    QToolTip,
    /// GTK 4's tooltip, as GNOME runs it (gnome-rows.md GN-92.19 to
    /// GN-92.21):
    ///
    /// * **What closes it**, at once: a press of the left or the right button
    ///   on its control, any key at its press (a modifier alone, Escape and
    ///   Tab too, whichever control has the focus), and a step of the wheel,
    ///   whether anything scrolls or not.
    /// * **The window losing the focus** closes nothing, and the next
    ///   control's tooltip comes in that window too.
    /// * **The same control** is, after such a closing, as one the pointer has
    ///   just come onto: the pointer's next move on it starts the wait for
    ///   its tooltip, and without a move none comes back.
    /// * **The time in which the next tooltip comes sooner**
    ///   ([`UiTimings::tooltip_reshow_ms`](crate::UiTimings::tooltip_reshow_ms))
    ///   counts from the closing, whatever closed it: a press, a key or the
    ///   wheel does not end it.
    ///
    /// Not measured: a touch, another button, a click or a key off the
    /// control, what each does to a tooltip that is still waiting to be
    /// shown, a change of the focus by the application, whether a first
    /// tooltip comes in a window without the focus, the window getting the
    /// focus back, and the window's focus under GNOME's own compositor.
    GtkTooltip,
    /// WinUI 3's `ToolTip`, as the source of WinUI 2.7.2 has it
    /// (windows-rows.md W-125, W-126):
    ///
    /// * **What closes it**: the press of the left button on its control,
    ///   where the control captures the pointer as a button does, and not the
    ///   right button's; of the keys Ctrl alone, at its release, with no Alt,
    ///   Shift or Windows key, and the keyboard focus leaving its control, as
    ///   Tab makes it; the wheel only where it moves the control, by more
    ///   than half a pixel, and not where nothing scrolls.
    /// * **The window losing the focus** closes it where its control has the
    ///   keyboard focus, as the focus leaves that too, and not elsewhere.
    /// * **The same control** has no tooltip after such a closing before the
    ///   pointer has left it and come back. Where it lies in a container with
    ///   a tooltip of its own, the pointer's next move starts the wait for
    ///   the container's, after every such closing but Ctrl's: until the
    ///   pointer leaves the control, neither comes after Ctrl.
    /// * **The time in which the next tooltip comes sooner**
    ///   ([`UiTimings::tooltip_reshow_ms`](crate::UiTimings::tooltip_reshow_ms))
    ///   counts from the closing, whatever closed it: a press, a key or a
    ///   scroll does not end it.
    ///
    /// Not read: how soon after a step of the wheel the moved control closes
    /// it, whether the release of a press or a scroll under a pointer at rest
    /// counts as the pointer coming onto the control anew, and what a key
    /// does to a tooltip that is still waiting to be shown. Nothing was run.
    WinUiToolTip,
}

/// A tooltip. Its greatest width is `panel.max_size[0]`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct TooltipWidget {
    /// Native or synthesized.
    pub origin: WidgetOrigin,
    /// Whether a shown tooltip glides to the next control the pointer moves
    /// to, instead of jumping there; `None` where no source states it.
    pub glides: Option<bool>,
    /// How the panel vanishes: its opacity from 1 to 0 over this transition;
    /// `None` where no source states it (it is gone at once).
    pub exit_transition: Option<Transition>,
    /// What closes a shown tooltip, and what ends the time in which the
    /// next one comes quickly; `None` where no source states it (the
    /// toolkit's own). A connector closes its tooltips by the stated rule
    /// whatever timings the theme states, and where it is `None` leaves
    /// them to the toolkit's own tooltips, whatever that toolkit does (of
    /// the audited toolkits, egui hides a tooltip only after a click or a
    /// scroll, `containers/tooltip.rs` `should_show_tooltip`; gpui's and
    /// iced's were not recorded).
    ///
    /// The macOS presets state none: on macOS the pointer alone was moved,
    /// and no press, key, wheel or loss of the focus tried on a shown
    /// tooltip (macos-rows.md EVENTS-1.1 to EVENTS-1.4). ios-13 and
    /// material-3 state none, as no row was read for them.
    pub dismissal: Option<TooltipDismissal>,
    /// The panel.
    pub panel: PartStyle,
    /// The text.
    pub text: TextStyle,
}

impl TooltipWidget {
    /// A tooltip of these parts.
    pub(crate) fn new(origin: WidgetOrigin, panel: PartStyle, text: TextStyle) -> Self {
        Self {
            origin,
            glides: None,
            exit_transition: None,
            dismissal: None,
            panel,
            text,
        }
    }

    /// Whether the tooltip is the platform's own control.
    #[must_use]
    pub fn is_native(&self) -> bool {
        self.origin == WidgetOrigin::Native
    }
}

// ---------------------------------------------------------------------------
// ResolvedTheme
// ---------------------------------------------------------------------------

/// A theme resolved for one [`ThemeContext`], ready for UI drawing and
/// connector conversion.
///
/// Produced by [`Theme::resolve`](crate::Theme::resolve) or
/// [`Theme::resolve_current`](crate::Theme::resolve_current). Holds the
/// effective `context`, global design tokens (`colors`, `typography`, `icons`,
/// `layout`, `timings`, `motion_tokens`, `focus_ring`, `caret`, `elevations`,
/// `marks`),
/// `window` chrome, all 34 widgets, and any application custom tokens.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct ResolvedTheme {
    /// The theme's name.
    pub name: Arc<str>,
    /// The base preset.
    pub preset: Preset,
    /// The context it was resolved for, as applied (the scheme a palette
    /// locks, the text scale sanitized).
    pub context: ThemeContext,
    /// The semantic colour roles.
    pub colors: ColorRoles,
    /// The text styles.
    pub typography: Typography,
    /// The icon theme.
    pub icons: IconThemeSpec,
    /// The layout metrics.
    pub layout: LayoutMetrics,
    /// The interaction timings.
    pub timings: UiTimings,
    /// The motion tokens.
    pub motion_tokens: MotionTokens,
    /// The global default focus ring.
    pub focus_ring: FocusIndicator,
    /// The text caret.
    pub caret: CaretSpec,
    /// The elevation levels, `0..N`, each its shadow layers.
    pub elevations: Arc<[Arc<[ShadowLayer]>]>,
    /// The shapes of the check mark, the half-checked mark and the arrows.
    pub marks: Marks,
    /// The required values the builder calls unstated ([`Self::states`]).
    #[cfg_attr(feature = "serde", serde(skip))]
    pub(crate) unstated: Unstated,
    /// The window chrome.
    pub window: WindowChrome,
    /// The push button.
    pub button: ButtonWidget,
    /// The single-line text field.
    pub input: InputWidget,
    /// The multi-line text field.
    pub text_area: InputWidget,
    /// The check box.
    pub checkbox: CheckboxWidget,
    /// The radio button.
    pub radio: RadioWidget,
    /// The on/off switch.
    pub switch: SwitchWidget,
    /// The slider.
    pub slider: SliderWidget,
    /// The progress bar.
    pub progress_bar: ProgressBarWidget,
    /// The scroll bar.
    pub scrollbar: ScrollbarWidget,
    /// The tab bar.
    pub tab: TabWidget,
    /// The popup menu.
    pub menu: MenuWidget,
    /// The menu bar.
    pub menu_bar: MenuBarWidget,
    /// The list or table view.
    pub list: ListWidget,
    /// The tree view: what it adds to the list.
    pub tree: TreeWidget,
    /// The sidebar.
    pub sidebar: SidebarWidget,
    /// The toolbar.
    pub toolbar: ToolbarWidget,
    /// The status bar.
    pub status_bar: StatusBarWidget,
    /// The combo box.
    pub combo_box: ComboBoxWidget,
    /// The segmented control.
    pub segmented_control: SegmentedControlWidget,
    /// The expander.
    pub expander: ExpanderWidget,
    /// The card.
    pub card: CardWidget,
    /// The popover.
    pub popover: PopoverWidget,
    /// The dialog.
    pub dialog: DialogWidget,
    /// The tooltip.
    pub tooltip: TooltipWidget,
    /// The busy indicator.
    pub spinner: SpinnerWidget,
    /// The splitter.
    pub splitter: SplitterWidget,
    /// The separator line.
    pub separator: SeparatorWidget,
    /// The hyperlink.
    pub link: LinkWidget,
    /// The group box.
    pub group_box: GroupBoxWidget,
    /// The inline message.
    pub message: MessageWidget,
    /// The tag.
    pub tag: TagWidget,
    /// The badge.
    pub badge: BadgeWidget,
    /// The breadcrumb.
    pub breadcrumb: BreadcrumbWidget,
    /// The calendar, a date picker's month view.
    pub calendar: CalendarWidget,
    /// Rich text: a document's inline code, list markers and block quotes.
    pub rich_text: RichTextWidget,
    /// The application's own colour tokens (empty on the bundled presets).
    pub custom_colors: BTreeMap<String, Color>,
    /// The application's own metric tokens (empty on the bundled presets).
    pub custom_metrics: BTreeMap<String, f32>,
}

impl ResolvedTheme {
    /// Whether the theme was resolved for the dark scheme.
    #[must_use]
    pub fn is_dark(&self) -> bool {
        self.scheme() == Scheme::Dark
    }

    /// The scheme the theme was resolved for.
    #[must_use]
    pub fn scheme(&self) -> Scheme {
        self.context.scheme
    }

    /// The dead rules ([`RuleSet::dead_rules`]) of every rule set of the
    /// widgets, each named `<widget>.<part>`.
    #[cfg(test)]
    pub(crate) fn dead_rules(&self) -> Vec<(&'static str, Vec<usize>)> {
        let mut all = vec![
            ("button.body", self.button.body.dead_rules()),
            ("button.label", self.button.label.dead_rules()),
            ("button.icon", self.button.icon.dead_rules()),
            ("checkbox.indicator", self.checkbox.indicator.dead_rules()),
            ("checkbox.checkmark", self.checkbox.checkmark.dead_rules()),
            ("checkbox.label", self.checkbox.label.dead_rules()),
            ("checkbox.container", self.checkbox.container.dead_rules()),
            ("radio.indicator", self.radio.indicator.dead_rules()),
            ("radio.dot", self.radio.dot.dead_rules()),
            ("radio.label", self.radio.label.dead_rules()),
            ("radio.container", self.radio.container.dead_rules()),
            ("scrollbar.track", self.scrollbar.track.dead_rules()),
            ("scrollbar.thumb", self.scrollbar.thumb.dead_rules()),
            ("list.container", self.list.container.dead_rules()),
            ("list.row", self.list.row.dead_rules()),
            ("list.highlight", self.list.highlight.dead_rules()),
            ("list.item_label", self.list.item_label.dead_rules()),
            ("list.header", self.list.header.dead_rules()),
            ("list.header_label", self.list.header_label.dead_rules()),
            (
                "list.header_separator",
                self.list.header_separator.dead_rules(),
            ),
            ("list.sort_arrow", self.list.sort_arrow.dead_rules()),
            ("list.item_icon", self.list.item_icon.dead_rules()),
            ("list.header_rest", self.list.header_rest.dead_rules()),
            ("list.item_focus", self.list.item_focus.dead_rules()),
            ("list.item_check", self.list.item_check.dead_rules()),
            ("list.drop_indicator", self.list.drop_indicator.dead_rules()),
            (
                "list.selection_indicator",
                self.list.selection_indicator.dead_rules(),
            ),
            (
                "window.caption_button",
                self.window.caption_button.dead_rules(),
            ),
            ("window.caption_icon", self.window.caption_icon.dead_rules()),
            ("input.field", self.input.field.dead_rules()),
            ("input.text", self.input.text.dead_rules()),
            ("input.placeholder", self.input.placeholder.dead_rules()),
            ("input.helper_text", self.input.helper_text.dead_rules()),
            ("input.step_arrow", self.input.step_arrow.dead_rules()),
            ("input.step_button", self.input.step_button.dead_rules()),
            ("text_area.field", self.text_area.field.dead_rules()),
            ("text_area.text", self.text_area.text.dead_rules()),
            (
                "text_area.placeholder",
                self.text_area.placeholder.dead_rules(),
            ),
            (
                "text_area.helper_text",
                self.text_area.helper_text.dead_rules(),
            ),
            (
                "text_area.step_arrow",
                self.text_area.step_arrow.dead_rules(),
            ),
            (
                "text_area.step_button",
                self.text_area.step_button.dead_rules(),
            ),
            ("link.container", self.link.container.dead_rules()),
            ("link.label", self.link.label.dead_rules()),
            ("slider.track", self.slider.track.dead_rules()),
            ("slider.active_track", self.slider.active_track.dead_rules()),
            ("slider.thumb", self.slider.thumb.dead_rules()),
            ("slider.thumb_dot", self.slider.thumb_dot.dead_rules()),
            ("slider.tick", self.slider.tick.dead_rules()),
            ("slider.container", self.slider.container.dead_rules()),
            ("progress_bar.track", self.progress_bar.track.dead_rules()),
            ("progress_bar.fill", self.progress_bar.fill.dead_rules()),
            ("progress_bar.label", self.progress_bar.label.dead_rules()),
            ("splitter.handle", self.splitter.handle.dead_rules()),
            ("splitter.grip", self.splitter.grip.dead_rules()),
        ];
        all.extend(self.tab.dead_rules());
        all.extend(self.menu.dead_rules());
        all.extend(self.menu_bar.dead_rules());
        all.extend(self.tree.dead_rules());
        all.extend(self.sidebar.dead_rules());
        all.extend(self.toolbar.dead_rules());
        all.extend(self.switch.dead_rules());
        all.extend(self.combo_box.dead_rules());
        all.extend(self.segmented_control.dead_rules());
        all.extend(self.card.dead_rules());
        all.extend(self.expander.dead_rules());
        all.extend(self.group_box.dead_rules());
        all.extend(self.message.dead_rules());
        all.extend(self.tag.dead_rules());
        all.extend(self.badge.dead_rules());
        all.extend(self.breadcrumb.dead_rules());
        all.extend(self.calendar.dead_rules());
        all
    }

    /// The shadow layers of elevation `level`; empty beyond the last level.
    #[must_use]
    pub fn elevation(&self, level: usize) -> &[ShadowLayer] {
        self.elevations
            .get(level)
            .map(|layers| &**layers)
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests;
