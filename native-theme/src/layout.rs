//! Layout: the global gaps and default geometry, and the layout conventions
//! of a platform.

use std::sync::Arc;

/// The global layout metrics of a resolved theme.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct LayoutMetrics {
    /// The gap between adjacent widgets, in logical pixels; `None` where
    /// neither the platform nor the preset states it (same for the other three
    /// layout gaps).
    pub widget_gap: Option<f32>,
    /// The margin inside a container, in logical pixels.
    pub container_margin: Option<f32>,
    /// The margin inside a window, in logical pixels.
    pub window_margin: Option<f32>,
    /// The gap between sections, in logical pixels.
    pub section_gap: Option<f32>,
    /// The default corner radius in logical pixels, for toolkit-wide theme
    /// structs.
    pub corner_radius: f32,
    /// The default large corner radius, in logical pixels.
    pub corner_radius_lg: f32,
    /// The default border width, in logical pixels.
    pub border_width: f32,
    /// The default border opacity (`0.0..=1.0`).
    pub border_opacity: f32,
    /// Whether shadows are drawn by default.
    pub shadow_enabled: bool,
    /// Whether a scrolled area's content fades out at an edge it can scroll
    /// past; `None` where no source states it.
    pub scroll_edge_fade: Option<bool>,
    /// Whether an inner scrolled area at its end hands the wheel on to the
    /// area around it; `None` where no source states it.
    pub scroll_chaining: Option<bool>,
    /// Whether content can be pulled past its end and springs back; `None`
    /// where no source states it.
    pub overscroll: Option<bool>,
    /// The pointer cursor's size, in logical pixels.
    pub cursor_size_px: Option<f32>,
    /// The pointer cursor theme.
    pub cursor_theme: Option<Arc<str>>,
    /// How a popup's position (a menu's, a combo box's list) is turned into
    /// device pixels; `None` where no source states it.
    pub popup_placement: Option<PopupPlacement>,
}

/// How a popup's position is turned into device pixels at a fractional
/// scale, where rounding the whole position and rounding the offset from its
/// window land one pixel apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum PopupPlacement {
    /// The popup's device position is its global logical position `g`, as
    /// the platform holds it, times the scale `s`, rounded on each axis to
    /// the nearest pixel, halves up: `floor(s × g + 0.5)`, not the window's
    /// device position plus its rounded offset from the window. Inside its
    /// window it stands at that less the window's device position `W`:
    /// `floor(s × g + 0.5) − W`. `g` is the window's logical position `w`
    /// plus the popup's whole-pixel logical offset `o` in the window.
    ///
    /// On X11 (kde-more.md K558, 24 of 24 popups at scales 0.75 and 1.25)
    /// Qt holds `w` rounded to whole pixels, `w = floor(W / s + 0.5)`, so
    /// `g` is a whole number. A connector that takes its toolkit's exact
    /// `W / s` for `w` gets `s × g = W + s × o`, and the rule becomes the
    /// window's device position plus its rounded offset, which K558 refutes
    /// in 12 of 12 popups where the two differ: at scale 0.75 with the
    /// window at device x 76, Qt's `w` is 101 (`W / s` 101.33), a combo box's
    /// list 10 px in has `g` 111, and the list lands at device x 83, where
    /// the exact `w` gives 84.
    ///
    /// On Wayland under KWin (K559) the compositor holds `w` fractional (as
    /// 101.12) and places the popup from Qt's whole-pixel offset: the
    /// popup's device origin is `floor(s × (w + o) + 0.5)` and the window's
    /// `floor(s × w + 0.5)`. A Wayland client is told neither `w` nor `W`,
    /// so it cannot compute the popup's offset inside the window from this:
    /// one placed as a popup surface of its own gets the compositor's
    /// rounding from the whole-pixel offset alone; one a connector draws
    /// inside its window at `s × o` rounded may lie one device pixel from
    /// where KWin puts it, a limit the connector records.
    GlobalRounded,
}

/// Whether a dialog's accepting button stands before or after its rejecting
/// one, in the reading direction: a platform convention, not styling. Other
/// buttons may stand beside or between them
/// ([`DialogWidget::button_roles`](crate::DialogWidget::button_roles)).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum DialogButtonOrder {
    /// The accepting button after the rejecting one: GNOME, macOS, iOS.
    PrimaryRight,
    /// The accepting button before the rejecting one: Windows, KDE.
    PrimaryLeft,
}

/// What a button of a dialog's button row does, which decides its place in
/// the row ([`DialogWidget::button_places`](crate::DialogWidget::button_places)).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum DialogButtonRole {
    /// Asks for help (Help).
    Help,
    /// Resets the dialog's values (Reset, Restore Defaults).
    Reset,
    /// Answers yes (Yes).
    Yes,
    /// Answers no (No).
    No,
    /// An action of the application's own.
    Action,
    /// Accepts the dialog (OK, Save).
    Accept,
    /// Applies the changes (Apply).
    Apply,
    /// Discards the changes (Discard).
    Destructive,
    /// Rejects the dialog (Cancel, Close).
    Reject,
}

/// Which button of a dialog's button row is its default one: the button
/// drawn apart, which Return and Enter press.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum DialogDefaultButton {
    /// No default button: none is drawn apart, and Return and Enter press
    /// no button.
    None,
    /// The first of the application's buttons of this role, in the order
    /// the application adds them (Save in Save, Ok, Cancel); no default
    /// button where the application has none of that role (K374).
    Role(DialogButtonRole),
}

/// Where a dialog's buttons stand along its footer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum DialogButtonAlign {
    /// At the footer's leading end.
    Start,
    /// Centred along the footer.
    Center,
    /// At the footer's trailing end.
    End,
}

/// Where a dialog is placed on the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum DialogPlacement {
    /// Centred over the window it belongs to.
    Centered,
}

/// Where a title stands along its edge: a group box's along its top edge, a
/// table header's in its section.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum TitleAlign {
    /// At the leading edge.
    Start,
    /// Centred between the two edges.
    Center,
    /// At the trailing edge.
    End,
}

/// What a checkable menu item shows for its state.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum MenuCheckStyle {
    /// A bare mark, shown only where the item is checked.
    Mark,
    /// The whole check box or radio button, shown checked or not.
    Indicator,
}

/// Which end of an expander's header row its disclosure arrow sits at.
/// Leading and trailing follow the reading direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum ArrowSide {
    /// Before the title, at the row's start: KDE, macOS.
    Leading,
    /// After the title, at the row's end: GNOME, Windows.
    Trailing,
}

/// Which side of a switch's track its label sits at. Leading and trailing
/// follow the reading direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum LabelSide {
    /// Before the track: GNOME, Android, macOS, iOS.
    Leading,
    /// After the track: KDE, Windows.
    Trailing,
}

/// Which edge of the active tab its indicator line lies along, for tabs above
/// their pages. Tabs below their pages mirror it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum TabIndicatorSide {
    /// Along the tab's top edge, away from its page: KDE.
    Top,
    /// Along the tab's bottom edge, next to its page: GNOME, Material.
    Bottom,
}
