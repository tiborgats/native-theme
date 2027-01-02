//! Part, text and icon styles, the bit sets saying which of their properties
//! a theme states, and the focus indicator and ripple a part may carry.

use std::sync::Arc;

use super::color::Color;
use super::geometry::{Corners, Cursor, Edges, ShadowLayer, Stroke, Transform};
use super::motion::Transition;
use super::paint::{BlendMode, Paint};
use super::query::WidgetState;

/// How a part shows that it has the focus.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(deny_unknown_fields)
)]
pub struct FocusIndicator {
    /// The indicator's shape.
    pub kind: FocusKind,
    /// Its primary stroke, which grows outward from the ring's inner edge
    /// (see `offset`).
    ///
    /// `offset` alone places it: the stroke's [`StrokeAlign`] has no meaning
    /// here, whatever it says, and neither has `inner_stroke`'s. It is not
    /// laid by the part's outline, and it cuts no fill.
    ///
    /// [`StrokeAlign`]: crate::StrokeAlign
    pub stroke: Stroke,
    /// A second stroke inside the first (for example, WinUI's dual white/black
    /// focus ring), which grows inward from the ring's inner edge;
    /// [`Stroke::None`] when unused.
    pub inner_stroke: Stroke,
    /// Where the ring's inner edge lies, as a distance from the part's edge in
    /// logical pixels: positive lies outside the part, negative inside.
    /// `stroke` grows outward from it, `inner_stroke` inward.
    pub offset: f32,
    /// [`offset`](Self::offset) at the part's left and right edges, where a
    /// ring lies at another distance there than above and below (WinUI's,
    /// round a whole check box, radio button or slider); `None` where
    /// `offset` holds at all four edges.
    pub offset_sides: Option<f32>,
    /// The radii of the ring's inner edge, the line `offset` places; the
    /// outer edge is concentric with it. `None` means concentric with the
    /// part's corners, by `offset`.
    pub corners: Option<Corners>,
    /// When the indicator is shown; `None` when the theme states no rule and
    /// the toolkit's own focus trigger applies.
    pub trigger: Option<FocusTrigger>,
    /// Whether an indicator that [`trigger`](Self::trigger) shows for the
    /// keyboard alone is there again when its window is made active again,
    /// where it was there as the window went to the back: `Some(true)` on
    /// Windows (windows-rows.md W-147), `Some(false)` under KDE
    /// (kde-more.md K949, K1009, K1010). One that was not there then does
    /// not come. Wherever it is stated, either way, the indicator is not
    /// drawn while its window is in the back (W-147, K961). `None` where no
    /// source states it: the connector keeps its own rule, for a window in
    /// the back too; nothing is stated beside another `trigger`.
    pub returns_with_window: Option<bool>,
    /// Whether an indicator that [`trigger`](Self::trigger) shows for the
    /// keyboard alone stays when the control that has the focus is pressed by
    /// the pointer: `Some(true)` under KDE, where the press leaves the focus
    /// as the keyboard gave it (kde-more.md K949, K961); `Some(false)` on
    /// Windows, where the press makes it the pointer's (windows-rows.md
    /// W-167), and the next key in that control brings the indicator back.
    /// Where the press also brings the window to the front,
    /// [`returns_with_window`](Self::returns_with_window) is asked first,
    /// then this. `None` where no source states it: the connector keeps its
    /// own rule; nothing is stated beside another `trigger`.
    pub kept_at_press: Option<bool>,
    /// How long the indicator stays after the last key press, in
    /// milliseconds: then it goes until a key brings it back. An indicator a
    /// click shows, where `trigger` lets it, has had no key and stays.
    /// `None` where it stays as long as `trigger` shows it, or no source
    /// states a time.
    pub timeout_ms: Option<u32>,
    /// The transition along which the indicator comes when it is shown, a
    /// [`transition`](PartStyle::transition) of the part's own aside; `None`
    /// where no source states one: at once.
    pub transition: Option<Transition>,
    /// How the indicator vanishes when it is no longer shown: its opacity
    /// from 1 to 0 over this transition; `None` where no source states it
    /// (it is gone at once).
    pub exit_transition: Option<Transition>,
    /// How far outside its place the indicator begins to come: its edges
    /// move there by the same share as its opacity grows along
    /// [`transition`](Self::transition), and back out along
    /// [`exit_transition`](Self::exit_transition), where that takes a time.
    /// `None` where no source states it: it comes at its place.
    pub travel: Option<FocusTravel>,
}

impl FocusIndicator {
    /// An indicator of these fields, its
    /// [`offset_sides`](Self::offset_sides),
    /// [`returns_with_window`](Self::returns_with_window),
    /// [`kept_at_press`](Self::kept_at_press),
    /// [`timeout_ms`](Self::timeout_ms),
    /// [`transition`](Self::transition),
    /// [`exit_transition`](Self::exit_transition) and
    /// [`travel`](Self::travel) unstated.
    #[must_use]
    pub fn new(
        kind: FocusKind,
        stroke: Stroke,
        inner_stroke: Stroke,
        offset: f32,
        corners: Option<Corners>,
        trigger: Option<FocusTrigger>,
    ) -> Self {
        Self {
            kind,
            stroke,
            inner_stroke,
            offset,
            offset_sides: None,
            corners,
            trigger,
            returns_with_window: None,
            kept_at_press: None,
            timeout_ms: None,
            transition: None,
            exit_transition: None,
            travel: None,
        }
    }
}

/// How far outside its place a [`FocusIndicator`] stands when it begins to
/// come, its outer and its inner edge each by a length of its own, in logical
/// pixels: at the share `s` of its way in, each edge is its length times
/// `1 − s` outside its place. With `inner` above `outer` by the line's width
/// the line comes in from nothing, as GNOME's; with `inner` 0 a broad wash
/// shrinks onto the control, as macOS'.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(deny_unknown_fields)
)]
pub struct FocusTravel {
    /// How far outside its place the outer edge of
    /// [`stroke`](FocusIndicator::stroke) begins.
    pub outer: f32,
    /// How far outside its place the inner edge begins.
    pub inner: f32,
}

impl FocusTravel {
    /// A way in from `outer` and `inner` outside.
    #[must_use]
    pub const fn new(outer: f32, inner: f32) -> Self {
        Self { outer, inner }
    }
}

/// The shape of a [`FocusIndicator`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum FocusKind {
    /// A ring around the part.
    #[default]
    Ring,
    /// A fill of the part.
    Fill,
    /// A line under the part.
    ///
    /// The line lies under a box: it is `stroke.width` thick, its centre
    /// line `offset` below the box's lower edge, and it reaches
    /// `stroke.width / 2` beyond the box's left and right edges, in both
    /// directions of writing. Each of its four edges, in the window's
    /// coordinates (the box's place in the window), is multiplied by the
    /// scale and rounded to a whole device pixel, halves up; the rectangle
    /// between them is filled, then clipped to the widget's rectangle in the
    /// window, each of its edges multiplied by the scale and rounded the same
    /// way. Rounded in the widget's own coordinates instead, the line can
    /// fall a device row or column off at a fractional scale.
    ///
    /// On `tab.tab` the line lies under the selected tab's label. The label's
    /// box is the label's advance by its line height, centred in the label's
    /// room (the tab inside its padding), each edge moved outward to a whole
    /// logical pixel.
    ///
    /// On an expander's header the line lies under the title the same way,
    /// the box the title's advance by its line height where the title stands
    /// in the header. The line is drawn only where it falls inside the
    /// expander's box: a collapsed expander, whose box ends at the header,
    /// may show none.
    ///
    /// On a check box's or a radio button's container the box is the label's
    /// text box where the label stands; the line is drawn only inside the
    /// container's box.
    Underline,
}

/// When a [`FocusIndicator`] is shown.
///
/// A connector draws a stated indicator when `trigger == Some(KeyboardOnly)`
/// and the state contains `FOCUS_VISIBLE`, when `trigger == Some(Always)` and
/// the state intersects `FOCUSED | FOCUS_VISIBLE`, and when `trigger` is
/// `None` by the toolkit's own rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// no `Default`: the type stands only in `Option` fields, where a default would be an invented value
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum FocusTrigger {
    /// Only when the focus came from the keyboard. Whether the focus a
    /// control gets back when its window is made active again is still the
    /// keyboard's differs from platform to platform:
    /// [`FocusIndicator::returns_with_window`] states it.
    KeyboardOnly,
    /// Whenever the part has the focus. Under KDE a tab bar's focus line is
    /// drawn for every focus, the window made active again included
    /// (kde-more.md K1009).
    Always,
}

/// Where a part's fill and stroke are cut ([`PartStyle::clip`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// no `Default`: the type stands only in `Option` fields, where a default would be an invented value
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum PartClip {
    /// To the part's box, the rectangle its corners round, as a mask of
    /// whole device pixels: each of the box's edges multiplied by the scale
    /// and rounded to the nearest whole device pixel, halves up at the
    /// positive coordinates measured ([`crate::qt_clip_rect`] rounds them
    /// away from zero, as Qt's rounding of a coordinate does); the pixels
    /// from the smaller rounded edge up to, not including, the larger are in
    /// the mask. A pixel in the mask keeps the drawing's own coverage, the
    /// part of a stroke's band that lies beyond the box's exact edge
    /// included (its [`stroke_inset`](PartStyle::stroke_inset) less than half
    /// its width), where the edge rounds outward; a pixel outside the mask
    /// gets nothing, though the box covers part of it, where the edge rounds
    /// inward. Of a fill or a pen laid as Qt's raster lays it
    /// ([`crate::qt_fill_path`], [`crate::qt_pen_path`]) the passes on the
    /// pixels of [`crate::qt_clip_rect`] of the box are kept whole. It is the
    /// clip of a rectangle Qt's painter takes.
    ///
    /// Measured on KDE (kde-more.md K217, K449, K734 to K738): a hovered
    /// cell of a top-level `QTableWidget`, light and dark, grid on and off,
    /// offscreen, at scales 2, 1.5, 1.25, 1, 0.75 and 0.5 (probe G8 at 2 to
    /// 0.5, probe Q30 at 1.25 and 1.5), its edges at every fraction a scale
    /// allows: at 1.25, a left edge at 151.25 keeps the pen's band from
    /// 150.625 in pixel 151, and one at 152.5 leaves pixel 152 untouched.
    /// Not measured: a part inside a child widget at an offset from the
    /// window (the grabbed table was the window), and a box at negative
    /// coordinates.
    DevicePixelBox,
}

/// A touch ripple.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(deny_unknown_fields)
)]
pub struct RippleSpec {
    /// The ripple's colour.
    pub color: Color,
    /// Whether it is clipped to the part.
    pub bounded: bool,
    /// Its entrance duration, in milliseconds.
    pub enter_ms: u32,
    /// Its exit duration, in milliseconds.
    pub exit_ms: u32,
}

impl RippleSpec {
    /// A ripple of these fields.
    #[must_use]
    pub fn new(color: Color, bounded: bool, enter_ms: u32, exit_ms: u32) -> Self {
        Self {
            color,
            bounded,
            enter_ms,
            exit_ms,
        }
    }
}

/// A fade of a part that follows state flags instead of looks: the part's
/// look at the state shown is mixed with its look with or without
/// [`flags`](Self::flags), by a progress of its own that runs towards 1 while
/// the fade is on and towards 0 while it is off, turning round from where it
/// stands (Breeze's per-flag animations).
///
/// A part states its fades at its base, in [`PartStyle::fades`], read with
/// no state flag; [`PartStyle::stated_fades`] tells whether the part is drawn
/// by its fades. An icon part states them the same way, in
/// [`IconStyle::fades`], its properties [`IconStated`] bits.
///
/// # How a part's fades are drawn
///
/// A part whose [`PartStyle::stated_fades`] (or
/// [`IconStyle::stated_fades`]) is `Some` is drawn this way, in place of a
/// single transition to the target look (spec §2.5, R13):
///
/// - Each fade keeps a progress `o`: 1 where it [`is_on`](Self::is_on) when
///   the widget is first drawn, else 0; then towards 1 while on and towards
///   0 while off, over its [`transition`](Self::transition) (its delay
///   first), turning round from where it stands. A fade that
///   [`restarts`](Self::restarts) does not turn round: turning on it starts
///   again from 0, turning off from 1 ([`start`](Self::start)). Of the parts
///   of one widget drawn from one part style (a header's sections, a bar's
///   tabs) only one is drawn going off by each restarting fade, the same
///   entry of the list: when that fade of another part goes off, the
///   earlier part's progress of it is 0 at once, and its other fades go on
///   as they stand (a tab's focus line fading out keeps fading while the
///   pointer leaves another tab; Breeze keeps one outgoing tab per
///   animation, its hover data and its focus data apart). Under less motion
///   than full no fade runs.
/// - The part is drawn in its look at the state now. For each property the
///   drawn value is the weighted sum over the states [`fade_states`] gives:
///   the first fade of the list that is not [`layered`](Self::layered),
///   [`runs`](Self::runs) and names the property in
///   [`properties`](Self::properties) gives `mix(look(A), look(B),
///   curve(o))`, `(A, B)` the states [`ends`](Self::ends) gives for the
///   state now; then each layered fade that runs and names it, in list
///   order, replaces every look `look(X)` so read by `mix(look(A), look(B),
///   curve(o))`, `(A, B) = ends(X)`. A connector selects no fade and forms
///   no weight itself. A check box's or radio button's indicator, its fill
///   and its line, is drawn from [`indicator_passes`] and a scroll bar
///   handle's line from [`scrollbar_thumb_line_states`], in place of
///   [`fade_states`].
/// - Mixed: a colour by the premultiplied colour mix in gamma-encoded sRGB,
///   Breeze's own (kde-more.md K199, measured: `KColorUtils::mix`
///   premultiplied; `windows-11` states fades of a button's fill too, and how
///   WinUI mixes the two colours was not measured),
///   [`Color::mix_weighted_srgb`] over the states and weights
///   [`fade_states`] gives (for two, [`Color::mix_srgb`]), never in linear
///   light or another colour space; a number linearly; a line per side, its width a number and its colour a colour; an end with
///   no line or no fill is the other end's at alpha 0, a line at the other
///   end's width. What is neither (a line's alignment or dash, a gradient
///   against a colour, lists of unequal length) is `look(S)`'s at once. The
///   focus indicator of `look(X)` is the part's `focus` there where its
///   trigger shows it at X; an end that shows none is the other end's with
///   every colour's alpha times the weight; two different indicators are
///   `look(S)`'s at once.
/// - Every change no running fade covers is at once.
/// - A transition whose timing the connector cannot map follows the rule of
///   a part's transition for an unmappable curve, fade by fade: no curve is
///   made up, the connector reports it, and one that reports by notes draws
///   that fade's changes at once.
///
/// A connector calls [`is_on`](Self::is_on), [`runs`](Self::runs),
/// [`start`](Self::start), [`ends`](Self::ends) and [`fade_states`] (for a
/// check box's or radio button's indicator, its fill and its line,
/// [`indicator_passes`], for a scroll bar handle's line
/// [`scrollbar_thumb_line_states`], in its place), sums colours with
/// [`Color::mix_weighted_srgb`], and derives no state of its own: they read
/// `FOCUS_VISIBLE` as `FOCUSED` too, as rule evaluation does.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(deny_unknown_fields)
)]
pub struct FlagFade<P = PartStated> {
    /// The fade is on while the state holds any of these flags …
    pub flags: WidgetState,
    /// … and none of these.
    pub unless: WidgetState,
    /// The properties it draws ([`PartStated::FILL`], [`PartStated::STROKE`],
    /// …; an icon's [`IconStated::COLOR`], …).
    pub properties: P,
    /// Which way it is drawn.
    pub drawn: FadeDrawn,
    /// The time, the delay and the curve of its progress.
    pub transition: Transition,
    /// Whether it is layered: it does not compete for the first fade that
    /// runs, and while it runs every look read for its properties is itself
    /// mixed between the two states [`ends`](Self::ends) gives for that
    /// look's state ([`fade_states`]). In a theme file optional, written
    /// only where true.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "crate::serial::is_default")
    )]
    pub layered: bool,
    /// Whether it restarts instead of turning round: turning on it starts
    /// from 0, turning off from 1 ([`start`](Self::start)). In a theme file
    /// optional, written only where true.
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "crate::serial::is_default")
    )]
    pub restarts: bool,
}

impl<P> FlagFade<P> {
    /// A fade of these fields, neither [`layered`](Self::layered) nor
    /// [`restarts`](Self::restarts).
    #[must_use]
    pub const fn new(
        flags: WidgetState,
        unless: WidgetState,
        properties: P,
        drawn: FadeDrawn,
        transition: Transition,
    ) -> Self {
        Self {
            flags,
            unless,
            properties,
            drawn,
            transition,
            layered: false,
            restarts: false,
        }
    }

    /// This fade, [`layered`](Self::layered).
    #[must_use]
    pub const fn layered(mut self) -> Self {
        self.layered = true;
        self
    }

    /// This fade, [`restarts`](Self::restarts).
    #[must_use]
    pub const fn restarting(mut self) -> Self {
        self.restarts = true;
        self
    }

    /// The progress to go on from where [`is_on`](Self::is_on) has just
    /// changed to `on`, the progress at `progress`: `progress` for a fade
    /// that turns round; 0 turning on and 1 turning off for one that
    /// [`restarts`](Self::restarts).
    #[must_use]
    pub fn start(&self, on: bool, progress: f32) -> f32 {
        match (self.restarts, on) {
            (false, _) => progress,
            (true, true) => 0.0,
            (true, false) => 1.0,
        }
    }

    /// Whether the fade is on at `state`: the state holds any of
    /// [`flags`](Self::flags) and none of [`unless`](Self::unless), a
    /// `FOCUS_VISIBLE` in `state` counting as `FOCUSED` too.
    #[must_use]
    pub fn is_on(&self, state: WidgetState) -> bool {
        let state = focus_implied(state);
        state.intersects(self.flags) && !state.intersects(self.unless)
    }

    /// Whether the fade is drawn now, its progress at `progress` (0 off, 1
    /// on) and it [on](Self::is_on) or not: while the progress has not
    /// reached the end it runs towards, and only the way
    /// [`drawn`](Self::drawn) names (a [`Leaving`](FadeDrawn::Leaving) fade
    /// while it goes off, an [`Entering`](FadeDrawn::Entering) one while it
    /// comes on, [`Both`](FadeDrawn::Both) either way); the other way is at
    /// once. A fade of 0 ms, or whose progress is not a number, is never
    /// drawn.
    #[must_use]
    pub fn runs(&self, on: bool, progress: f32) -> bool {
        if self.transition.duration_ms == 0 {
            return false;
        }
        match (self.drawn, on) {
            (FadeDrawn::Leaving, true) | (FadeDrawn::Entering, false) => false,
            (_, true) => progress < 1.0,
            (_, false) => progress > 0.0,
        }
    }

    /// The states `(A, B)` whose looks the fade mixes at `state`, from A at
    /// progress 0 to B at 1: [`Both`](FadeDrawn::Both), the state without
    /// and with [`flags`](Self::flags); [`Leaving`](FadeDrawn::Leaving), the
    /// state itself and the state with them;
    /// [`Entering`](FadeDrawn::Entering), the state without them and the
    /// state itself. `state` is first taken with `FOCUSED` where it holds
    /// `FOCUS_VISIBLE`; taking `FOCUSED` away takes `FOCUS_VISIBLE` with it,
    /// and adding `FOCUS_VISIBLE` adds `FOCUSED`. The part's exclusive state
    /// groups apply where it is queried at A and B.
    #[must_use]
    pub fn ends(&self, state: WidgetState) -> (WidgetState, WidgetState) {
        let now = focus_implied(state);
        let without = now.difference(self.flags);
        let without = if without.contains(WidgetState::FOCUSED) {
            without
        } else {
            without.difference(WidgetState::FOCUS_VISIBLE)
        };
        let with = focus_implied(now | self.flags);
        match self.drawn {
            FadeDrawn::Both => (without, with),
            FadeDrawn::Leaving => (now, with),
            FadeDrawn::Entering => (without, now),
        }
    }
}

/// The states whose looks are summed, each by its weight, to draw `property`
/// of a part with `fades` at `state` (spec §2.5, R13). `property` is one
/// property bit ([`PartStated::FILL`], [`IconStated::COLOR`], …): a call per
/// property, as two properties named by different fades mix differently;
/// `None` where `property` holds no bit or more than one. `drawn[i]` is
/// `Some(curve(o))` where fade `i` [`runs`](FlagFade::runs), else `None`; a
/// missing entry reads as `None`.
///
/// The result starts as `[(S, 1)]`, S `state` taken with `FOCUSED` where it
/// holds `FOCUS_VISIBLE`. The first fade that is not
/// [`layered`](FlagFade::layered), is `Some(c)` and names `property` (holds
/// its bit) replaces it by `[(A, 1 - c), (B, c)]`, `(A, B) = ends(S)`; then
/// each layered fade that is `Some(c)` and names it, in list order, replaces
/// every `(X, w)` by `(A, w * (1 - c))` and `(B, w * c)`, `(A, B) =
/// ends(X)`. The weights sum to 1. The connector reads the property at each
/// state through the part's query and sums by weight: a colour with
/// [`Color::mix_weighted_srgb`] (premultiplied, in gamma-encoded sRGB), a
/// number as it is. On `None` the connector draws the part's look at
/// `state`, at weight 1, as [`indicator_passes`] and
/// [`scrollbar_thumb_line_states`] fall back.
///
/// For the fill and the line of a check box's or radio button's indicator a
/// connector calls [`indicator_passes`], for a scroll bar handle's line
/// [`scrollbar_thumb_line_states`], in place of this function.
#[must_use]
pub fn fade_states<P>(
    fades: &[FlagFade<P>],
    state: WidgetState,
    property: P,
    drawn: &[Option<f32>],
) -> Option<Vec<(WidgetState, f32)>>
where
    P: Copy + Default + PartialEq + std::ops::BitAnd<Output = P> + Into<u32>,
{
    if property.into().count_ones() != 1 {
        return None;
    }
    let names = |fade: &FlagFade<P>| (fade.properties & property) != P::default();
    let curve = |index: usize| drawn.get(index).copied().flatten();
    let now = focus_implied(state);
    let first = fades
        .iter()
        .enumerate()
        .filter(|(_, fade)| !fade.layered && names(fade))
        .find_map(|(index, fade)| curve(index).map(|c| (fade, c)));
    let mut states = match first {
        Some((fade, c)) => {
            let (a, b) = fade.ends(now);
            vec![(a, 1.0 - c), (b, c)]
        }
        None => vec![(now, 1.0)],
    };
    for (index, fade) in fades.iter().enumerate() {
        if !fade.layered || !names(fade) {
            continue;
        }
        let Some(c) = curve(index) else {
            continue;
        };
        states = states
            .into_iter()
            .flat_map(|(x, w)| {
                let (a, b) = fade.ends(x);
                [(a, w * (1.0 - c)), (b, w * c)]
            })
            .collect();
    }
    Some(states)
}

/// One pass of the painting of a check box's or radio button's indicator
/// ([`indicator_passes`]): the fill, then the line over it.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct IndicatorPass {
    /// What the pass lays first; `None` where it lays its line alone.
    pub fill: Option<IndicatorFill>,
    /// The line the pass lays over its fill: the sum of
    /// [`PartStated::STROKE`]'s looks at these states, each by its weight,
    /// its colour by [`Color::mix_weighted_srgb`] and its width as a number.
    /// It lies where the part's own line lies: the lines of all passes lie
    /// on one path.
    pub line: Vec<(WidgetState, f32)>,
    /// The number the alpha of the pass's fill and the alpha of its line are
    /// each multiplied by; 1 in the first pass.
    pub opacity: f32,
}

/// The fill of one pass of an indicator's painting ([`IndicatorPass`]).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum IndicatorFill {
    /// The indicator's fill: the sum of [`PartStated::FILL`]'s looks at
    /// these states, each by its weight, mixed as [`FlagFade`] says. It ends
    /// where the indicator stroke's [`StrokeAlign`](crate::StrokeAlign) says.
    Looks(Vec<(WidgetState, f32)>),
    /// The line's colour laid as a fill: the sum of the colours of
    /// [`PartStated::STROKE`]'s looks at `states`, each by its weight, by
    /// [`Color::mix_weighted_srgb`], its alpha times `alpha`, in the
    /// indicator's shape. It ends where [`Looks`](Self::Looks) ends.
    LineColor {
        /// The states whose line colours are summed, with their weights.
        states: Vec<(WidgetState, f32)>,
        /// The alpha the colour is laid at, before the pass's opacity.
        alpha: f32,
    },
}

/// The passes that paint the fill and the line of a check box's or radio
/// button's indicator with `fades` at `state`, in order (spec §2.5, R13,
/// "How a stated indicator transition is drawn"); a connector calls it in
/// place of [`fade_states`] for the indicator's fill and line, at rest as in
/// a fade, and forms no weight of them itself.
///
/// For each pass the connector lays the fill and then the line, each over
/// what is drawn so far by source-over in gamma-encoded sRGB, the alpha of
/// each colour times the pass's [`opacity`](IndicatorPass::opacity). The two
/// are laid one after the other, not as one group at that opacity. Every fill
/// of a pass ends where the [`StrokeAlign`](crate::StrokeAlign) of the
/// indicator's stroke says: under the whole line at `Inside`, at the line's
/// centre line at `Center`, at its inner edge at `Outside`; the line lies at
/// one place at all three. A line laid again shows on the pixels it covers
/// partly, the corners of a box and the ring of a radio button: no pass may
/// be left out as a repetition. The check mark or the dot is drawn over the
/// last pass.
///
/// Where it was measured against KDE (kde-more.md K208, K319, K351): the
/// settled unchecked look at scales 1, 1.25, 1.5, 1.75 and 2, 0 steps over
/// the whole indicator; the settled checked look at the same scales, 0 steps
/// on the line's columns of the probe's row; the line while the check fade
/// runs within 1 8-bit step at 1.25 and 1.75 and within 1 at 1.5 but for one
/// column of 3; at scales 1 and 2 within 1 step on the check box's line and 3
/// on the radio button's; on a disabled box at scale 1 within 2, its fade the
/// enabled box's. K351 compared KDE with this rule as its probe draws it, not
/// with this function's output. Not measured: a disabled box at a fractional
/// scale.
///
/// `check` is `Some((flag, c))` exactly while the indicator's check
/// transition runs between the state without `flag` (`CHECKED` or
/// `INDETERMINATE`) and the state with it, `c` the transition's curve of its
/// progress towards on (0 unchecked, 1 on), the value the mark or the dot is
/// drawn with; `None` otherwise, and between checked and partially checked,
/// which change at once. `fades` and `drawn` as [`fade_states`] takes them;
/// `checked_fill_alpha` and `hover_line_over` the widget's own
/// ([`CheckboxWidget::checked_fill_alpha`](crate::CheckboxWidget::checked_fill_alpha),
/// [`CheckboxWidget::hover_line_over`](crate::CheckboxWidget::hover_line_over),
/// [`RadioWidget::checked_fill_alpha`](crate::RadioWidget::checked_fill_alpha),
/// [`RadioWidget::hover_line_over`](crate::RadioWidget::hover_line_over)).
///
/// The weights of every list sum to 1; states that become equal are one
/// entry, their weights added, and a state whose weight is 0 is left out where
/// another remains. `off(X)` is the state `X` without `CHECKED`
/// and `INDETERMINATE`; a state is *hovered* that holds `HOVER` and not
/// `DISABLED`.
///
/// 1. `now` is `state` with `FOCUSED` where it holds `FOCUS_VISIBLE`; `L`
///    and `G` are [`fade_states`] of [`PartStated::STROKE`] and of
///    [`PartStated::FILL`] at `now`.
/// 2. The line `N`. Settled, where `check` is `None` or `c` is not finite,
///    it is `L`. In the transition, `c` clamped to `0.0..=1.0`: where `now`
///    is hovered and `L` is the single state `now` (no fade runs for the
///    line), `[(off(now - HOVER), 1 - c), (now, c)]`, else `L`; then every
///    state of it that is not hovered is replaced by its `off`, as under the
///    hover line lies the unchecked line while the check fades.
/// 3. The layer's opacity `a`: 0 unless `checked_fill_alpha` is `Some(α)`,
///    `0 < α <= 1`; then `c` in the transition, and settled 1 where `now`
///    holds `CHECKED` or `INDETERMINATE`, else 0.
/// 4. The hover line. Where `hover_line_over` is `Some(true)`, `h` is the
///    summed weight of the hovered states of `N`, `over` those states, their
///    weights divided by `h`, and `under` is `N` with every hovered state
///    `X` replaced by `X - HOVER`, in the transition by `off(X - HOVER)`.
///    Else `h` is 0 and `under` is `N`.
/// 5. The first fill: settled, `G`. In the transition, with such an `α`, `G`
///    with every `X` replaced by `off(X)`; without one, every `(X, w)` of
///    `G` as `(off(X), w * (1 - c))` and `(off(X) | flag, w * c)`.
/// 6. The passes: the first fill ([`IndicatorFill::Looks`]) and `under`, at
///    opacity 1. Where `a > 0`, `under` again at opacity `a`, in the
///    transition over an [`IndicatorFill::LineColor`] of `alpha` `α` whose
///    `states` are `under` with every `X` replaced by `off(X - HOVER) |
///    flag`; settled it has no fill, as the first is the checked one. Where
///    `h > 0`, `over` without a fill, at opacity `h`.
#[must_use]
pub fn indicator_passes(
    fades: &[FlagFade],
    state: WidgetState,
    check: Option<(WidgetState, f32)>,
    drawn: &[Option<f32>],
    checked_fill_alpha: Option<f32>,
    hover_line_over: Option<bool>,
) -> Vec<IndicatorPass> {
    const ON: WidgetState = WidgetState::CHECKED.union(WidgetState::INDETERMINATE);
    let off = |x: WidgetState| x.difference(ON);
    let hovered =
        |x: WidgetState| x.contains(WidgetState::HOVER) && !x.contains(WidgetState::DISABLED);
    let now = focus_implied(state);
    let faded =
        |property| fade_states(fades, now, property, drawn).unwrap_or_else(|| vec![(now, 1.0)]);
    let check = check
        .filter(|(_, c)| c.is_finite())
        .map(|(flag, c)| (flag, c.clamp(0.0, 1.0)));
    let alpha = checked_fill_alpha.filter(|&alpha| alpha > 0.0 && alpha <= 1.0);

    let line = match (check, faded(PartStated::STROKE)) {
        (None, line) => merged(line),
        (Some((_, c)), line) => {
            let alone = matches!(line.as_slice(), [(x, _)] if *x == now);
            let line = if hovered(now) && alone {
                vec![(now.difference(WidgetState::HOVER), 1.0 - c), (now, c)]
            } else {
                line
            };
            merged(
                line.into_iter()
                    .map(|(x, w)| if hovered(x) { (x, w) } else { (off(x), w) }),
            )
        }
    };
    let (under, over, hover) = if hover_line_over == Some(true) {
        let over: Vec<_> = line.iter().copied().filter(|&(x, _)| hovered(x)).collect();
        let hover: f32 = over.iter().map(|(_, w)| w).sum();
        let under = merged(line.into_iter().map(|(x, w)| {
            let without = x.difference(WidgetState::HOVER);
            match (hovered(x), check) {
                (false, _) => (x, w),
                (true, None) => (without, w),
                (true, Some(_)) => (off(without), w),
            }
        }));
        (under, over, hover)
    } else {
        (line, Vec::new(), 0.0)
    };
    let fill = faded(PartStated::FILL);
    let fill = match (check, alpha) {
        (None, _) => merged(fill),
        (Some(_), Some(_)) => merged(fill.into_iter().map(|(x, w)| (off(x), w))),
        (Some((flag, c)), None) => merged(
            fill.into_iter()
                .flat_map(|(x, w)| [(off(x), w * (1.0 - c)), (off(x) | flag, w * c)]),
        ),
    };
    let layer = match (alpha, check) {
        (None, _) => None,
        (Some(_), None) => now.intersects(ON).then_some((None, 1.0)),
        (Some(alpha), Some((flag, c))) => (c > 0.0).then(|| {
            let states = merged(
                under
                    .iter()
                    .map(|&(x, w)| (off(x.difference(WidgetState::HOVER)) | flag, w)),
            );
            (Some(IndicatorFill::LineColor { states, alpha }), c)
        }),
    };

    let mut passes = vec![IndicatorPass {
        fill: Some(IndicatorFill::Looks(fill)),
        line: under.clone(),
        opacity: 1.0,
    }];
    if let Some((fill, opacity)) = layer {
        passes.push(IndicatorPass {
            fill,
            line: under,
            opacity,
        });
    }
    if hover > 0.0 {
        passes.push(IndicatorPass {
            fill: None,
            line: over.into_iter().map(|(x, w)| (x, w / hover)).collect(),
            opacity: hover,
        });
    }
    passes
}

/// `states` with the equal ones one entry, their weights added, each where
/// it stood first, and those of weight 0 left out where another remains.
fn merged(states: impl IntoIterator<Item = (WidgetState, f32)>) -> Vec<(WidgetState, f32)> {
    let mut merged: Vec<(WidgetState, f32)> = Vec::new();
    for (state, weight) in states {
        match merged.iter_mut().find(|(x, _)| *x == state) {
            Some((_, sum)) => *sum += weight,
            None => merged.push((state, weight)),
        }
    }
    if merged.iter().any(|&(_, weight)| weight != 0.0) {
        merged.retain(|&(_, weight)| weight != 0.0);
    }
    merged
}

/// The states whose stroke looks draw a scroll bar handle's line with `fades`
/// at `state`, each with its weight (spec §2.5, R13, "How a scroll bar
/// handle's line is drawn"); a connector calls it in place of [`fade_states`]
/// for the handle's line and forms no weight of that line itself.
///
/// `fades` and `drawn` as [`fade_states`] takes them; `idle_line_weight` the
/// widget's own
/// ([`ScrollbarWidget::idle_line_weight`](crate::ScrollbarWidget::idle_line_weight)).
///
/// 1. `L` is [`fade_states`] of [`PartStated::STROKE`] at `state`, or
///    `[(state, 1)]` where that is `None`.
/// 2. Where `idle_line_weight` is `Some(k)`, `0 <= k <= 1`, and a state of
///    `L` is idle (holds `UNFOCUSED_VIEW` and neither `HOVER` nor
///    `PRESSED`): the weight of every idle state is multiplied by `k`, and
///    every weight is divided by the sum of the weights so formed; else, or
///    where that sum is not a finite number above 0, the result is `L`
///    unchanged.
///
/// The weights sum to 1. The connector sums the stroke looks at these states
/// by weight, the colour by [`Color::mix_weighted_srgb`], the width as a
/// number.
#[must_use]
pub fn scrollbar_thumb_line_states(
    fades: &[FlagFade],
    state: WidgetState,
    drawn: &[Option<f32>],
    idle_line_weight: Option<f32>,
) -> Vec<(WidgetState, f32)> {
    let line = fade_states(fades, state, PartStated::STROKE, drawn)
        .unwrap_or_else(|| vec![(focus_implied(state), 1.0)]);
    let Some(k) = idle_line_weight.filter(|&k| (0.0..=1.0).contains(&k)) else {
        return line;
    };
    let idle = |x: WidgetState| {
        x.contains(WidgetState::UNFOCUSED_VIEW)
            && !x.intersects(WidgetState::HOVER | WidgetState::PRESSED)
    };
    if !line.iter().any(|&(x, _)| idle(x)) {
        return line;
    }
    let weighed: Vec<_> = line
        .iter()
        .map(|&(x, w)| if idle(x) { (x, w * k) } else { (x, w) })
        .collect();
    let sum: f32 = weighed.iter().map(|(_, w)| w).sum();
    if !sum.is_finite() || sum <= 0.0 {
        return line;
    }
    weighed.into_iter().map(|(x, w)| (x, w / sum)).collect()
}

/// `state` with `FOCUSED` where it holds `FOCUS_VISIBLE` (rule evaluation's
/// step 0).
fn focus_implied(state: WidgetState) -> WidgetState {
    if state.contains(WidgetState::FOCUS_VISIBLE) {
        state | WidgetState::FOCUSED
    } else {
        state
    }
}

/// Which way a [`FlagFade`] is drawn; the other way changes at once.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// no `Default`: the type stands only in a stated fade, where a default would be an invented value
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum FadeDrawn {
    /// Both ways: the look without the flags mixed with the look with them.
    Both,
    /// Only as the fade goes off: the look at the state shown mixed with the
    /// look with the flags, so that it comes at once and leaves over the
    /// transition.
    Leaving,
    /// Only as the fade comes on: the look without the flags mixed with the
    /// look at the state shown, so that it comes over the transition and
    /// leaves at once.
    Entering,
}

/// The resolved visual style of a single drawn widget part.
///
/// Always check [`stated`](Self::stated) before reading non-`Option` fields:
/// a property whose bit is clear is not stated by the theme (it holds a
/// neutral default, and connectors keep their toolkit's own value). For
/// `Option` fields with a `stated` bit (`shadows`, `focus`, `ripple`,
/// `transition`, `fades`), a set bit with `None` means the theme explicitly states
/// "none" (for example, no shadow).
///
/// # State provenance (`from_state`)
///
/// Querying a state without a dedicated rule returns the resting value, which
/// can look identical to a rule that explicitly sets that same value.
/// [`from_state`](Self::from_state) tells the two apart:
///
/// - With default queries ([`StyleQuery::asked`] empty), a property's
///   `from_state` bit is set when a rule with non-empty required states wrote
///   it (a rule matching only by variant, size, surface, position, or
///   orientation clears the bit). The bit does not say which flag's rule
///   wrote the value: `indicator(CHECKED | HOVER)` has `FILL` set by the
///   `CHECKED` rule.
/// - With [`StyleQuery::asking`], a matching rule that requires *every* asked
///   flag sets the bit, one that requires other states leaves it, and one
///   without required states clears it: the bit says that the theme states
///   the property for the asked flags in this query.
///
/// A connector that keeps its own treatment of one flag `S` (a pressed fill,
/// a hover outline, a disabled fade) on a part it draws at the state `Q` asks
/// two queries:
/// - the part's query with `S` as its only state flag
///   (`indicator(HOVER).from_state`): a rule for `S` states the property for
///   every combination with `S`;
/// - the part's own query asking `S`
///   (`indicator(StyleQuery::new(DISABLED | CHECKED).asking(DISABLED)).from_state`):
///   a rule that requires `S` together with other flags of `Q` states it for
///   that combination.
///
/// Where the property's bit is set in either, the theme's value (the own
/// query's) is drawn; where it is clear in both, the theme states nothing for
/// `S` and the toolkit's own treatment stays, as for an unstated property.
///
/// [`StyleQuery::asked`]: crate::StyleQuery::asked
/// [`StyleQuery::asking`]: crate::StyleQuery::asking
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct PartStyle {
    /// The fill.
    pub fill: Paint, // 24 B
    /// The outline.
    pub stroke: Stroke, // 24 B
    /// The corners.
    pub corners: Corners, // 24 B
    /// The shadows, in the source's order, the first layer on top (CSS `box-shadow`); `None` with
    /// the bit set states that there are none.
    pub shadows: Option<Arc<[ShadowLayer]>>, // 16 B
    /// The opacity, `0.0..=1.0`.
    pub opacity: f32, // 4 B  (default 1.0)
    /// The transform.
    pub transform: Transform, // 28 B
    /// The space between the stroke's inner edge and the content.
    pub padding: Edges, // 16 B  between the stroke's inner edge and the content, as 0.7.2's padding
    /// The space around the part.
    pub margin: Edges, // 16 B
    /// The smallest `[width, height]`; `None` where no floor is stated.
    pub min_size: [Option<f32>; 2], // 16 B [width, height]
    /// The largest `[width, height]`; `None` where no ceiling is stated.
    pub max_size: [Option<f32>; 2], // 16 B [width, height]
    /// The focus indicator.
    pub focus: Option<Arc<FocusIndicator>>, // 8 B
    /// The touch ripple.
    pub ripple: Option<Arc<RippleSpec>>, // 8 B
    /// The transition between states. How a colour is mixed on the way is
    /// stated only for a part's fades ([`FlagFade`]'s premultiplied mix);
    /// under a transition alone a connector mixes as its toolkit animates
    /// (the toolkit's own). A part the platform changes at once has a
    /// transition of 0 ms. `None` is where no source states one: the
    /// toolkit's own; only where [`stated`](Self::stated) has
    /// [`PartStated::TRANSITION`] set does it say that there is none, which
    /// is at once too.
    pub transition: Option<Transition>, // 28 B
    /// The fades that follow state flags, in order, drawn as [`FlagFade`]
    /// says; `transition` stays for a reader that draws no fades. Stated at
    /// the part's base and read with no state flag: a rule that requires a
    /// state does not state them. `None` with the bit set states that there
    /// are none: the part is still drawn by its fades, every change at once.
    /// [`stated_fades`](Self::stated_fades) reads both.
    pub fades: Option<Arc<[FlagFade]>>, // 16 B
    /// How far inside the outline the stroke's centre line lies, in logical
    /// pixels; `None`: half the stroke's width. Paint only: layout, the
    /// margin and the padding (counted the stroke's width inside the outline)
    /// do not read it. One value for every side, a complex stroke's too; a
    /// rule that changes the stroke's width and not its inset keeps the
    /// inset. Read only where a stroke is drawn: with no stroke it places
    /// nothing. A fade does not name it (refused): each
    /// look's stroke lies at that look's inset.
    pub stroke_inset: Option<f32>, // 8 B
    /// Where the fill and the stroke are cut; `None`: nowhere, a stroke's
    /// band that reaches outside the outline drawn whole. Paint only, as
    /// `stroke_inset`.
    pub clip: Option<PartClip>, // 1 B
    /// The pointer cursor.
    pub cursor: Cursor, // 1 B
    /// Which properties the theme states.
    pub stated: PartStated, // 4 B  which properties the theme states
    /// Which properties got their value from a rule that requires a state
    /// flag of the query; for a query asking about flags, which the theme
    /// states for them.
    pub from_state: PartStated, // 4 B
} // Total <= 264 B (264 B as laid out by rustc 1.100, `from_state`, `fades`, `stroke_inset` and `clip` included; 256 B until `stroke_inset`); zero heap allocation on Clone.

impl Default for PartStyle {
    fn default() -> Self {
        Self {
            fill: Paint::None,
            stroke: Stroke::None,
            corners: Corners::NONE,
            shadows: None,
            opacity: 1.0,
            transform: Transform::IDENTITY,
            padding: Edges::ZERO,
            margin: Edges::ZERO,
            min_size: [None, None],
            max_size: [None, None],
            focus: None,
            ripple: None,
            transition: None,
            fades: None,
            stroke_inset: None,
            clip: None,
            cursor: Cursor::Default,
            stated: PartStated::default(),
            from_state: PartStated::default(),
        }
    }
}

impl PartStyle {
    /// The fades the part is drawn by ([`FlagFade`]): `Some` where the theme
    /// states [`fades`](Self::fades), the stated bit deciding, an empty list
    /// where it states none (every change at once, `transition` not read);
    /// `None` where it states nothing, and the part is drawn by its
    /// `transition`.
    #[must_use]
    pub fn stated_fades(&self) -> Option<&[FlagFade]> {
        self.stated
            .contains(PartStated::FADES)
            .then(|| self.fades.as_deref().unwrap_or_default())
    }
}

/// One bit per `PartStyle` property the theme states; `padding` and `margin` have one bit per side.
/// `min_size` and `max_size` need none: each dimension is its own `Option`. A size its source gives as exact
/// (a check box's indicator, a row's height) is stated as `min_size` and `max_size` equal in that dimension;
/// a floor is `min_size` alone.
/// For the other `Option`-typed properties (`shadows`, `focus`, `ripple`, `transition`, `fades`) the bit tells two
/// meanings of `None` apart: bit clear, the theme states nothing and the toolkit's own applies; bit set, the
/// theme states that the part has none. An empty shadow list is not used. The same holds for the `Option`
/// fields of `TextStyle` and `IconStyle`.
///
/// In [`PartStyle::from_state`] the type has two bits more,
/// [`MIN_SIZE`](Self::MIN_SIZE) and [`MAX_SIZE`](Self::MAX_SIZE), one each
/// for both dimensions: a rule that requires a state wrote that size (a
/// hover thickness). They are never set in [`PartStyle::stated`], where each
/// dimension's `Option` says whether it is stated.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct PartStated(u32);

impl PartStated {
    /// `fill` is stated.
    pub const FILL: Self = Self(1 << 0);
    /// `stroke` is stated.
    pub const STROKE: Self = Self(1 << 1);
    /// `corners` is stated.
    pub const CORNERS: Self = Self(1 << 2);
    /// `shadows` is stated.
    pub const SHADOWS: Self = Self(1 << 3);
    /// `opacity` is stated.
    pub const OPACITY: Self = Self(1 << 4);
    /// `transform` is stated.
    pub const TRANSFORM: Self = Self(1 << 5);
    /// `padding.top` is stated.
    pub const PADDING_TOP: Self = Self(1 << 6);
    /// `padding.right` is stated.
    pub const PADDING_RIGHT: Self = Self(1 << 7);
    /// `padding.bottom` is stated.
    pub const PADDING_BOTTOM: Self = Self(1 << 8);
    /// `padding.left` is stated.
    pub const PADDING_LEFT: Self = Self(1 << 9);
    /// `margin.top` is stated.
    pub const MARGIN_TOP: Self = Self(1 << 10);
    /// `margin.right` is stated.
    pub const MARGIN_RIGHT: Self = Self(1 << 11);
    /// `margin.bottom` is stated.
    pub const MARGIN_BOTTOM: Self = Self(1 << 12);
    /// `margin.left` is stated.
    pub const MARGIN_LEFT: Self = Self(1 << 13);
    /// `focus` is stated.
    pub const FOCUS: Self = Self(1 << 14);
    /// `ripple` is stated.
    pub const RIPPLE: Self = Self(1 << 15);
    /// `transition` is stated.
    pub const TRANSITION: Self = Self(1 << 16);
    /// `cursor` is stated.
    pub const CURSOR: Self = Self(1 << 17);
    /// `min_size` was written by a rule that requires a state, either
    /// dimension: set only in `from_state`, never in `stated`.
    pub const MIN_SIZE: Self = Self(1 << 18);
    /// `max_size` was written by a rule that requires a state, either
    /// dimension: set only in `from_state`, never in `stated`.
    pub const MAX_SIZE: Self = Self(1 << 19);
    /// `fades` is stated.
    pub const FADES: Self = Self(1 << 20);
    /// `stroke_inset` is stated.
    pub const STROKE_INSET: Self = Self(1 << 21);
    /// `clip` is stated.
    pub const CLIP: Self = Self(1 << 22);
    /// Every bit, [`MIN_SIZE`](Self::MIN_SIZE) and
    /// [`MAX_SIZE`](Self::MAX_SIZE) included.
    pub const ALL: Self = Self((1 << 23) - 1);
}

bit_set!(PartStated, u32);

impl From<PartStated> for u32 {
    fn from(stated: PartStated) -> Self {
        stated.bits()
    }
}

/// The style of a part's text.
///
/// A property whose bit in [`stated`](Self::stated) is clear is not stated by
/// the theme. The bit of a property in [`from_state`](Self::from_state) says
/// what it says for [`PartStyle`]: for a query that asks about no flag, that a
/// rule requiring a state wrote the value; for a query asking about flags,
/// that the theme states it for them in this query; and a connector keeping
/// its own treatment of one flag asks the two queries described there.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct TextStyle {
    /// The font family.
    pub family: Arc<str>,
    /// The text colour.
    pub color: Color,
    /// The font size, in logical pixels.
    pub size_px: f32,
    /// The size in its source's unit, before `font_dpi`, whole-pixel
    /// rounding, and `text_scale`; `None` where the source gives none.
    ///
    /// It is what a display of the size shows and what an application
    /// re-derives the size from at its own DPI: `size_px` cannot give it back
    /// after rounding, nor tell a pixel size from a point size. It belongs to
    /// `size_px`: it has no [`TextStated`] bit and no [`TextProp`] of its own,
    /// and [`TextProp::SizePx`] clears it.
    ///
    /// [`TextProp`]: crate::TextProp
    /// [`TextProp::SizePx`]: crate::TextProp::SizePx
    pub defined_size: Option<FontSize>,
    /// The weight.
    pub weight: u16, // CSS 100..=900
    /// The slant.
    pub style: FontStyle, // Normal | Italic | Oblique
    /// The width.
    pub width: FontWidth, // OS/2 1..=9 (Normal = 5)
    /// The line height.
    pub line_height: f32, // logical px
    /// The letter spacing.
    pub letter_spacing: f32, // logical px
    /// The optical size axis value.
    pub optical_size: Option<f32>,
    /// How far below the centre of a box the baseline of this style's text
    /// lies before rounding, when the text is centred in the box, in logical
    /// pixels: half the face's ascent less half its descent, as the
    /// platform's text layout takes them. `None` where no source states it
    /// (the toolkit centres the text its own way). It belongs to the face and
    /// the size, as `defined_size` does: no [`TextStated`] bit; a prop of
    /// family, size, weight, style or width clears it, and a rule may restate
    /// it with [`TextProp::CentreBaseline`] after such a prop, where the
    /// metrics of the face it names are measured.
    ///
    /// The baseline is rounded once, in the window: for a box `H` high whose
    /// top lies `y` logical pixels down the window, at a scale `D`, its
    /// device row is `floor(D * (y + H / 2 + centre_baseline) + 1/2)`, a half
    /// going down the screen. Rounding `D * y` apart from the rest, as a box
    /// placed on its own device row does, can put it a row off.
    ///
    /// Where a text field states the box its text stands in, the field's text
    /// and its placeholder each state their distance from that box's centre,
    /// the text's the ascent less half the box's height, and the box's centre
    /// takes the place of the field's: the device row is
    /// `floor(D * (y + T + F / 2 + centre_baseline) + 1/2)`, `y` the field's
    /// top in the window, `T` the box's top in the field and `F` its height,
    /// rounded once in the window as above: see
    /// [`InputWidget::text_box_height`](crate::widgets::InputWidget::text_box_height).
    ///
    /// Across the box, where KDE's Qt starts the pen of a centred text is
    /// `fonts::qt_centred_pen_x` (behind the `text-width` feature), in
    /// logical pixels as here; for the other platforms no rule across is
    /// stated.
    ///
    /// [`TextProp::CentreBaseline`]: crate::TextProp::CentreBaseline
    pub centre_baseline: Option<f32>,
    /// What the platform adds between two lines of one paragraph, in whole
    /// logical pixels, negative where the lines overlap: `n` lines take
    /// `n * line_height + (n - 1) * line_gap`, the first line at the top.
    /// `None` where no source states it (the lines follow at `line_height`).
    /// It belongs to the face and the size, as `centre_baseline` does: no
    /// [`TextStated`] bit; a prop of family, size, weight, style or width
    /// clears it, and a rule may restate it with [`TextProp::LineGap`] after
    /// such a prop.
    ///
    /// [`TextProp::LineGap`]: crate::TextProp::LineGap
    pub line_gap: Option<f32>,
    /// The decoration line.
    pub decoration: TextDecoration,
    /// How the text blends with what lies below.
    pub blend_mode: BlendMode,
    /// A plate of this colour behind the text, over the fill of the part it
    /// stands on and under its glyphs: for each line of the text, as wide as
    /// the line's advance and as high as its line height, with square
    /// corners. `None`: no plate. WinUI draws one under a contrast theme
    /// (windows-rows.md W-154), and [`color`](Self::color) is then the colour
    /// that stands on the plate, not on the part's fill: where a toolkit
    /// cannot draw the plate, the text needs the colour the part's fill asks
    /// for.
    pub plate: Option<Color>,
    /// Which properties the theme states.
    pub stated: TextStated,
    /// Which properties got their value from a rule that requires a state
    /// flag of the query; for a query asking about flags, which the theme
    /// states for them.
    pub from_state: TextStated,
}

impl Default for TextStyle {
    fn default() -> Self {
        Self {
            family: Arc::from(""),
            color: Color::BLACK,
            size_px: 0.0,
            defined_size: None,
            weight: 400,
            style: FontStyle::Normal,
            width: FontWidth::NORMAL,
            line_height: 0.0,
            letter_spacing: 0.0,
            optical_size: None,
            centre_baseline: None,
            line_gap: None,
            decoration: TextDecoration::default(),
            blend_mode: BlendMode::Normal,
            plate: None,
            stated: TextStated::default(),
            from_state: TextStated::default(),
        }
    }
}

/// One bit per `TextStyle` property the theme states.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct TextStated(u16);

impl TextStated {
    /// `family` is stated.
    pub const FAMILY: Self = Self(1 << 0);
    /// `color` is stated.
    pub const COLOR: Self = Self(1 << 1);
    /// `size_px` is stated.
    pub const SIZE_PX: Self = Self(1 << 2);
    /// `weight` is stated.
    pub const WEIGHT: Self = Self(1 << 3);
    /// `style` is stated.
    pub const STYLE: Self = Self(1 << 4);
    /// `width` is stated.
    pub const WIDTH: Self = Self(1 << 5);
    /// `line_height` is stated.
    pub const LINE_HEIGHT: Self = Self(1 << 6);
    /// `letter_spacing` is stated.
    pub const LETTER_SPACING: Self = Self(1 << 7);
    /// `optical_size` is stated.
    pub const OPTICAL_SIZE: Self = Self(1 << 8);
    /// `decoration` is stated.
    pub const DECORATION: Self = Self(1 << 9);
    /// `blend_mode` is stated.
    pub const BLEND_MODE: Self = Self(1 << 10);
    /// `plate` is stated.
    pub const PLATE: Self = Self(1 << 11);
    /// Every property.
    pub const ALL: Self = Self((1 << 12) - 1);
}

bit_set!(TextStated, u16);

/// The properties of a text's face and size, which
/// [`TextStyle::centre_baseline`] and [`TextStyle::line_gap`] belong to: a
/// prop of any of them clears both.
pub(crate) const FACE_PROPS: TextStated = TextStated::FAMILY
    .union(TextStated::SIZE_PX)
    .union(TextStated::WEIGHT)
    .union(TextStated::STYLE)
    .union(TextStated::WIDTH);

/// A line drawn with text.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(deny_unknown_fields)
)]
pub struct TextDecoration {
    /// Which line.
    pub kind: DecorationKind,
    /// Its colour.
    pub color: Option<Color>, // None = inherit text color
    /// Its thickness, in logical pixels.
    pub thickness: Option<f32>, // None = font metric default
}

/// The line of a [`TextDecoration`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum DecorationKind {
    /// No line.
    #[default]
    None,
    /// A line under the text.
    Underline,
    /// A line through the text.
    LineThrough,
    /// A wavy line under the text.
    WavyUnderline,
}

/// The slant of a font.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum FontStyle {
    /// Upright.
    #[default]
    Normal,
    /// Italic.
    Italic,
    /// Oblique.
    Oblique,
}

/// A font size in the unit its source states: a preset's point or pixel
/// constant, or a `QFont` string's point or pixel size.
#[derive(Clone, Copy, Debug, PartialEq)]
// no `Default`: the type stands only in `Option` fields, where a default would be an invented value
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum FontSize {
    /// Typographic points (1/72 inch).
    Pt(f32),
    /// Logical pixels.
    Px(f32),
}

/// Points per inch: a point is 1/72 inch (0.7.2's `FontSize::to_logical_px`).
const POINTS_PER_INCH: f32 = 72.0;

impl FontSize {
    /// The size in logical pixels at `font_dpi`: `Pt(v)` is
    /// `v * font_dpi / 72`, `Px(v)` is `v` whatever the DPI.
    #[must_use]
    pub fn to_logical_px(self, font_dpi: f32) -> f32 {
        match self {
            Self::Pt(v) => v * font_dpi / POINTS_PER_INCH,
            Self::Px(v) => v,
        }
    }
}

/// The width class of a font, OpenType OS/2 `usWidthClass` `1..=9`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FontWidth(u16); // clamped to 1..=9; manual Default => Self::NORMAL (5)

/// The narrowest width class (OpenType OS/2 `usWidthClass`, 1 = ultra-condensed).
const FONT_WIDTH_MIN: u16 = 1;
/// The widest width class (OpenType OS/2 `usWidthClass`, 9 = ultra-expanded).
const FONT_WIDTH_MAX: u16 = 9;

impl FontWidth {
    /// The normal width class, 5 (OpenType OS/2 `usWidthClass`, medium).
    pub const NORMAL: Self = Self(5);

    /// The width class `width`, clamped to `1..=9`.
    #[must_use]
    pub const fn new(width: u16) -> Self {
        if width < FONT_WIDTH_MIN {
            Self(FONT_WIDTH_MIN)
        } else if width > FONT_WIDTH_MAX {
            Self(FONT_WIDTH_MAX)
        } else {
            Self(width)
        }
    }

    /// The width class, `1..=9`.
    #[must_use]
    pub const fn value(self) -> u16 {
        self.0
    }
}

impl Default for FontWidth {
    fn default() -> Self {
        Self::NORMAL
    }
}

/// The style of a part's icon.
///
/// A property whose bit in [`stated`](Self::stated) is clear is not stated by
/// the theme. The bit of a property in [`from_state`](Self::from_state) says
/// what it says for [`PartStyle`]: for a query that asks about no flag, that a
/// rule requiring a state wrote the value; for a query asking about flags,
/// that the theme states it for them in this query; and a connector keeping
/// its own treatment of one flag asks the two queries described there.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct IconStyle {
    /// The size, in logical pixels.
    pub size: f32,
    /// The colour.
    pub color: Color,
    /// The opacity, `0.0..=1.0`. One a rule states for `DISABLED` is the
    /// icon's whole fade: the widget's `disabled_opacity` does not fade it
    /// again, as it does not a disabled colour of its own. The step buttons
    /// of a number field alone are otherwise:
    /// [`InputWidget::step_arrow`](crate::widgets::InputWidget::step_arrow).
    pub opacity: f32,
    /// The symbol weight.
    pub weight: u16, // SF Symbols / Material Symbols weight (400 default)
    /// The rendering mode.
    pub rendering_mode: IconRenderingMode,
    /// The stroke width of a vector glyph.
    pub stroke_width: Option<f32>, // vector glyph stroke (e.g., checkmark)
    /// How the icon blends with what lies below.
    pub blend_mode: BlendMode,
    /// The fades that follow state flags, in order, drawn as [`FlagFade`]
    /// says, as a part's [`PartStyle::fades`] are: stated at the icon's base
    /// and read with no state flag; `None` with the bit set states that
    /// there are none. [`stated_fades`](Self::stated_fades) reads both.
    pub fades: Option<Arc<[FlagFade<IconStated>]>>,
    /// A plate of this colour behind an icon that stands as a glyph of a
    /// font, as [`TextStyle::plate`] behind a text: the icon's own square,
    /// over the part's fill and under the glyph. `None`: no plate.
    pub plate: Option<Color>,
    /// Which properties the theme states.
    pub stated: IconStated, // e.g. `SIZE` clear where no source states the glyph's size (issue #4 `Z3`)
    /// Which properties got their value from a rule that requires a state
    /// flag of the query; for a query asking about flags, which the theme
    /// states for them.
    pub from_state: IconStated,
}

impl Default for IconStyle {
    fn default() -> Self {
        Self {
            size: 0.0,
            color: Color::default(),
            opacity: 1.0,
            weight: 400,
            rendering_mode: IconRenderingMode::Monochrome,
            stroke_width: None,
            blend_mode: BlendMode::Normal,
            fades: None,
            plate: None,
            stated: IconStated::default(),
            from_state: IconStated::default(),
        }
    }
}

impl IconStyle {
    /// The fades the icon is drawn by ([`FlagFade`]), as
    /// [`PartStyle::stated_fades`] reads a part's: `Some` where the theme
    /// states [`fades`](Self::fades), an empty list where it states none;
    /// `None` where it states nothing.
    #[must_use]
    pub fn stated_fades(&self) -> Option<&[FlagFade<IconStated>]> {
        self.stated
            .contains(IconStated::FADES)
            .then(|| self.fades.as_deref().unwrap_or_default())
    }
}

/// One bit per `IconStyle` property the theme states.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct IconStated(u16);

impl IconStated {
    /// `size` is stated.
    pub const SIZE: Self = Self(1 << 0);
    /// `color` is stated.
    pub const COLOR: Self = Self(1 << 1);
    /// `opacity` is stated.
    pub const OPACITY: Self = Self(1 << 2);
    /// `weight` is stated.
    pub const WEIGHT: Self = Self(1 << 3);
    /// `rendering_mode` is stated.
    pub const RENDERING_MODE: Self = Self(1 << 4);
    /// `stroke_width` is stated.
    pub const STROKE_WIDTH: Self = Self(1 << 5);
    /// `blend_mode` is stated.
    pub const BLEND_MODE: Self = Self(1 << 6);
    /// `fades` is stated.
    pub const FADES: Self = Self(1 << 7);
    /// `plate` is stated.
    pub const PLATE: Self = Self(1 << 8);
    /// Every property.
    pub const ALL: Self = Self((1 << 9) - 1);
}

bit_set!(IconStated, u16);

impl From<IconStated> for u32 {
    fn from(stated: IconStated) -> Self {
        u32::from(stated.bits())
    }
}

/// How a symbol icon's layers are coloured.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum IconRenderingMode {
    /// One colour.
    #[default]
    Monochrome,
    /// One colour at layered opacities.
    Hierarchical,
    /// A colour per layer.
    Palette,
    /// The symbol's own colours.
    Multicolor,
    /// Every colour the icon would be drawn in becomes its grey,
    /// `(11 r + 16 g + 5 b) / 32` of the 8-bit sRGB values rounded down, the
    /// alpha kept (Qt's `qGray`; KDE's disabled icon). An icon painted in one
    /// colour is painted in the grey of that colour
    /// ([`icons::gray`](crate::icons::gray); the grey of a
    /// [`color`](IconStyle::color) that is stated as a grey already is
    /// itself); an icon in its own colours is drawn from
    /// [`icons::gray_icon`](crate::icons::gray_icon) of its data. Either is
    /// drawn at the style's [`opacity`](IconStyle::opacity) where that is
    /// stated.
    Grayscale,
    /// Every colour the icon would be drawn in is lightened channel by
    /// channel, each 8-bit sRGB red, green and blue value `v` becoming
    /// `⌊255 (v / 255)^(1 / 1.9)⌋`, the alpha kept (KDE's icon on a hovered
    /// or pressed auto-raised tool button). An icon painted in one colour is
    /// painted in the [`color`](IconStyle::color) as stated, which is the
    /// lightened colour already and is not lightened again; where no colour
    /// is stated, in [`icons::lightened`](crate::icons::lightened) of the
    /// colour it would take. An icon in its own colours is drawn from
    /// [`icons::lightened_icon`](crate::icons::lightened_icon) of its data.
    /// Either is drawn at the style's [`opacity`](IconStyle::opacity) where
    /// that is stated.
    Lightened,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_stated_bit_operators_and_not_masking() {
        let s = PartStated::FILL | PartStated::PADDING_LEFT;
        assert!(s.contains(PartStated::FILL));
        assert!(!s.contains(PartStated::FILL | PartStated::STROKE));
        assert!(s.intersects(PartStated::FILL | PartStated::STROKE));
        assert_eq!(s & PartStated::FILL, PartStated::FILL);
        assert_eq!(!s & s, PartStated::default());
        assert_eq!((!s).union(s), PartStated::ALL);
        assert_eq!((!PartStated::default()).bits(), PartStated::ALL.bits());
        assert_eq!((!PartStated::default()).bits() >> 23, 0);
        assert_eq!(PartStated::from_bits_truncate(u32::MAX), PartStated::ALL);
        let mut t = PartStated::default();
        t |= PartStated::CURSOR;
        t &= PartStated::CURSOR | PartStated::FOCUS;
        assert_eq!(t, PartStated::CURSOR);
        assert_eq!(s.difference(PartStated::FILL), PartStated::PADDING_LEFT);
        assert!(PartStated::default().is_empty());
        let all = [
            PartStated::FILL,
            PartStated::STROKE,
            PartStated::CORNERS,
            PartStated::SHADOWS,
            PartStated::OPACITY,
            PartStated::TRANSFORM,
            PartStated::PADDING_TOP,
            PartStated::PADDING_RIGHT,
            PartStated::PADDING_BOTTOM,
            PartStated::PADDING_LEFT,
            PartStated::MARGIN_TOP,
            PartStated::MARGIN_RIGHT,
            PartStated::MARGIN_BOTTOM,
            PartStated::MARGIN_LEFT,
            PartStated::FOCUS,
            PartStated::RIPPLE,
            PartStated::TRANSITION,
            PartStated::CURSOR,
            PartStated::MIN_SIZE,
            PartStated::MAX_SIZE,
            PartStated::FADES,
            PartStated::STROKE_INSET,
            PartStated::CLIP,
        ]
        .into_iter()
        .fold(PartStated::default(), |acc, b| acc | b);
        assert_eq!(all, PartStated::ALL);
    }

    #[test]
    fn text_and_icon_stated_not_masking() {
        assert_eq!(!TextStated::default(), TextStated::ALL);
        assert_eq!((!TextStated::BLEND_MODE).bits() >> 12, 0);
        assert_eq!(!IconStated::default(), IconStated::ALL);
        assert_eq!(
            !IconStated::SIZE,
            IconStated::ALL.difference(IconStated::SIZE)
        );
        let all = [
            IconStated::SIZE,
            IconStated::COLOR,
            IconStated::OPACITY,
            IconStated::WEIGHT,
            IconStated::RENDERING_MODE,
            IconStated::STROKE_WIDTH,
            IconStated::BLEND_MODE,
            IconStated::FADES,
            IconStated::PLATE,
        ]
        .into_iter()
        .fold(IconStated::default(), |acc, b| acc | b);
        assert_eq!(all, IconStated::ALL);
    }

    #[test]
    fn manual_defaults() {
        let part = PartStyle::default();
        assert_eq!(part.opacity, 1.0);
        assert_eq!(part.transform, Transform::IDENTITY);
        assert!(part.stated.is_empty());
        assert!(part.from_state.is_empty());
        let text = TextStyle::default();
        assert_eq!(text.weight, 400);
        assert_eq!(text.width, FontWidth::NORMAL);
        assert_eq!(text.color, Color::BLACK);
        assert_eq!(text.defined_size, None);
        let icon = IconStyle::default();
        assert_eq!(icon.opacity, 1.0);
        assert_eq!(icon.weight, 400);
        assert_eq!(FontWidth::default().value(), 5);
    }

    #[test]
    fn font_size_to_logical_px() {
        // 10 pt at 96 DPI: 10 × 96 / 72 = 13.333…; at 72 DPI the point is the pixel.
        assert!((FontSize::Pt(10.0).to_logical_px(96.0) - 40.0 / 3.0).abs() < 1e-5);
        assert_eq!(FontSize::Pt(10.0).to_logical_px(72.0), 10.0);
        assert_eq!(FontSize::Px(14.0).to_logical_px(96.0), 14.0);
        assert_eq!(FontSize::Px(14.0).to_logical_px(144.0), 14.0);
    }

    #[test]
    fn font_width_clamps() {
        assert_eq!(FontWidth::new(0).value(), 1);
        assert_eq!(FontWidth::new(1).value(), 1);
        assert_eq!(FontWidth::new(7).value(), 7);
        assert_eq!(FontWidth::new(9).value(), 9);
        assert_eq!(FontWidth::new(400).value(), 9);
    }

    /// A fade of `flags` unless `unless`, drawn `drawn`, over 100 ms.
    fn fade_of(flags: WidgetState, unless: WidgetState, drawn: FadeDrawn) -> FlagFade {
        FlagFade::new(
            flags,
            unless,
            PartStated::STROKE,
            drawn,
            Transition {
                duration_ms: 100,
                delay_ms: 0,
                timing: crate::motion::Timing::Linear,
            },
        )
    }

    /// A fade is on while the state holds a flag and no `unless` flag; `FOCUS_VISIBLE` alone turns
    /// a `FOCUSED` fade on and a `FOCUSED` `unless` off.
    #[test]
    fn a_fade_is_on_by_its_flags_focus_visible_counting_as_focused() {
        let focus = fade_of(WidgetState::FOCUSED, WidgetState::NONE, FadeDrawn::Both);
        assert!(focus.is_on(WidgetState::FOCUS_VISIBLE));
        assert!(focus.is_on(WidgetState::FOCUSED | WidgetState::HOVER));
        assert!(!focus.is_on(WidgetState::HOVER));
        let hover = fade_of(WidgetState::HOVER, WidgetState::FOCUSED, FadeDrawn::Both);
        assert!(hover.is_on(WidgetState::HOVER));
        assert!(!hover.is_on(WidgetState::HOVER | WidgetState::FOCUS_VISIBLE));
        let visible = fade_of(
            WidgetState::FOCUS_VISIBLE,
            WidgetState::NONE,
            FadeDrawn::Both,
        );
        assert!(!visible.is_on(WidgetState::FOCUSED));
        assert!(visible.is_on(WidgetState::FOCUSED | WidgetState::FOCUS_VISIBLE));
    }

    /// Taking `FOCUSED` away takes `FOCUS_VISIBLE` with it, so a keyboard focus fades from the
    /// unfocused look; adding `FOCUS_VISIBLE` adds `FOCUSED`; each way of drawing keeps the state
    /// itself at its end.
    #[test]
    fn a_fade_s_ends_are_normalised_states() {
        let tabbed = WidgetState::FOCUSED | WidgetState::FOCUS_VISIBLE;
        let focus = fade_of(WidgetState::FOCUSED, WidgetState::NONE, FadeDrawn::Both);
        assert_eq!(focus.ends(tabbed), (WidgetState::NONE, tabbed));
        assert_eq!(
            focus.ends(WidgetState::FOCUS_VISIBLE),
            (WidgetState::NONE, tabbed)
        );
        assert_eq!(
            focus.ends(WidgetState::HOVER),
            (
                WidgetState::HOVER,
                WidgetState::HOVER | WidgetState::FOCUSED
            )
        );
        let line = WidgetState::HOVER | WidgetState::PRESSED | WidgetState::FOCUS_VISIBLE;
        let leaving = fade_of(line, WidgetState::NONE, FadeDrawn::Leaving);
        assert_eq!(
            leaving.ends(WidgetState::NONE),
            (WidgetState::NONE, line | WidgetState::FOCUSED)
        );
        assert_eq!(
            leaving.ends(tabbed),
            (tabbed, tabbed | WidgetState::HOVER | WidgetState::PRESSED)
        );
        let entering = fade_of(WidgetState::HOVER, WidgetState::NONE, FadeDrawn::Entering);
        assert_eq!(
            entering.ends(WidgetState::HOVER | WidgetState::CHECKED),
            (
                WidgetState::CHECKED,
                WidgetState::HOVER | WidgetState::CHECKED
            )
        );
        let visible = fade_of(
            WidgetState::FOCUS_VISIBLE,
            WidgetState::NONE,
            FadeDrawn::Both,
        );
        assert_eq!(visible.ends(tabbed), (WidgetState::FOCUSED, tabbed));
    }

    /// A fade runs while its progress has not reached its end, and only the way it is drawn; at
    /// 0 ms, or at a progress that is not a number, never.
    #[test]
    fn a_fade_runs_only_the_way_it_is_drawn() {
        let both = fade_of(WidgetState::HOVER, WidgetState::NONE, FadeDrawn::Both);
        let leaving = fade_of(WidgetState::HOVER, WidgetState::NONE, FadeDrawn::Leaving);
        let entering = fade_of(WidgetState::HOVER, WidgetState::NONE, FadeDrawn::Entering);
        for (on, progress, expected) in [
            (true, 0.5, [true, false, true]),
            (false, 0.5, [true, true, false]),
            (true, 1.0, [false; 3]),
            (false, 0.0, [false; 3]),
            (true, 0.0, [true, false, true]),
            (false, 1.0, [true, true, false]),
            (true, f32::NAN, [false; 3]),
            (false, f32::NAN, [false; 3]),
        ] {
            assert_eq!(
                [both, leaving, entering].map(|fade| fade.runs(on, progress)),
                expected,
                "{on} {progress}"
            );
        }
        let mut instant = both;
        instant.transition.duration_ms = 0;
        assert!(!instant.runs(true, 0.5));
        assert!(!instant.runs(false, 0.5));
    }

    /// A restarting fade goes on from 0 turning on and from 1 turning off; another from where it
    /// stands.
    #[test]
    fn a_restarting_fade_starts_from_its_end() {
        let turning = fade_of(WidgetState::HOVER, WidgetState::NONE, FadeDrawn::Both);
        let restarting = turning.restarting();
        assert!(restarting.restarts && !turning.restarts);
        for progress in [0.0, 0.3, 1.0] {
            assert_eq!(turning.start(true, progress), progress);
            assert_eq!(turning.start(false, progress), progress);
            assert_eq!(restarting.start(true, progress), 0.0);
            assert_eq!(restarting.start(false, progress), 1.0);
        }
    }

    /// `fade_states`: the state alone where no fade runs; the first running fade that is not
    /// layered and names the property splits it between its ends; a layered one splits every
    /// state so far; a missing `drawn` entry reads as not running; the weights sum to 1.
    #[test]
    fn fade_states_mix_the_first_fade_and_layer_the_layered_ones() {
        let hover = FlagFade::new(
            WidgetState::HOVER,
            WidgetState::NONE,
            PartStated::FILL | PartStated::STROKE,
            FadeDrawn::Both,
            fade_of(WidgetState::HOVER, WidgetState::NONE, FadeDrawn::Both).transition,
        );
        let focus = FlagFade {
            flags: WidgetState::FOCUSED,
            ..hover
        };
        let bar = FlagFade {
            flags: WidgetState::HOVER_WITHIN,
            properties: PartStated::FILL,
            ..hover
        }
        .layered();
        let fades = [hover, focus, bar];
        let state = WidgetState::HOVER | WidgetState::HOVER_WITHIN | WidgetState::FOCUS_VISIBLE;
        let focused = state | WidgetState::FOCUSED;
        let tabbed = WidgetState::FOCUSED | WidgetState::FOCUS_VISIBLE;
        assert_eq!(
            fade_states(&fades, state, PartStated::FILL, &[]),
            Some(vec![(focused, 1.0)])
        );
        // The second fade runs where the first does not; the layered one is not.
        assert_eq!(
            fade_states(&fades, state, PartStated::STROKE, &[None, Some(0.25), None]),
            Some(vec![
                (WidgetState::HOVER | WidgetState::HOVER_WITHIN, 0.75),
                (focused, 0.25)
            ])
        );
        // The layered fade names no stroke.
        assert_eq!(
            fade_states(
                &fades,
                state,
                PartStated::STROKE,
                &[Some(0.5), None, Some(0.5)]
            ),
            Some(vec![
                (WidgetState::HOVER_WITHIN | tabbed, 0.5),
                (focused, 0.5)
            ])
        );
        let fill = fade_states(
            &fades,
            state,
            PartStated::FILL,
            &[Some(0.3), None, Some(0.6)],
        )
        .unwrap_or_default();
        let expected = [
            (tabbed, 0.7 * 0.4),
            (WidgetState::HOVER_WITHIN | tabbed, 0.7 * 0.6),
            (WidgetState::HOVER | tabbed, 0.3 * 0.4),
            (focused, 0.3 * 0.6),
        ];
        assert_eq!(fill.len(), expected.len());
        for ((state, weight), (want, want_weight)) in fill.iter().zip(expected) {
            assert_eq!(*state, want);
            assert!((weight - want_weight).abs() < 1e-6, "{state:?} {weight}");
        }
        let sum: f32 = fill.iter().map(|(_, weight)| weight).sum();
        assert!((sum - 1.0).abs() < 1e-6);
        // Only the layered fade runs: it splits the state itself.
        assert_eq!(
            fade_states(&fades, state, PartStated::FILL, &[None, None, Some(1.0)]),
            Some(vec![(WidgetState::HOVER | tabbed, 0.0), (focused, 1.0)])
        );
        // A property no fade names.
        assert_eq!(
            fade_states(&fades, state, PartStated::OPACITY, &[Some(0.5); 3]),
            Some(vec![(focused, 1.0)])
        );
    }

    /// `fade_states` takes one property bit per call: two bits, or none, are refused, a part's
    /// and an icon's alike.
    #[test]
    fn fade_states_refuses_anything_but_one_property() {
        let hover = fade_of(WidgetState::HOVER, WidgetState::NONE, FadeDrawn::Both);
        let fades = [FlagFade {
            properties: PartStated::FILL | PartStated::STROKE,
            ..hover
        }];
        let drawn = [Some(0.5)];
        for property in [
            PartStated::FILL | PartStated::STROKE,
            PartStated::default(),
            PartStated::ALL,
        ] {
            assert_eq!(
                fade_states(&fades, WidgetState::HOVER, property, &drawn),
                None,
                "{property:?}"
            );
        }
        assert!(fade_states(&fades, WidgetState::HOVER, PartStated::STROKE, &drawn).is_some());
        let icon = [FlagFade::new(
            WidgetState::HOVER,
            WidgetState::NONE,
            IconStated::COLOR | IconStated::OPACITY,
            FadeDrawn::Both,
            hover.transition,
        )];
        assert_eq!(
            fade_states(
                &icon,
                WidgetState::HOVER,
                IconStated::COLOR | IconStated::OPACITY,
                &drawn
            ),
            None
        );
        assert_eq!(
            fade_states(&icon, WidgetState::HOVER, IconStated::COLOR, &drawn),
            Some(vec![(WidgetState::NONE, 0.5), (WidgetState::HOVER, 0.5)])
        );
    }

    /// The stated bit decides whether a part is drawn by its fades: stated none is an empty list.
    #[test]
    fn stated_fades_follow_the_stated_bit() {
        let mut part = PartStyle::default();
        assert_eq!(part.stated_fades(), None);
        part.stated |= PartStated::FADES;
        assert_eq!(part.stated_fades(), Some(&[][..]));
        let fade = fade_of(WidgetState::HOVER, WidgetState::NONE, FadeDrawn::Both);
        part.fades = Some(Arc::from([fade]));
        assert_eq!(part.stated_fades(), Some(&[fade][..]));
        part.fades = Some(Arc::from([]));
        assert_eq!(part.stated_fades(), Some(&[][..]));
        part.stated = PartStated::default();
        assert_eq!(part.stated_fades(), None);
    }

    /// The weights of `states` sum to 1.
    fn sums_to_one(states: &[(WidgetState, f32)]) -> bool {
        (states.iter().map(|(_, w)| w).sum::<f32>() - 1.0).abs() < 1e-6
    }

    /// A pass of the fill at `fill` and the line at `line`.
    fn looks(
        fill: &[(WidgetState, f32)],
        line: &[(WidgetState, f32)],
        opacity: f32,
    ) -> IndicatorPass {
        IndicatorPass {
            fill: Some(IndicatorFill::Looks(fill.to_vec())),
            line: line.to_vec(),
            opacity,
        }
    }

    /// A pass of the line's colour at `states`, laid at 0.3, and the line at `line`.
    fn layer(
        states: &[(WidgetState, f32)],
        line: &[(WidgetState, f32)],
        opacity: f32,
    ) -> IndicatorPass {
        IndicatorPass {
            fill: Some(IndicatorFill::LineColor {
                states: states.to_vec(),
                alpha: 0.3,
            }),
            line: line.to_vec(),
            opacity,
        }
    }

    /// A pass of the line at `line` alone.
    fn stroke(line: &[(WidgetState, f32)], opacity: f32) -> IndicatorPass {
        IndicatorPass {
            fill: None,
            line: line.to_vec(),
            opacity,
        }
    }

    /// Whether `got` is `want`, every number within 1e-6.
    fn same_passes(got: &[IndicatorPass], want: &[IndicatorPass]) -> bool {
        let near = |a: f32, b: f32| (a - b).abs() < 1e-6;
        let same = |a: &[(WidgetState, f32)], b: &[(WidgetState, f32)]| {
            a.len() == b.len() && a.iter().zip(b).all(|(a, b)| a.0 == b.0 && near(a.1, b.1))
        };
        got.len() == want.len()
            && got.iter().zip(want).all(|(got, want)| {
                let fill = match (&got.fill, &want.fill) {
                    (None, None) => true,
                    (Some(IndicatorFill::Looks(a)), Some(IndicatorFill::Looks(b))) => same(a, b),
                    (
                        Some(IndicatorFill::LineColor { states: a, alpha }),
                        Some(IndicatorFill::LineColor {
                            states: b,
                            alpha: want,
                        }),
                    ) => same(a, b) && near(*alpha, *want),
                    _ => false,
                };
                fill && same(&got.line, &want.line) && near(got.opacity, want.opacity)
            })
    }

    /// Core C10.2 (design run 11b, ruling Qa; kde-more.md K211): the passes settled, in the hover
    /// fade and in the check transition, where the platform lays the checked line's colour over the
    /// unchecked fill and strokes the hover line over the line.
    #[test]
    fn indicator_passes_are_breeze_s_calls_in_order() {
        const N: WidgetState = WidgetState::NONE;
        const H: WidgetState = WidgetState::HOVER;
        const C: WidgetState = WidgetState::CHECKED;
        const P: WidgetState = WidgetState::INDETERMINATE;
        const D: WidgetState = WidgetState::DISABLED;
        const CH: WidgetState = C.union(H);
        let fades = [fade_of(H, N, FadeDrawn::Entering)];
        let one = |x: WidgetState| [(x, 1.0)];
        type Case = (
            WidgetState,
            Option<(WidgetState, f32)>,
            Option<f32>,
            Vec<IndicatorPass>,
        );
        let cases: Vec<Case> = vec![
            // settled
            (N, None, None, vec![looks(&one(N), &one(N), 1.0)]),
            (
                C,
                None,
                None,
                vec![looks(&one(C), &one(C), 1.0), stroke(&one(C), 1.0)],
            ),
            (
                P,
                None,
                None,
                vec![looks(&one(P), &one(P), 1.0), stroke(&one(P), 1.0)],
            ),
            (
                CH,
                None,
                None,
                vec![
                    looks(&one(CH), &one(C), 1.0),
                    stroke(&one(C), 1.0),
                    stroke(&one(CH), 1.0),
                ],
            ),
            (
                H,
                None,
                None,
                vec![looks(&one(H), &one(N), 1.0), stroke(&one(H), 1.0)],
            ),
            // the hover fade
            (
                CH,
                None,
                Some(0.4),
                vec![
                    looks(&one(CH), &one(C), 1.0),
                    stroke(&one(C), 1.0),
                    stroke(&one(CH), 0.4),
                ],
            ),
            (H, None, Some(0.0), vec![looks(&one(H), &one(N), 1.0)]),
            // the check transition, checking and unchecking
            (
                C,
                Some((C, 0.3)),
                None,
                vec![looks(&one(N), &one(N), 1.0), layer(&one(C), &one(N), 0.3)],
            ),
            (
                N,
                Some((C, 0.7)),
                None,
                vec![looks(&one(N), &one(N), 1.0), layer(&one(C), &one(N), 0.7)],
            ),
            (
                P,
                Some((P, 0.3)),
                None,
                vec![looks(&one(N), &one(N), 1.0), layer(&one(P), &one(N), 0.3)],
            ),
            (
                N,
                Some((P, 0.7)),
                None,
                vec![looks(&one(N), &one(N), 1.0), layer(&one(P), &one(N), 0.7)],
            ),
            // the same under the pointer, the hover line at the check's progress, or at its own
            // fade's while that runs
            (
                CH,
                Some((C, 0.3)),
                None,
                vec![
                    looks(&one(H), &one(N), 1.0),
                    layer(&one(C), &one(N), 0.3),
                    stroke(&one(CH), 0.3),
                ],
            ),
            (
                H,
                Some((C, 0.7)),
                None,
                vec![
                    looks(&one(H), &one(N), 1.0),
                    layer(&one(C), &one(N), 0.7),
                    stroke(&one(H), 0.7),
                ],
            ),
            (
                CH,
                Some((C, 0.8)),
                Some(0.25),
                vec![
                    looks(&one(H), &one(N), 1.0),
                    layer(&one(C), &one(N), 0.8),
                    stroke(&one(CH), 0.25),
                ],
            ),
            // both ends of the transition, and beyond them
            (C, Some((C, 0.0)), None, vec![looks(&one(N), &one(N), 1.0)]),
            (C, Some((C, -0.5)), None, vec![looks(&one(N), &one(N), 1.0)]),
            (CH, Some((C, 0.0)), None, vec![looks(&one(H), &one(N), 1.0)]),
            (
                C,
                Some((C, 1.5)),
                None,
                vec![looks(&one(N), &one(N), 1.0), layer(&one(C), &one(N), 1.0)],
            ),
            // a progress that is not finite is no transition
            (
                C,
                Some((C, f32::NAN)),
                None,
                vec![looks(&one(C), &one(C), 1.0), stroke(&one(C), 1.0)],
            ),
            (
                CH,
                Some((C, f32::INFINITY)),
                None,
                vec![
                    looks(&one(CH), &one(C), 1.0),
                    stroke(&one(C), 1.0),
                    stroke(&one(CH), 1.0),
                ],
            ),
            // disabled under the pointer: no hover line
            (
                D | CH,
                None,
                None,
                vec![
                    looks(&one(D | CH), &one(D | CH), 1.0),
                    stroke(&one(D | CH), 1.0),
                ],
            ),
            (
                D | CH,
                Some((C, 0.5)),
                None,
                vec![
                    looks(&one(D | H), &one(D | H), 1.0),
                    layer(&one(D | C), &one(D | H), 0.5),
                ],
            ),
        ];
        for (state, check, hover, want) in cases {
            let got = indicator_passes(&fades, state, check, &[hover], Some(0.3), Some(true));
            assert!(
                same_passes(&got, &want),
                "{state:?} {check:?} {hover:?}: {got:?} against {want:?}"
            );
        }
        // `FOCUS_VISIBLE` read as `FOCUSED` too
        let focused = WidgetState::FOCUSED | WidgetState::FOCUS_VISIBLE;
        let got = indicator_passes(
            &fades,
            WidgetState::FOCUS_VISIBLE | CH,
            Some((C, 0.5)),
            &[],
            Some(0.3),
            Some(true),
        );
        let want = [
            looks(&one(focused | H), &one(focused), 1.0),
            layer(&one(focused | C), &one(focused), 0.5),
            stroke(&one(focused | CH), 0.5),
        ];
        assert!(same_passes(&got, &want), "{got:?}");
    }

    /// Core C10.2: without a `checked_fill_alpha` above 0 and up to 1 there is no layer, and in
    /// the transition the fill is the two fills mixed by the check's progress; where
    /// `hover_line_over` is not `Some(true)` the line is recoloured, in the line of every pass.
    #[test]
    fn indicator_passes_without_the_stated_facts_mix_the_looks() {
        const N: WidgetState = WidgetState::NONE;
        const H: WidgetState = WidgetState::HOVER;
        const C: WidgetState = WidgetState::CHECKED;
        const CH: WidgetState = C.union(H);
        let fades = [fade_of(H, N, FadeDrawn::Entering)];
        let one = |x: WidgetState| [(x, 1.0)];
        for alpha in [None, Some(0.0), Some(1.5), Some(-0.3), Some(f32::NAN)] {
            let got = indicator_passes(&fades, C, None, &[], alpha, Some(true));
            let want = [looks(&one(C), &one(C), 1.0)];
            assert!(same_passes(&got, &want), "{alpha:?}: {got:?}");
            for state in [C, N] {
                let got = indicator_passes(&fades, state, Some((C, 0.3)), &[], alpha, Some(true));
                let want = [looks(&[(N, 0.7), (C, 0.3)], &one(N), 1.0)];
                assert!(same_passes(&got, &want), "{alpha:?}: {got:?}");
            }
        }
        for over in [None, Some(false)] {
            let passes = |check, drawn: &[Option<f32>]| {
                indicator_passes(&fades, CH, check, drawn, Some(0.3), over)
            };
            let got = passes(None, &[]);
            let want = [looks(&one(CH), &one(CH), 1.0), stroke(&one(CH), 1.0)];
            assert!(same_passes(&got, &want), "{over:?}: {got:?}");
            let got = passes(None, &[Some(0.4)]);
            let line = [(C, 0.6), (CH, 0.4)];
            let want = [looks(&one(CH), &line, 1.0), stroke(&line, 1.0)];
            assert!(same_passes(&got, &want), "{over:?}: {got:?}");
            let got = passes(Some((C, 0.3)), &[]);
            let line = [(N, 0.7), (CH, 0.3)];
            let want = [looks(&one(H), &line, 1.0), layer(&one(C), &line, 0.3)];
            assert!(same_passes(&got, &want), "{over:?}: {got:?}");
            // at both ends a state of weight 0 is left out
            let got = passes(Some((C, 0.0)), &[]);
            let want = [looks(&one(H), &one(N), 1.0)];
            assert!(same_passes(&got, &want), "{over:?}: {got:?}");
            let got = passes(Some((C, 1.0)), &[]);
            let want = [looks(&one(H), &one(CH), 1.0), layer(&one(C), &one(CH), 1.0)];
            assert!(same_passes(&got, &want), "{over:?}: {got:?}");
        }
    }

    /// Core C10.2: the weights of every list sum to 1, the fill faded too, at rest and in the
    /// transition, with the facts stated and without; equal states are one entry.
    #[test]
    fn indicator_passes_weights_sum_to_one() {
        let (hover, checked) = (WidgetState::HOVER, WidgetState::CHECKED);
        let pressed = WidgetState::PRESSED;
        let mut press = fade_of(pressed, WidgetState::NONE, FadeDrawn::Leaving);
        press.properties = PartStated::FILL | PartStated::STROKE;
        let fades = [
            fade_of(hover, WidgetState::NONE, FadeDrawn::Both).layered(),
            press,
        ];
        for state in [WidgetState::NONE, hover, checked | hover] {
            for check in [None, Some((checked, 0.35))] {
                for drawn in [
                    vec![],
                    vec![Some(0.6)],
                    vec![Some(0.6), Some(0.2)],
                    vec![None, Some(0.2)],
                ] {
                    for alpha in [None, Some(0.3)] {
                        for over in [None, Some(true)] {
                            let passes =
                                indicator_passes(&fades, state, check, &drawn, alpha, over);
                            for pass in &passes {
                                let fill = match &pass.fill {
                                    None => None,
                                    Some(IndicatorFill::Looks(states)) => Some(states),
                                    Some(IndicatorFill::LineColor { states, .. }) => Some(states),
                                };
                                for list in fill.into_iter().chain([&pass.line]) {
                                    assert!(sums_to_one(list), "{state:?} {check:?}: {passes:?}");
                                    let distinct = list.iter().enumerate().all(|(i, (x, _))| {
                                        list.iter().skip(i + 1).all(|(y, _)| x != y)
                                    });
                                    assert!(distinct, "{state:?} {check:?}: {passes:?}");
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    /// Core C9.5 (design run 10, "Found outside the groups"; kde-more.md K199): without a weight,
    /// or with one outside `0 <= k <= 1`, `scrollbar_thumb_line_states` is `fade_states` of the
    /// stroke; with `k`, a state with `UNFOCUSED_VIEW` and neither `HOVER` nor `PRESSED` weighs
    /// `k` times its share and the weights are divided by their sum: at `k` 0.5 the other end's
    /// weight is `2 o / (1 + o)`, at `k` 0 the idle line weighs nothing. A hovered or pressed
    /// state, or one without `UNFOCUSED_VIEW`, keeps its share; a list of idle states alone, or of
    /// no idle state, is `fade_states`' list unchanged.
    #[test]
    fn scrollbar_thumb_line_states_weigh_the_idle_line() {
        let (hover, unfocused) = (WidgetState::HOVER, WidgetState::UNFOCUSED_VIEW);
        let idle =
            |x: WidgetState| x.contains(unfocused) && !x.intersects(hover | WidgetState::PRESSED);
        let fades = [
            fade_of(hover, WidgetState::NONE, FadeDrawn::Both),
            fade_of(unfocused, WidgetState::NONE, FadeDrawn::Both),
        ];
        for state in [unfocused, hover | unfocused, WidgetState::NONE, hover] {
            for drawn in [&[][..], &[Some(0.3)][..], &[None, Some(0.6)][..]] {
                let faded = fade_states(&fades, state, PartStated::STROKE, drawn);
                for weight in [None, Some(-0.5), Some(1.5), Some(f32::NAN)] {
                    assert_eq!(
                        Some(scrollbar_thumb_line_states(&fades, state, drawn, weight)),
                        faded,
                        "{state:?} {drawn:?} {weight:?}"
                    );
                }
                for weight in [0.0, 0.5] {
                    let weighed = scrollbar_thumb_line_states(&fades, state, drawn, Some(weight));
                    assert!(sums_to_one(&weighed), "{weight} {weighed:?}");
                    let list = faded.as_deref().unwrap_or_default();
                    if list.iter().all(|&(x, _)| idle(x)) || !list.iter().any(|&(x, _)| idle(x)) {
                        assert_eq!(Some(weighed), faded, "{state:?} {drawn:?} {weight}");
                    }
                }
            }
        }
        // At 0 the idle line weighs nothing against the hovered one.
        let lines = scrollbar_thumb_line_states(&fades, hover | unfocused, &[Some(0.3)], Some(0.0));
        assert_eq!(lines, vec![(unfocused, 0.0), (hover | unfocused, 1.0)]);
        for o in [0.1_f32, 0.3, 0.5, 0.6] {
            let twice = 2.0 * o / (1.0 + o);
            // The pointer onto the handle of a view without the focus.
            let lines =
                scrollbar_thumb_line_states(&fades, hover | unfocused, &[Some(o)], Some(0.5));
            let [(idle, w_idle), (hovered, w_hovered)] = lines.as_slice() else {
                panic!("{lines:?}");
            };
            assert_eq!((*idle, *hovered), (unfocused, hover | unfocused));
            assert!((w_hovered - twice).abs() < 1e-6, "{o}: {lines:?}");
            assert!((w_idle - (1.0 - twice)).abs() < 1e-6, "{o}: {lines:?}");
            // The view gaining the focus: the unfocused fade going off, at `1 - o`.
            let lines = scrollbar_thumb_line_states(
                &fades,
                WidgetState::NONE,
                &[None, Some(1.0 - o)],
                Some(0.5),
            );
            let [(focused, w_focused), (idle, _)] = lines.as_slice() else {
                panic!("{lines:?}");
            };
            assert_eq!((*focused, *idle), (WidgetState::NONE, unfocused));
            assert!((w_focused - twice).abs() < 1e-6, "{o}: {lines:?}");
        }
        // Between the focused and the hovered line, both kept: linear.
        let lines = scrollbar_thumb_line_states(&fades, hover, &[Some(0.3)], Some(0.5));
        assert_eq!(lines, vec![(WidgetState::NONE, 0.7), (hover, 0.3)]);
        let pressed = WidgetState::PRESSED | unfocused;
        let lines = scrollbar_thumb_line_states(&fades, pressed, &[None, Some(0.4)], Some(0.5));
        assert_eq!(lines, vec![(WidgetState::PRESSED, 0.6), (pressed, 0.4)]);
        // Idle states alone: their shares unchanged.
        let lines = scrollbar_thumb_line_states(&fades, unfocused, &[], Some(0.5));
        assert_eq!(lines, vec![(unfocused, 1.0)]);
    }

    /// Core C9c, minor 4: with a layered fade naming the stroke, `scrollbar_thumb_line_states`
    /// weighs each of `fade_states`' four states: the two idle ones by `k`, the hovered ones as
    /// they are, all divided by the sum.
    #[test]
    fn scrollbar_thumb_line_states_weigh_four_layered_states() {
        let (hover, unfocused) = (WidgetState::HOVER, WidgetState::UNFOCUSED_VIEW);
        let bar = WidgetState::HOVER_WITHIN;
        let fades = [
            fade_of(hover, WidgetState::NONE, FadeDrawn::Both),
            fade_of(bar, WidgetState::NONE, FadeDrawn::Both).layered(),
        ];
        let (h, g, k) = (0.3_f32, 0.6_f32, 0.5_f32);
        let state = hover | bar | unfocused;
        let faded =
            fade_states(&fades, state, PartStated::STROKE, &[Some(h), Some(g)]).unwrap_or_default();
        let corners = [
            (unfocused, (1.0 - h) * (1.0 - g)),
            (bar | unfocused, (1.0 - h) * g),
            (hover | unfocused, h * (1.0 - g)),
            (state, h * g),
        ];
        assert_eq!(faded.len(), corners.len());
        for (&(x, w), (want, want_weight)) in faded.iter().zip(corners) {
            assert_eq!(x, want);
            assert!((w - want_weight).abs() < 1e-6, "{x:?} {w}");
        }
        let lines = scrollbar_thumb_line_states(&fades, state, &[Some(h), Some(g)], Some(k));
        let sum = (1.0 - h) * k + h;
        let expected = [
            (unfocused, (1.0 - h) * (1.0 - g) * k / sum),
            (bar | unfocused, (1.0 - h) * g * k / sum),
            (hover | unfocused, h * (1.0 - g) / sum),
            (state, h * g / sum),
        ];
        assert_eq!(lines.len(), expected.len());
        for (&(x, w), (want, want_weight)) in lines.iter().zip(expected) {
            assert_eq!(x, want);
            assert!((w - want_weight).abs() < 1e-6, "{x:?} {w} {want_weight}");
        }
        assert!(sums_to_one(&lines), "{lines:?}");
    }
}
