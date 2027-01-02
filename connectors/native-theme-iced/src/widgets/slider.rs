//! [`Slider`]: a slider in the theme's look that takes the keyboard focus:
//! its groove, filled part, handle and tick marks as `slider.*` states them
//! at rest, hovered, pressed, focused and disabled, and the focus ring round
//! it or its handle.

use std::ops::RangeInclusive;

use iced_core::layout::{self, Layout};
use iced_core::renderer::{self, Quad};
use iced_core::time::{Duration, Instant};
use iced_core::widget::operation::Focusable as _;
use iced_core::widget::{self, Operation, Tree, tree};
use iced_core::{
    Background, Clipboard, Color, Element, Event, Length, Point, Rectangle, Shell, Size, Theme,
    Widget, keyboard, mouse, touch, window,
};
use native_theme::{Direction, Orientation, PartStyle, ResolvedTheme, StyleQuery, WidgetState};
use num_traits::FromPrimitive;

use super::part_rings::{Rings, slider_rings};
use super::text_field::{state_mut, state_of};
use crate::fade::{FadedPart, Fades, MIXED, PartFade, PartMoves};
use crate::focus_ring::{Focus, LastKey, rings_stay};
use crate::opacity::ink;
use crate::paint::bar::Bar;
use crate::paint::{Look, paint_part, rounded_or, thin_pen};
use crate::scale::{device_scale, span};
use crate::toolkit::styles::{faded_as_one, rail_radius};
use crate::{Mapped, fill_of, to_color};

mod gtk;

/// A mark's thickness where the theme states no least size for
/// `slider.tick`: a 1 px line (spec I5, U51).
const MARK_LINE: f32 = 1.0;

/// Which side of the groove a [`Slider`]'s tick marks stand on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum TickSide {
    /// Above the groove; left of a vertical slider's.
    Above,
    /// Below the groove; right of a vertical slider's.
    Below,
    /// On both sides.
    Both,
}

impl TickSide {
    /// Whether marks stand above (left of) the groove.
    fn above(self) -> bool {
        matches!(self, Self::Above | Self::Both)
    }

    /// Whether marks stand below (right of) the groove.
    fn below(self) -> bool {
        matches!(self, Self::Below | Self::Both)
    }
}

/// The pointer's part of a slider part's query, by index: at rest, hovered,
/// pressed. A held handle keeps `HOVER` until the release, wherever the
/// pointer is, as Breeze's does (design run 9, ruling 2).
const POINTER: [WidgetState; 3] = [
    WidgetState::NONE,
    WidgetState::HOVER,
    WidgetState::PRESSED.union(WidgetState::HOVER),
];

/// The focus's part of it, by index: none, by the pointer, by a key.
const FOCUS: [WidgetState; 3] = [
    WidgetState::NONE,
    WidgetState::FOCUSED,
    WidgetState::FOCUSED.union(WidgetState::FOCUS_VISIBLE),
];

/// The flags a handle's fades draw it from.
const THUMB_FLAGS: [WidgetState; 4] = [
    WidgetState::HOVER,
    WidgetState::PRESSED,
    WidgetState::FOCUSED,
    WidgetState::FOCUS_VISIBLE,
];

/// What a slider draws of each part in one state.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PartsLook {
    /// The groove, the whole track.
    pub(crate) track: Look,
    /// The filled part, from the start to the handle's centre.
    pub(crate) active_track: Look,
    /// The handle.
    pub(crate) thumb: Look,
    /// The dot in the middle of the handle, where the theme states one.
    pub(crate) dot: Option<Bar>,
    /// A mark's colour past the value and up to it (`CHECKED`); `None`
    /// where the theme states no fill, and no mark is drawn.
    pub(crate) ticks: [Option<Color>; 2],
}

impl PartsLook {
    /// These parts, a disabled slider's, faded by `opacity` as one slider
    /// over `backdrop`, each where it is drawn as at `rest`
    /// ([`Look::dimmed_over`]).
    fn dimmed_over(&self, rest: &Self, backdrop: Color, opacity: f32) -> Self {
        let dimmed = |look: &Look, rest: &Look| look.clone().dimmed_over(rest, backdrop, opacity);
        let [past, reached] = self.ticks;
        let [rest_past, rest_reached] = rest.ticks;
        let tick = |tick: Option<Color>, rest: Option<Color>| {
            if tick == rest {
                tick.map(|tick| faded_as_one(backdrop, backdrop, tick, opacity))
            } else {
                tick
            }
        };
        Self {
            track: dimmed(&self.track, &rest.track),
            active_track: dimmed(&self.active_track, &rest.active_track),
            thumb: dimmed(&self.thumb, &rest.thumb),
            dot: (self.dot.clone()).map(|dot| dot.dimmed(rest.dot.as_ref(), backdrop, opacity)),
            ticks: [tick(past, rest_past), tick(reached, rest_reached)],
        }
    }
}

/// What a [`Slider`] along one orientation draws, read once from the theme
/// ([`slider_look`]).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SliderLook {
    /// The parts by the pointer's state (at rest, hovered, pressed;
    /// [`POINTER`]) and the focus's ([`FOCUS`]).
    pub(crate) states: [[PartsLook; 3]; 3],
    /// The parts pressed without `HOVER`, by the focus's state: never the
    /// slider's own, asked for by a fade of `HOVER` while it is pressed.
    held: [PartsLook; 3],
    /// The handle's fades, where the theme states them.
    thumb: Option<FadedPart>,
    /// How the groove, the filled part, the handle where it states no fades
    /// and its dot go from one state's look to the next's.
    moves: [Option<PartMoves>; 4],
    /// The parts while disabled.
    pub(crate) disabled: PartsLook,
    /// The handle's size along the slider and across it.
    handle: [f32; 2],
    /// The handle's space along the slider and across it: its size with
    /// `slider.thumb`'s margin on both sides, in which it is centred.
    space: [f32; 2],
    /// The groove's thickness across the slider.
    groove: f32,
    /// The whole slider's least thickness, the groove and the handle in its
    /// middle; 0 where unstated.
    least: f32,
    /// A mark's length, across the slider.
    tick_length: f32,
    /// A mark's length where the marks stand above (left of) the groove
    /// alone: `slider.tick_length_above_only`, `tick_length` where
    /// unstated.
    tick_length_above_only: f32,
    /// A mark's thickness, along the slider.
    tick_thickness: f32,
    /// `layout.raster_rule` `QtRaster`: a mark starts on a whole device
    /// pixel (K130).
    qt_raster: bool,
    /// The space between a mark and the groove, and beyond the mark.
    tick_margin: [f32; 2],
    /// The focus ring round the whole slider, and the one round the handle,
    /// each at `FOCUSED` and at `FOCUS_VISIBLE` ([`slider_rings`]).
    pub(crate) rings: [Rings; 2],
    /// `slider.disabled_opacity` where it is below 1, by which the disabled
    /// slider is faded as one, but for a part the theme states another
    /// look for than at rest ([`PartsLook::dimmed_over`]), and the window's colour it is faded over
    /// where the theme states one.
    fade: Option<(f32, Option<Color>)>,
    /// A horizontal slider in a right-to-left context: its start is its
    /// right end.
    rtl: bool,
    /// What answers the keys and the pointer, `slider.interaction`.
    rule: SliderAnswers,
    /// Whether the Tab key reaches it where it takes the focus
    /// (`button.takes_tab`).
    takes_tab: bool,
    /// A right-to-left context, along either orientation: where a rule has
    /// keys of its own, Left raises the value and Right lowers it (K246,
    /// K918).
    keys_rtl: bool,
}

impl SliderLook {
    /// The parts in an enabled slider's `state`, as by a key where it holds
    /// `FOCUS_VISIBLE`.
    fn enabled_at(&self, state: WidgetState) -> &PartsLook {
        let [rest, hovered, pressed] = &self.states;
        let pointed = state.contains(WidgetState::HOVER);
        let row = match (pointed, state.contains(WidgetState::PRESSED)) {
            (false, false) => rest,
            (true, false) => hovered,
            (false, true) => &self.held,
            (true, true) => pressed,
        };
        let [none, focused, by_key] = row;
        if state.contains(WidgetState::FOCUS_VISIBLE) {
            by_key
        } else if state.contains(WidgetState::FOCUSED) {
            focused
        } else {
            none
        }
    }
}

/// The `slider.interaction` a slider runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SliderAnswers {
    /// None stated: iced's own slider's, with no focus.
    Toolkit,
    /// `QSlider` (kde-breeze, K918 to K921): the keys with the focus, the
    /// wheel's notches, a press of any button giving the focus, the groove's
    /// page step and the handle's grab.
    Qt,
    /// `WinUiSlider`: the arrows a step, Home and End the ends; a left press
    /// gives the focus and puts the handle at the pointer.
    WinUi,
    /// `NsSlider`: Right [`NS_STEP`] of the range up, Page Up and Page Down
    /// its ends, no focus by a press; the rest iced's own, Left too, which
    /// does nothing.
    Ns,
    /// `GtkScale` ([`gtk`]).
    Gtk,
}

impl SliderAnswers {
    fn of(r: &ResolvedTheme) -> Self {
        use native_theme::SliderInteraction;
        match r.slider.interaction {
            Some(SliderInteraction::QSlider) => Self::Qt,
            Some(SliderInteraction::WinUiSlider) => Self::WinUi,
            Some(SliderInteraction::NsSlider) => Self::Ns,
            Some(SliderInteraction::GtkScale) => Self::Gtk,
            _ => Self::Toolkit,
        }
    }
}

/// The [`SliderLook`] of a slider of `r` along `orientation`, each part
/// asked with the orientation: in each state the track's, the filled
/// part's and the handle's look ([`Look::of`]: a per-side line
/// meeting a rounded corner drawn as none; where the theme leaves the
/// corners unstated a handle is round and the track and its filled part
/// the half-round ends of iced's own rail, as `styles::slider` draws it) and the
/// marks' fill, past the value and up to it (`CHECKED`); the handle's
/// least size, iced's own handle's where unstated, and its space, that size
/// with `slider.thumb`'s margin on both sides; the groove's least size
/// across the slider (its height horizontal, its width vertical), iced's
/// own rail's where unstated; `slider.container`'s least size across the
/// slider, the whole slider's; a mark `slider.tick_length` long
/// (`slider.tick_length_above_only` where the marks stand above or left of
/// the groove alone, where stated) and as thick
/// as `slider.tick`'s least size along the slider, 1 px where unstated;
/// the mark's margin toward the groove and away from it (`top` and
/// `bottom` horizontal, `left` and `right` vertical, as the theme writes it
/// for marks below or right of the groove); the focus ring round the whole
/// slider where `slider.container` states one and round the handle where
/// `slider.thumb` does, the global one round the whole slider where neither
/// says anything ([`slider_rings`]).
///
/// # Errors
///
/// [`crate::Unmapped`] where the theme states a value the painter cannot
/// draw, or a focus ring in a form iced cannot draw.
pub(crate) fn slider_look(r: &ResolvedTheme, orientation: Orientation) -> Mapped<SliderLook> {
    let s = &r.slider;
    let q = |flags: WidgetState| StyleQuery::new(flags).orientation(orientation);
    let vertical = orientation == Orientation::Vertical;
    let screen = |[width, height]: [Option<f32>; 2]| {
        if vertical {
            [height, width]
        } else {
            [width, height]
        }
    };
    let iced = iced_widget::slider::default(&Theme::Light, iced_widget::slider::Status::Active);
    let iced_handle = match iced.handle.shape {
        iced_widget::slider::HandleShape::Circle { radius } => [radius + radius; 2],
        iced_widget::slider::HandleShape::Rectangle { width, .. } => [
            f32::from(width),
            iced_widget::slider::Slider::<f32, (), Theme>::DEFAULT_HEIGHT,
        ],
    };
    let rest = s.thumb(q(WidgetState::NONE));
    let [along, across] = screen(rest.min_size);
    let handle = [
        along.unwrap_or(iced_handle[0]),
        across.unwrap_or(iced_handle[1]),
    ];
    let m = rest.margin;
    let [around, beside] = if vertical {
        [m.top + m.bottom, m.left + m.right]
    } else {
        [m.left + m.right, m.top + m.bottom]
    };
    let space = [handle[0] + around, handle[1] + beside];
    let radius = handle[0].min(handle[1]) / 2.0;
    let [_, groove] = screen(s.track(q(WidgetState::NONE)).min_size);
    let [_, least] = screen(s.container(q(WidgetState::NONE)).min_size);
    let tick = s.tick(q(WidgetState::NONE));
    let [thickness, _] = screen(tick.min_size);
    let tick_margin = if vertical {
        [tick.margin.left, tick.margin.right]
    } else {
        [tick.margin.top, tick.margin.bottom]
    };
    let thumb = |flags: WidgetState| rounded_or(s.thumb(q(flags)), radius);
    let groove = groove.unwrap_or(iced.rail.width);
    let rail_radius = rail_radius(groove, &iced.rail);
    let rail =
        |part: PartStyle, home: &'static str| Look::of(&rounded_or(part, rail_radius), home, None);
    // Round where the theme states no corners, as the handle is.
    let dot = |flags: WidgetState| -> Mapped<Option<Bar>> {
        let dot = s.thumb_dot(q(flags));
        let [Some(width), Some(height)] = dot.min_size else {
            return Ok(None);
        };
        Bar::of(
            &rounded_or(dot, width.min(height) / 2.0),
            "slider.thumb_dot",
        )
    };
    let parts = |flags: WidgetState| -> Mapped<PartsLook> {
        Ok(PartsLook {
            track: rail(s.track(q(flags)), "slider.track")?,
            active_track: rail(s.active_track(q(flags)), "slider.active_track")?,
            thumb: Look::of(&thumb(flags), "slider.thumb", None)?,
            dot: dot(flags)?,
            ticks: [
                fill_of(&s.tick(q(flags)), "slider.tick.fill")?,
                fill_of(&s.tick(q(flags | WidgetState::CHECKED)), "slider.tick.fill")?,
            ],
        })
    };
    let row = |pointer: WidgetState| -> Mapped<[PartsLook; 3]> {
        Ok([
            parts(pointer | FOCUS[0])?,
            parts(pointer | FOCUS[1])?,
            parts(pointer | FOCUS[2])?,
        ])
    };
    let states = || {
        let enabled = POINTER
            .into_iter()
            .flat_map(|pointer| FOCUS.map(|focus| pointer | focus));
        enabled.chain([WidgetState::DISABLED])
    };
    let moves = [
        PartMoves::of(
            r,
            ("slider.track(NONE).transition", "slider.track(NONE).fades"),
            states(),
            |flags| s.track(q(flags)),
        ),
        PartMoves::of(
            r,
            (
                "slider.active_track(NONE).transition",
                "slider.active_track(NONE).fades",
            ),
            states(),
            |flags| s.active_track(q(flags)),
        ),
        PartMoves::by_transition(r, "slider.thumb(NONE).transition", states(), |flags| {
            s.thumb(q(flags))
        }),
        PartMoves::of(
            r,
            (
                "slider.thumb_dot(NONE).transition",
                "slider.thumb_dot(NONE).fades",
            ),
            states(),
            |flags| s.thumb_dot(q(flags)),
        ),
    ];
    let fade = s
        .disabled_opacity
        .filter(|opacity| opacity.is_finite() && *opacity < 1.0)
        .map(|opacity| (opacity, r.colors.window.background.map(to_color)));
    Ok(SliderLook {
        states: [row(POINTER[0])?, row(POINTER[1])?, row(POINTER[2])?],
        held: row(WidgetState::PRESSED)?,
        thumb: FadedPart::of(
            r,
            &rest,
            ("slider.thumb(NONE).fades", MIXED),
            &THUMB_FLAGS,
            |flags| Look::of(&thumb(flags), "slider.thumb", None),
        )?,
        moves,
        disabled: parts(WidgetState::DISABLED)?,
        handle,
        space,
        groove,
        least: least.unwrap_or_default(),
        tick_length: s.tick_length,
        tick_length_above_only: s.tick_length_above_only.unwrap_or(s.tick_length),
        tick_thickness: thickness.unwrap_or(MARK_LINE),
        qt_raster: matches!(
            r.layout.raster_rule,
            Some(native_theme::RasterRule::QtRaster)
        ),
        tick_margin,
        rings: slider_rings(r, |flags| s.container(q(flags)), thumb, radius)?,
        fade,
        rtl: !vertical && r.context.direction == Direction::Rtl,
        rule: SliderAnswers::of(r),
        takes_tab: super::button::takes_tab(r),
        keys_rtl: r.context.direction == Direction::Rtl,
    })
}

/// A slider of the theme's look over a range of `T`, which Tab focuses.
/// Where the theme states `slider.interaction` `QSlider` (kde-breeze,
/// K918 to K921) a press of any button focuses it too, the arrows move it
/// by the single step (Left raising it from right to left, along either
/// orientation), Page Up and Page Down by the page step, Home and End to
/// the range's ends; a left press on the groove moves it one page step
/// towards the pointer, one on the handle holds the handle where it was
/// taken, a middle press puts the handle under the pointer and holds it,
/// and a notch of the wheel over it moves it three single steps, a page
/// step with Ctrl or Shift, a part of a notch its part of those single
/// steps, the whole ones moved (K919 measured a page step of 10 single
/// ones; a page step that is no whole number of single steps counts as its
/// share of them, which is not measured). The steps are
/// [`Slider::single_step`]'s and [`Slider::page_step`]'s, Qt's 1 and 10
/// where unset. Elsewhere it is iced's own slider: a left press puts the
/// value at the pointer and holds it, Up and Down with the pointer over it
/// and the wheel with Ctrl move it a step (`shift_step` with Shift), and it
/// takes no other key and no focus.
///
/// Under `WinUiSlider` a left press gives it the focus too, the arrows move
/// it by [`Slider::single_step`], [`Slider::step`] where unset, Right and Up
/// up, Left and Down down (Left and Right the other way round from right to
/// left), and Home and End to the range's ends; the page keys and the wheel
/// do nothing. Under `NsSlider` it is iced's own slider that Tab focuses, a
/// press giving it no focus, and Right, alone or with Option, raises the
/// focused value of a horizontal one by 5 % of the range, Page Up goes to
/// the greatest value and Page Down to the least; Left, Right from right to
/// left and on a vertical one, and another modifier, which were not
/// measured, do nothing, as in iced's own.
///
/// Under `GtkScale` (GN-93.1 to GN-93.3) a press of any button focuses it,
/// its ring shown for the press only where the last input before it was a key.
/// The arrows, `+` and `-` move it by [`Slider::single_step`]
/// ([`Slider::step`] where unset), with Ctrl by [`Slider::page_step`] (ten
/// steps where unset), as Page Up and Page Down do, Home and End to the
/// range's ends; from right to left Left raises the value and Right lowers
/// it. Each step of the wheel over it moves it by the page step, without the
/// focus too. A left press beside the handle puts the handle at the pointer
/// and holds it, on no step, one on the handle holds it where it was taken;
/// with Shift, and for the middle button, a press beside it moves the value
/// one page step towards the pointer, and the right button held there creeps
/// it that way. A vertical one's least value is at its top.
///
/// Where the theme states `button.takes_tab` `false` Tab passes it by.
/// The handle shows hovered while the pointer is over it, under `QSlider`
/// over its whole square box, the corners outside the round knob included
/// (K1113, K1114), the other parts while it is over the slider; each part goes from one
/// state's look to the next's by the fades it states, else by its
/// transition, the dot's size with it. With [`Slider::ticks`] it draws marks
/// beside the groove, which change at once. From right to left a horizontal one starts at its
/// right end.
pub struct Slider<'a, T, Message> {
    range: RangeInclusive<T>,
    value: T,
    on_change: Box<dyn Fn(T) -> Message + 'a>,
    on_release: Option<Message>,
    /// The step, as `f64`; `None` where `T` has no 1 and none is set.
    step: Option<f64>,
    /// The step of Page Up and Page Down; the step where unset.
    shift_step: Option<f64>,
    /// Under `QSlider` and `GtkScale`, and the first under `WinUiSlider`,
    /// the single step and the page step the application set ([`Slider::single_step`], [`Slider::page_step`]).
    qt_steps: [Option<f64>; 2],
    vertical: bool,
    enabled: bool,
    backdrop: Option<Color>,
    /// The marks' values, and the side they stand on.
    ticks: (Vec<f64>, TickSide),
    id: Option<widget::Id>,
    /// The looks along each orientation, horizontal first.
    looks: [Box<SliderLook>; 2],
}

impl<'a, T, Message> Slider<'a, T, Message>
where
    T: Copy + Into<f64> + FromPrimitive,
{
    /// A horizontal slider of `r` over `range` at `value`, which sends
    /// `on_change` with each new value; its step 1, as iced's slider's.
    ///
    /// # Errors
    ///
    /// [`crate::Unmapped`] where the theme states a value the slider cannot
    /// draw along either orientation, and, where `slider.disabled_opacity`
    /// is below 1, at `colors.window.background` where the theme states no
    /// window colour to fade a disabled slider over; [`Slider::backdrop`]
    /// gives one where the slider lies on another colour.
    pub fn new(
        r: &ResolvedTheme,
        range: RangeInclusive<T>,
        value: T,
        on_change: impl Fn(T) -> Message + 'a,
    ) -> Mapped<Self> {
        let looks = [
            Box::new(slider_look(r, Orientation::Horizontal)?),
            Box::new(slider_look(r, Orientation::Vertical)?),
        ];
        if looks
            .iter()
            .any(|look| look.fade.is_some_and(|(_, window)| window.is_none()))
        {
            return Err(crate::Unmapped("colors.window.background"));
        }
        let step = T::from_u8(1).map(Into::into);
        Ok(Self {
            range,
            value,
            on_change: Box::new(on_change),
            on_release: None,
            step,
            shift_step: None,
            qt_steps: [None; 2],
            vertical: false,
            enabled: true,
            backdrop: None,
            ticks: (Vec::new(), TickSide::Below),
            id: None,
            looks,
        })
    }

    /// The slider laid out vertically, its start at the bottom, as iced's
    /// `VerticalSlider`, or, where the theme states `slider.interaction`
    /// `GtkScale`, at the top, as GTK makes it (GN-93.1).
    #[must_use]
    pub fn vertical(mut self) -> Self {
        self.vertical = true;
        self
    }

    /// The step of a drag and of the arrow keys; under `GtkScale` of the
    /// keys alone, where [`Self::single_step`] is unset.
    #[must_use]
    pub fn step(mut self, step: impl Into<T>) -> Self {
        self.step = Some(step.into().into());
        self
    }

    /// The step of Page Up and Page Down; the step where unset.
    #[must_use]
    pub fn shift_step(mut self, step: impl Into<T>) -> Self {
        self.shift_step = Some(step.into().into());
        self
    }

    /// The single step where the theme states `slider.interaction`
    /// `QSlider`: the arrows' and a wheel line's, Qt's `singleStep`; 1 where
    /// unset, Qt's default. A drag and a middle press still round the value
    /// to [`Self::step`]. Under `WinUiSlider` the arrows' step, WinUI's
    /// `SmallChange`, and under `GtkScale` its step increment,
    /// [`Self::step`] where unset; elsewhere [`Self::step`] is the step of
    /// all.
    #[must_use]
    pub fn single_step(mut self, step: impl Into<T>) -> Self {
        let [single, _] = &mut self.qt_steps;
        *single = Some(step.into().into());
        self
    }

    /// The page step where the theme states `slider.interaction`
    /// `QSlider`: Page Up's and Page Down's, a press on the groove's and a
    /// wheel notch's with Ctrl or Shift, Qt's `pageStep`; 10 where unset,
    /// Qt's default. Under `GtkScale` its page increment, ten of its steps
    /// where unset (GN-93.1: GTK's own are 1 and 10). Elsewhere
    /// [`Self::shift_step`] is the step with Shift.
    #[must_use]
    pub fn page_step(mut self, step: impl Into<T>) -> Self {
        let [_, page] = &mut self.qt_steps;
        *page = Some(step.into().into());
        self
    }

    /// The single step and the page step under `QSlider`: the
    /// application's, else Qt's defaults ([`QT_STEPS`]).
    fn qt_steps(&self) -> (f64, f64) {
        let [single, page] = self.qt_steps;
        let [single_default, page_default] = QT_STEPS;
        (
            single.unwrap_or(single_default),
            page.unwrap_or(page_default),
        )
    }

    /// The message sent when a drag ends.
    #[must_use]
    pub fn on_release(mut self, message: Message) -> Self {
        self.on_release = Some(message);
        self
    }

    /// Whether the slider takes input: a disabled slider is drawn in the
    /// disabled look, answers no event and is no Tab stop.
    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// The opaque colour under the slider, over which a disabled slider is
    /// faded where `slider.disabled_opacity` is below 1; the window's,
    /// `colors.window.background`, where unset.
    #[must_use]
    pub fn backdrop(mut self, color: Color) -> Self {
        self.backdrop = Some(color);
        self
    }

    /// Tick marks at `values`, on `side` of the groove; a value outside the
    /// range or not finite is left out. A mark is drawn where the theme
    /// states its fill, in `slider.tick(CHECKED)`'s up to the value.
    #[must_use]
    pub fn ticks(mut self, values: impl IntoIterator<Item = T>, side: TickSide) -> Self {
        let (start, end) = self.ends();
        let (low, high) = (start.min(end), start.max(end));
        self.ticks = (
            values
                .into_iter()
                .map(Into::into)
                .filter(|v: &f64| v.is_finite() && (low..=high).contains(v))
                .collect(),
            side,
        );
        self
    }

    /// The slider's id, by which iced's focus operations find it.
    #[must_use]
    pub fn id(mut self, id: impl Into<widget::Id>) -> Self {
        self.id = Some(id.into());
        self
    }
}

/// A slider's layout: its bounds, its orientation, whether a horizontal one
/// starts at its right end and a vertical one at its top, the groove's centre
/// across it from the top (the left) and its size across.
struct Geometry {
    bounds: Rectangle,
    vertical: bool,
    rtl: bool,
    from_top: bool,
    centre: f32,
    across: f32,
}

impl Geometry {
    /// The slider's length.
    fn length(&self) -> f32 {
        if self.vertical {
            self.bounds.height
        } else {
            self.bounds.width
        }
    }

    /// How far along the slider, from its start, `point` lies.
    fn along(&self, point: Point) -> f32 {
        match (self.vertical, self.rtl, self.from_top) {
            (true, _, true) => point.y - self.bounds.y,
            (true, _, false) => self.bounds.y + self.bounds.height - point.y,
            (false, true, _) => self.bounds.x + self.bounds.width - point.x,
            (false, false, _) => point.x - self.bounds.x,
        }
    }

    /// Where the point `at` along the slider from its start lies, from the
    /// left of a horizontal one's window, the top of a vertical one's.
    fn screen(&self, at: f32) -> f32 {
        let b = self.bounds;
        match (self.vertical, self.rtl, self.from_top) {
            (true, _, true) => b.y + at,
            (true, _, false) => b.y + b.height - at,
            (false, true, _) => b.x + b.width - at,
            (false, false, _) => b.x + at,
        }
    }

    /// The rectangle `along` long from `from` along the slider and
    /// `across` wide from `over` across it from the top (the left).
    fn rect(&self, (from, along): (f32, f32), (over, across): (f32, f32)) -> Rectangle {
        let b = self.bounds;
        if self.vertical {
            Rectangle {
                x: b.x + over,
                y: if self.from_top {
                    b.y + from
                } else {
                    b.y + b.height - from - along
                },
                width: across,
                height: along,
            }
        } else {
            Rectangle {
                x: if self.rtl {
                    b.x + b.width - from - along
                } else {
                    b.x + from
                },
                y: b.y + over,
                width: along,
                height: across,
            }
        }
    }
}

/// The slider's own state: dragging, its focus, and the pointer's states
/// (the slider's and the handle's) at the last redraw request.
struct State {
    dragging: bool,
    /// Under `QSlider`, how far along the slider from the handle's centre
    /// the press that holds the handle went down; `None` where the value
    /// follows the pointer itself.
    grab: Option<f32>,
    /// The keyboard's modifiers, as the last event gave them.
    modifiers: keyboard::Modifiers,
    /// Under `QSlider`, the steps the wheel turned that are not yet whole,
    /// and whether they are page steps.
    wheel: (f32, bool),
    /// Under `QSlider`, a left press held on the groove, which repeats
    /// its page step.
    held: Option<Held>,
    /// Under `GtkScale`, the press that is held.
    gtk: Option<gtk::Press>,
    focus: Focus,
    /// Under `GtkScale`, by which a press's focus shows its ring.
    last_key: LastKey,
    pointer: Option<[usize; 2]>,
    /// The handle's fades.
    fades: Fades,
    /// The ways of the parts of [`SliderLook::moves`].
    ways: [PartFade; 4],
}

/// A left press held on the groove under `QSlider`.
#[derive(Clone, Copy)]
struct Held {
    /// The page step it moves the value by, up or down.
    toward: f64,
    /// When it steps again, the first time [`GROOVE_REPEAT`]'s 500 ms
    /// after the press.
    due: Instant,
}

/// The index into [`FOCUS`] of `focus`, as the window holds it.
fn focused(focus: Focus) -> usize {
    if !(focus.field && focus.window) {
        0
    } else if focus.by_key {
        2
    } else {
        1
    }
}

/// The states of the slider and of its handle with the pointer's indices into
/// [`POINTER`].
fn part_states(enabled: bool, pointer: [usize; 2], focus: Focus) -> [WidgetState; 2] {
    pointer.map(
        |pointer| match (POINTER.get(pointer), FOCUS.get(focused(focus))) {
            (Some(pointer), Some(focus)) if enabled => *pointer | *focus,
            _ => WidgetState::DISABLED,
        },
    )
}

impl<T, Message> Slider<'_, T, Message>
where
    T: Copy + Into<f64> + FromPrimitive,
{
    /// The range's start and end.
    fn ends(&self) -> (f64, f64) {
        ((*self.range.start()).into(), (*self.range.end()).into())
    }

    fn look(&self) -> Option<&SliderLook> {
        self.looks
            .get(usize::from(self.vertical))
            .map(|look| &**look)
    }

    fn rule(&self) -> SliderAnswers {
        self.look().map_or(SliderAnswers::Toolkit, |look| look.rule)
    }

    /// The slider's geometry in `bounds`: across it, the handle's space,
    /// the groove, the whole slider's least thickness, each with the groove
    /// in its middle, and, on each side that has them, the marks with their
    /// margins; where marks stand above (left of) the groove alone and
    /// reach beyond those, the slider as large as with marks
    /// `slider.tick_length` long and the groove's centre nearer them by
    /// what `slider.tick_length_above_only` takes off that length (S §3.1;
    /// kde-more.md K130: in 23 rows the groove at 9 to 14, the marks at 0
    /// to 7, row 22 empty).
    fn geometry(&self, bounds: Rectangle) -> Option<Geometry> {
        let look = self.look()?;
        let side = self.ticks.1;
        let marked = !self.ticks.0.is_empty();
        let [_, space] = look.space;
        let half = space.max(look.groove).max(look.least) / 2.0;
        let reach =
            look.groove / 2.0 + look.tick_margin[0] + look.tick_length + look.tick_margin[1];
        let extent = |shown: bool| {
            if marked && shown {
                half.max(reach)
            } else {
                half
            }
        };
        let before = extent(side.above());
        let shift = if side == TickSide::Above {
            (look.tick_length - look.tick_length_above_only)
                .max(0.0)
                .min(before - half)
        } else {
            0.0
        };
        Some(Geometry {
            bounds,
            vertical: self.vertical,
            rtl: look.rtl,
            from_top: look.rule == SliderAnswers::Gtk,
            centre: before - shift,
            across: before + extent(side.below()),
        })
    }

    /// Where `value` puts the handle's centre, from the slider's start: the
    /// centre of the handle's space, which ends at the slider's ends.
    fn position(&self, geometry: &Geometry, value: f64) -> Option<f32> {
        let [space, _] = self.look()?.space;
        let (start, end) = self.ends();
        let travel = (geometry.length() - space).max(0.0);
        let fraction = if end > start {
            ((value - start) / (end - start)).clamp(0.0, 1.0)
        } else {
            0.0
        };
        Some(space / 2.0 + travel * fraction as f32)
    }

    /// The value the handle's centre `along` the slider from its start
    /// gives, on `step` from the start.
    fn locate(&self, geometry: &Geometry, along: f32, step: Option<f64>) -> Option<f64> {
        let [space, _] = self.look()?.space;
        let (start, end) = self.ends();
        let travel = geometry.length() - space;
        let at = along - space / 2.0;
        let fraction = if travel > 0.0 {
            f64::from((at / travel).clamp(0.0, 1.0))
        } else {
            0.0
        };
        let value = start + fraction * (end - start);
        let stepped = match step {
            Some(step) if step.is_finite() && step > 0.0 => {
                start + ((value - start) / step).round() * step
            }
            _ => value,
        };
        Some(self.clamped(stepped))
    }

    /// The step iced's own slider takes: `shift_step` with Shift held,
    /// else the step.
    fn iced_step(&self, modifiers: keyboard::Modifiers) -> Option<f64> {
        if modifiers.shift() {
            self.shift_step.or(self.step)
        } else {
            self.step
        }
    }

    /// The value one of iced's own steps up or down from `value` gives,
    /// as iced's slider counts it: the whole steps of the value, one more
    /// or one fewer, held to the range (iced_widget 0.14.2
    /// `src/slider.rs`, `update`'s `increment` and `decrement`).
    fn iced_stepped(&self, value: f64, up: bool, modifiers: keyboard::Modifiers) -> Option<f64> {
        let step = self.iced_step(modifiers)?;
        if !(step.is_finite() && step > 0.0) {
            return None;
        }
        let steps = (value / step).round();
        let moved = step * if up { steps + 1.0 } else { steps - 1.0 };
        let (start, end) = self.ends();
        Some(if up { moved.min(end) } else { moved.max(start) })
    }

    /// `value` held to the range.
    fn clamped(&self, value: f64) -> f64 {
        let (start, end) = self.ends();
        value.clamp(start.min(end), start.max(end))
    }

    /// The value a key gives under the slider's rule, from `value`; `None`
    /// for a key that is not the focused slider's own there, and under
    /// `GtkScale`, whose keys are [`Self::gtk_keyed`]'s. From right to
    /// left Right lowers and Left raises, along either orientation (K246,
    /// K918). Under `NsSlider` only what was measured is its own: Right from
    /// left to right, alone or with Option, and the page keys alone.
    fn keyed(
        &self,
        (key, modifiers): (&keyboard::Key, keyboard::Modifiers),
        value: f64,
    ) -> Option<f64> {
        use SliderAnswers::{Gtk, Ns, Qt, Toolkit, WinUi};
        use keyboard::key::Named;
        let look = self.look()?;
        let (start, end) = self.ends();
        let keyboard::Key::Named(named) = key else {
            return None;
        };
        if look.rule == Ns {
            let right = *named == Named::ArrowRight;
            let option = right && modifiers == keyboard::Modifiers::ALT;
            let elsewhere = look.keys_rtl || self.vertical;
            if (right && elsewhere) || !(modifiers.is_empty() || option) {
                return None;
            }
        }
        let named = match named {
            Named::ArrowRight if look.keys_rtl => Named::ArrowLeft,
            Named::ArrowLeft if look.keys_rtl && look.rule != Ns => Named::ArrowRight,
            named => *named,
        };
        let step = match look.rule {
            Toolkit | Gtk => return None,
            Qt => self.qt_steps().0,
            WinUi => {
                let [single, _] = self.qt_steps;
                single.or(self.step)?
            }
            Ns => (end - start) * NS_STEP,
        };
        let (_, page) = self.qt_steps();
        let moved = match (named, look.rule) {
            (Named::ArrowRight, _) | (Named::ArrowUp, Qt | WinUi) => value + step,
            (Named::ArrowLeft | Named::ArrowDown, Qt | WinUi) => value - step,
            (Named::PageUp, Qt) => value + page,
            (Named::PageDown, Qt) => value - page,
            (Named::Home, Qt | WinUi) | (Named::PageDown, Ns) => start,
            (Named::End, Qt | WinUi) | (Named::PageUp, Ns) => end,
            _ => return None,
        };
        moved.is_finite().then(|| self.clamped(moved))
    }

    /// Moves the value as the press of `key` does on the focused slider of a
    /// rule with keys of its own; whether it is one of them.
    fn takes_key(
        &mut self,
        focus: Focus,
        key: (&keyboard::Key, keyboard::Modifiers),
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        if !focus.field {
            return false;
        }
        let Some(value) = self.keyed(key, self.value.into()) else {
            return false;
        };
        self.change(value, shell);
        shell.capture_event();
        true
    }

    /// The handle's rectangle at the slider's value.
    fn handle(&self, geometry: &Geometry) -> Option<Rectangle> {
        self.centred(geometry, self.look()?.handle)
    }

    /// The handle's square box at the slider's value, its space: a left
    /// press anywhere in it holds the handle under `QSlider`, at the
    /// corners outside the round handle drawn too, and 1 outside it is the
    /// groove's (kde-more.md K1015: Qt's 20 x 20 handle rect round
    /// kde-breeze's 18 px handle).
    fn handle_box(&self, geometry: &Geometry) -> Option<Rectangle> {
        self.centred(geometry, self.look()?.space)
    }

    /// The rectangle `along` long and `across` wide centred on the
    /// handle's centre at the slider's value, across on the groove's
    /// middle.
    fn centred(&self, geometry: &Geometry, [along, across]: [f32; 2]) -> Option<Rectangle> {
        let at = self.position(geometry, self.value.into())?;
        Some(geometry.rect(
            (at - along / 2.0, along),
            (geometry.centre - across / 2.0, across),
        ))
    }

    /// The pointer's states, the slider's and the handle's, as indices of
    /// [`POINTER`]. Under `QSlider` the handle is hovered over its whole
    /// square box, where a press holds it, the corners outside the round
    /// knob included, and nowhere outside it ([`Self::handle_box`];
    /// `SliderInteraction::QSlider`, "The hover": kde-more.md K1113,
    /// K1114); else over its drawn rectangle.
    fn pointer(&self, state: &State, geometry: &Geometry, cursor: mouse::Cursor) -> [usize; 2] {
        if state.dragging {
            [2, 2]
        } else {
            let over = |bounds: Option<Rectangle>| bounds.is_some_and(|b| cursor.is_over(b));
            let handle = if self.rule() == SliderAnswers::Qt {
                self.handle_box(geometry)
            } else {
                self.handle(geometry)
            };
            [
                usize::from(over(Some(geometry.bounds))),
                usize::from(over(handle)),
            ]
        }
    }

    /// Sends `value` where it differs from the slider's, and takes it.
    fn change(&mut self, value: f64, shell: &mut Shell<'_, Message>) {
        if (value - self.value.into()).abs() > f64::EPSILON
            && let Some(new) = T::from_f64(value)
        {
            shell.publish((self.on_change)(new));
            self.value = new;
        }
    }

    /// Moves the value by `toward`, a page step up or down, held to the
    /// range; whether it moved.
    fn page_moved(&mut self, toward: f64, shell: &mut Shell<'_, Message>) -> bool {
        let value: f64 = self.value.into();
        let moved = value + toward;
        if !moved.is_finite() {
            return false;
        }
        let moved = self.clamped(moved);
        let changes = (moved - value).abs() > f64::EPSILON;
        self.change(moved, shell);
        changes
    }

    /// Lets the handle go, where it is held, and sends the release message.
    fn let_go(&self, state: &mut State, shell: &mut Shell<'_, Message>)
    where
        Message: Clone,
    {
        if state.dragging {
            state.dragging = false;
            state.grab = None;
            if let Some(message) = &self.on_release {
                shell.publish(message.clone());
            }
        }
    }

    /// The events under `QSlider` (K918 to K921): a press of any button on
    /// the slider gives it the focus; a left press in the handle's box
    /// ([`Self::handle_box`], K1015) holds the handle where it was taken,
    /// one on the groove moves the value one page step towards the pointer
    /// and, while it is held, one more [`GROOVE_REPEAT`]'s 500 ms later and
    /// then every 50 ms, past the pointer up to the range's end (K1014,
    /// K1033), a middle press puts the handle under the pointer
    /// and holds it; the wheel over the slider, focused or not, moves it
    /// [`WHEEL_LINES`] single steps a notch, one page step with Ctrl or
    /// Shift, counted in single steps whose parts add up (K919: with Ctrl
    /// an angle of 60, half a notch, moves 5 of a page of 10, one of 15
    /// moves 1); with the focus the keys of
    /// [`Self::keyed`].
    fn qt_update(
        &mut self,
        state: &mut State,
        geometry: &Geometry,
        event: &Event,
        cursor: mouse::Cursor,
        shell: &mut Shell<'_, Message>,
    ) where
        Message: Clone,
    {
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(button)) => {
                let Some(point) = cursor.position_over(geometry.bounds) else {
                    return;
                };
                state.focus.focus();
                let at = self.position(geometry, self.value.into());
                match button {
                    mouse::Button::Left => {
                        let on_handle =
                            (self.handle_box(geometry)).is_some_and(|b| b.contains(point));
                        if on_handle {
                            state.dragging = true;
                            state.grab = at.map(|at| geometry.along(point) - at);
                        } else if let Some(at) = at {
                            let (_, page) = self.qt_steps();
                            let toward = if geometry.along(point) > at {
                                page
                            } else {
                                -page
                            };
                            if self.page_moved(toward, shell)
                                && let Some(due) = Instant::now().checked_add(GROOVE_REPEAT[0])
                            {
                                state.held = Some(Held { toward, due });
                                shell.request_redraw_at(due);
                            }
                        }
                    }
                    mouse::Button::Middle => {
                        state.dragging = true;
                        state.grab = None;
                        if let Some(value) = self.locate(geometry, geometry.along(point), self.step)
                        {
                            self.change(value, shell);
                        }
                    }
                    _ => {}
                }
                shell.capture_event();
            }
            Event::Touch(touch::Event::FingerPressed { .. }) => {
                if let Some(point) = cursor.position_over(geometry.bounds) {
                    state.focus.focus();
                    state.dragging = true;
                    state.grab = None;
                    if let Some(value) = self.locate(geometry, geometry.along(point), self.step) {
                        self.change(value, shell);
                    }
                    shell.capture_event();
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(
                mouse::Button::Left | mouse::Button::Middle,
            ))
            | Event::Touch(touch::Event::FingerLifted { .. } | touch::Event::FingerLost { .. }) => {
                state.held = None;
                self.let_go(state, shell);
            }
            Event::Window(window::Event::Unfocused) => state.held = None,
            Event::Window(window::Event::RedrawRequested(now)) => {
                let Some(held) = state.held else {
                    return;
                };
                let due = held.due;
                let next = if *now < due {
                    Some(due)
                } else {
                    if !self.page_moved(held.toward, shell) {
                        state.held = None;
                        return;
                    }
                    due.checked_add(GROOVE_REPEAT[1])
                        .filter(|next| next > now)
                        .or_else(|| now.checked_add(GROOVE_REPEAT[1]))
                };
                state.held = next.map(|due| Held { due, ..held });
                if let Some(next) = next {
                    shell.request_redraw_at(next);
                }
            }
            Event::Mouse(mouse::Event::CursorMoved { .. })
            | Event::Touch(touch::Event::FingerMoved { .. }) => {
                if state.dragging {
                    let grab = state.grab.unwrap_or_default();
                    if let Some(value) = (cursor.land().position()).and_then(|point| {
                        self.locate(geometry, geometry.along(point) - grab, self.step)
                    }) {
                        self.change(value, shell);
                    }
                    shell.capture_event();
                }
            }
            Event::Mouse(mouse::Event::WheelScrolled {
                delta: mouse::ScrollDelta::Lines { x, y },
            }) if cursor.is_over(geometry.bounds) => {
                // A sideways turn to the left, winit's positive x (its X11
                // button 6), lowers the value, to the right raises it, on
                // either orientation (K1013); a turn on both axes at
                // once, not measured, by its vertical part.
                let turn = if *y == 0.0 { -*x } else { *y };
                let pages = state.modifiers.control() || state.modifiers.shift();
                let (step, page) = self.qt_steps();
                let (sum, were_pages) = state.wheel;
                let sum = if were_pages == pages { sum } else { 0.0 };
                let per_notch = if pages {
                    (page / step) as f32
                } else {
                    WHEEL_LINES
                };
                let sum = sum + turn * per_notch;
                let (whole, rest) = if sum.is_finite() {
                    (sum.trunc(), sum - sum.trunc())
                } else {
                    (0.0, 0.0)
                };
                state.wheel = (rest, pages);
                if whole != 0.0 {
                    let value: f64 = self.value.into();
                    let moved = value + f64::from(whole) * step;
                    if moved.is_finite() {
                        self.change(self.clamped(moved), shell);
                    }
                }
                shell.capture_event();
            }
            Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) => {
                self.takes_key(state.focus, (key, *modifiers), shell);
            }
            _ => {}
        }
    }

    /// The events as iced's own slider takes them (iced_widget 0.14.2
    /// `src/slider.rs`, `update`): a left press on the slider puts the value
    /// at the pointer and holds it there, on [`Self::iced_step`], and takes
    /// no focus; with Command (Ctrl) held it changes nothing, as iced's sets
    /// the default value, which this slider has none of; the wheel with Ctrl
    /// held over the slider, and Up and Down with the pointer over it, move
    /// it one of iced's steps ([`Self::iced_stepped`]). Under WinUI's rule
    /// the press gives the focus, whatever is held, its value on the step
    /// alone, and neither the wheel nor the pointer over it gives a key a
    /// meaning. The keys of [`Self::keyed`] come first.
    fn iced_update(
        &mut self,
        state: &mut State,
        geometry: &Geometry,
        event: &Event,
        cursor: mouse::Cursor,
        shell: &mut Shell<'_, Message>,
    ) where
        Message: Clone,
    {
        use keyboard::key::Named;
        let winui = self.rule() == SliderAnswers::WinUi;
        let step = if winui {
            self.step
        } else {
            self.iced_step(state.modifiers)
        };
        match event {
            Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. })
                if self.takes_key(state.focus, (key, *modifiers), shell) => {}
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. }) => {
                if let Some(point) = cursor.position_over(geometry.bounds) {
                    if winui {
                        state.focus.focus();
                    }
                    if state.modifiers.command() && !winui {
                        state.dragging = false;
                    } else {
                        state.dragging = true;
                        state.grab = None;
                        if let Some(value) = self.locate(geometry, geometry.along(point), step) {
                            self.change(value, shell);
                        }
                    }
                    shell.capture_event();
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerLifted { .. } | touch::Event::FingerLost { .. }) => {
                self.let_go(state, shell);
            }
            Event::Mouse(mouse::Event::CursorMoved { .. })
            | Event::Touch(touch::Event::FingerMoved { .. }) => {
                if state.dragging {
                    if let Some(value) = (cursor.land().position())
                        .and_then(|point| self.locate(geometry, geometry.along(point), step))
                    {
                        self.change(value, shell);
                    }
                    shell.capture_event();
                }
            }
            Event::Mouse(mouse::Event::WheelScrolled { delta })
                if !winui && state.modifiers.control() && cursor.is_over(geometry.bounds) =>
            {
                let (mouse::ScrollDelta::Lines { y, .. } | mouse::ScrollDelta::Pixels { y, .. }) =
                    delta;
                let value = self.value.into();
                if let Some(value) = self.iced_stepped(value, *y >= 0.0, state.modifiers) {
                    self.change(value, shell);
                }
                shell.capture_event();
            }
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(named @ (Named::ArrowUp | Named::ArrowDown)),
                ..
            }) if !winui && cursor.is_over(geometry.bounds) => {
                let up = *named == Named::ArrowUp;
                if let Some(value) = self.iced_stepped(self.value.into(), up, state.modifiers) {
                    self.change(value, shell);
                }
                shell.capture_event();
            }
            _ => {}
        }
    }
}

/// The part of its range Right raises a slider by under `NsSlider`
/// (`SliderInteraction::NsSlider`).
const NS_STEP: f64 = 0.05;

/// The single steps one notch of the wheel moves a slider under `QSlider`:
/// the system's wheel lines, three (kde-more.md K919).
const WHEEL_LINES: f32 = 3.0;

/// When a left press held on the groove under `QSlider` repeats its page
/// step: 500 ms after the press, then every 50 ms
/// (`SliderInteraction::QSlider`; kde-more.md K1033, the coordinator's
/// ruling of 2026-12-25: Qt's `QAbstractSlider::setRepeatAction`'s
/// `thresholdTime = 500` and `repeatTime = 50`; K977 and K1014 read 475
/// to 532 ms, then 42 to 58).
const GROOVE_REPEAT: [Duration; 2] = [Duration::from_millis(500), Duration::from_millis(50)];

/// Qt's defaults of a slider's single step and page step, 1 and 10 (Qt 6
/// documentation, `QAbstractSlider`'s `singleStep` and `pageStep`
/// properties; datums decision §15), in which K918 to K921 were measured.
const QT_STEPS: [f64; 2] = [1.0, 10.0];

impl<T, Message, Renderer> Widget<Message, Theme, Renderer> for Slider<'_, T, Message>
where
    T: Copy + Into<f64> + FromPrimitive,
    Message: Clone,
    Renderer: iced_core::Renderer,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            dragging: false,
            grab: None,
            modifiers: keyboard::Modifiers::empty(),
            wheel: (0.0, false),
            held: None,
            gtk: None,
            focus: Focus::default(),
            last_key: LastKey::default(),
            pointer: None,
            fades: Fades::default(),
            ways: Default::default(),
        })
    }

    fn size(&self) -> Size<Length> {
        if self.vertical {
            Size::new(Length::Shrink, Length::Fill)
        } else {
            Size::new(Length::Fill, Length::Shrink)
        }
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let across = match self.geometry(Rectangle::default()) {
            Some(geometry) => Length::Fixed(geometry.across),
            None => Length::Shrink,
        };
        if self.vertical {
            layout::atomic(limits, across, Length::Fill)
        } else {
            layout::atomic(limits, Length::Fill, across)
        }
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        _renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        // iced 0.14's own slider takes no focus (iced_widget 0.14.2
        // `src/slider.rs` reports no focusable).
        if self.enabled
            && self.rule() != SliderAnswers::Toolkit
            && let Some(state) = state_mut::<State>(tree)
            && (state.focus.field || self.look().is_some_and(|look| look.takes_tab))
        {
            operation.focusable(self.id.as_ref(), layout.bounds(), &mut state.focus);
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _renderer: &Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        let Some(geometry) = self.geometry(layout.bounds()) else {
            return;
        };
        let Some(state) = state_mut::<State>(tree) else {
            return;
        };
        let before = state.focus;
        let key_before = state.last_key.pressed();
        state.last_key.hear(event);
        let stays = self
            .look()
            .map_or([[None; 2]; 2], |look| look.rings.map(rings_stay));
        state.focus.see(event, &stays, shell);
        match event {
            Event::Window(window::Event::Focused) => state.focus.window = true,
            Event::Window(window::Event::Unfocused) => state.focus.window = false,
            _ => {}
        }
        // A press elsewhere takes the focus even where a widget before this
        // one captured it, as iced's text input lets it go: iced's `Column`
        // hands every child each event.
        if let Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
        | Event::Touch(touch::Event::FingerPressed { .. }) = event
            && cursor.position_over(geometry.bounds).is_none()
        {
            state.focus.unfocus();
        }
        if let Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) = event {
            state.modifiers = *modifiers;
        }
        let rule = self.rule();
        // A theme switched to one that states no interaction leaves no
        // focus, as the slider takes none there ([`Self::operate`]).
        if rule == SliderAnswers::Toolkit {
            state.focus.unfocus();
        }
        // Nor is a press kept held on the groove, whose release iced's own
        // slider would not see.
        if rule != SliderAnswers::Qt {
            state.held = None;
        }
        state.gtk = (state.gtk)
            .filter(|press| rule == SliderAnswers::Gtk && self.enabled && press.lasts(event));
        // A release ends a press held on the groove and a drag of the
        // handle wherever it lands, one another widget captured included,
        // as iced's own slider sees every release.
        if let Event::Mouse(mouse::Event::ButtonReleased(
            mouse::Button::Left | mouse::Button::Middle,
        ))
        | Event::Touch(touch::Event::FingerLifted { .. } | touch::Event::FingerLost { .. }) =
            event
        {
            state.held = None;
            if shell.is_event_captured() {
                self.let_go(state, shell);
            }
        }
        if !self.enabled {
            state.focus.unfocus();
            state.dragging = false;
            state.held = None;
        } else if !shell.is_event_captured() {
            match rule {
                SliderAnswers::Qt => self.qt_update(state, &geometry, event, cursor, shell),
                SliderAnswers::Gtk => {
                    let event = (event, key_before);
                    self.gtk_update(state, &geometry, event, cursor, shell);
                }
                SliderAnswers::Toolkit | SliderAnswers::WinUi | SliderAnswers::Ns => {
                    self.iced_update(state, &geometry, event, cursor, shell);
                }
            }
        }
        let pointer = self.pointer(state, &geometry, cursor);
        (state.focus).come_and_go(event, &stays, shell);
        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            state.pointer = Some(pointer);
            if let Some(look) = self.look() {
                let [slider, handle] = part_states(self.enabled, pointer, state.focus);
                let mut running = (look.thumb.as_ref())
                    .is_some_and(|thumb| state.fades.frame(&thumb.runs, handle, *now).1);
                let states = [slider, slider, handle, handle];
                for ((way, moves), shown) in state.ways.iter_mut().zip(&look.moves).zip(states) {
                    running |= way.frame(moves.as_ref(), shown, *now);
                }
                if running {
                    shell.request_redraw();
                }
            }
        } else if state.pointer.is_some_and(|last| last != pointer) || state.focus != before {
            shell.request_redraw();
        }
    }

    /// The groove, the filled part up to the handle's centre, the marks,
    /// the handle, and the focus ring round the handle or the slider.
    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        // What the slider paints is cut to its box below scale 1 (CHILD).
        let _widget = crate::scale::widget_drawn(layout.bounds());
        let (Some(state), Some(look), Some(geometry)) = (
            state_of::<State>(tree),
            self.look(),
            self.geometry(layout.bounds()),
        ) else {
            return;
        };
        let focus = Focus {
            field: state.focus.field && self.enabled,
            ..state.focus
        };
        let [slider, handle] = state.pointer.unwrap_or_default();
        let at = |state: WidgetState| -> PartsLook {
            if !state.contains(WidgetState::DISABLED) {
                return look.enabled_at(state).clone();
            }
            let [[rest, ..], ..] = &look.states;
            match look.fade {
                Some((opacity, window)) => match self.backdrop.or(window) {
                    Some(backdrop) => look.disabled.dimmed_over(rest, backdrop, opacity),
                    None => look.disabled.clone(),
                },
                None => look.disabled.clone(),
            }
        };
        let [slider, handle] = part_states(self.enabled, [slider, handle], focus);
        let (mut parts, held) = (at(slider), at(handle));
        let [track, active_track, knob, dot] = &state.ways;
        let [track_moves, active_moves, knob_moves, dot_moves] = &look.moves;
        let moved = |way: &PartFade, moves: &Option<PartMoves>, part: fn(PartsLook) -> Look| {
            way.look(moves.as_ref(), slider, |state| part(at(state)))
        };
        if let Some(way) = moved(track, track_moves, |parts| parts.track) {
            parts.track = way;
        }
        if let Some(way) = moved(active_track, active_moves, |parts| parts.active_track) {
            parts.active_track = way;
        }
        let thumb = match &look.thumb {
            Some(thumb) if self.enabled => thumb.look(&state.fades, handle, &held.thumb),
            _ => (knob.look(knob_moves.as_ref(), handle, |state| at(state).thumb))
                .unwrap_or(held.thumb),
        };
        let dot = (held.dot)
            .map(|own| own.on_its_way(dot, dot_moves.as_ref(), handle, |state| at(state).dot));
        let value: f64 = self.value.into();
        let Some(centre) = self.position(&geometry, value) else {
            return;
        };
        let (values, side) = &self.ticks;
        let scale = crate::scale::current();
        // A mark starts on a whole pixel along the slider, so that a line
        // as thin as one is drawn whole: centred on its value's position
        // `centre` (on the screen, from the left or the top), a line of an
        // odd number of pixels on the pixel that starts there, as Breeze
        // draws its 1 px marks (kde-more.md K130: at 10 for a centre 10 from
        // the end), with no tie for rounding to break; where the theme states
        // `layout.raster_rule` `QtRaster`, else centred on it as it falls.
        let qt = look.qt_raster;
        let start = |centre: f32| {
            if qt && scale.is_finite() && scale > 0.0 {
                ((centre * scale) - (look.tick_thickness * scale / 2.0).floor()).round() / scale
            } else {
                centre - look.tick_thickness / 2.0
            }
        };
        // A mark the slider's edge would cut is drawn as far as the edge. A
        // mark narrower than a pixel is drawn on the pixel that holds the
        // whole logical pixel it starts on at scale 1, at its share
        // (`thin_pen` at the coordinate Qt draws it at; probes P18 and P21c:
        // K130's marks at 10, 46 and 82 on 7, 34, 61 at 0.75 and 5, 23, 41
        // at 0.5). Across the slider such a mark below scale 1 takes the
        // device pixels from floor(s × u0) to floor(s × u1), u0 and u1 the
        // first and the last pixel it covers at scale 1 in the window, cut
        // to the slider's device span ([`span`]), as Qt's aliased line of
        // pen 1 between its recorded ends (probe F4, K428: 852 of 852
        // readings at the end away from the groove; the third amendment on
        // scales below 1, item 4).
        let moved = crate::scale::scrolled();
        let (along_moved, across_moved) = if geometry.vertical {
            (moved, 0.0)
        } else {
            (0.0, moved)
        };
        let mark = |at: f32, over: f32, long: f32| {
            let from = over.max(0.0);
            let length = (over + long).min(geometry.across) - from;
            let mut bounds = geometry.rect(
                (at - look.tick_thickness / 2.0, look.tick_thickness),
                (from, length),
            );
            let b = geometry.bounds;
            let centre = geometry.screen(at);
            let mut line = bounds;
            let whole = (centre - along_moved - (look.tick_thickness / 2.0).floor()).round();
            let thin = thin_pen(look.tick_thickness, whole, scale);
            let s = device_scale(scale);
            let at = |pixel: f64| (pixel / s) as f32;
            let across = thin.filter(|_| scale < 1.0).map(|_| {
                let (edge, extent) = if geometry.vertical {
                    (b.x, b.width)
                } else {
                    (b.y - across_moved, b.height)
                };
                let (first, end) = span(edge, extent, scale);
                let pixel = |u: f32| (s * f64::from(edge + u)).floor();
                let first = pixel(over).max(first);
                let end = (pixel(over + long - 1.0) + 1.0).min(end);
                (at(first) + across_moved, at((end - first).max(0.0)))
            });
            if geometry.vertical {
                bounds.y = start(centre);
                if let Some((pixel, _)) = thin {
                    line.y = at(pixel) + along_moved;
                    line.height = 1.0 / scale;
                }
                if let Some((x, wide)) = across {
                    line.x = x;
                    line.width = wide;
                }
            } else {
                bounds.x = start(centre);
                if let Some((pixel, _)) = thin {
                    line.x = at(pixel);
                    line.width = 1.0 / scale;
                }
                if let Some((y, high)) = across {
                    line.y = y;
                    line.height = high;
                }
            }
            let shown = across.map_or(length, |(_, extent)| extent);
            (shown > 0.0).then_some(match thin {
                Some((_, share)) => (line, Some(share)),
                None => (bounds, None),
            })
        };
        let toward = look.groove / 2.0 + look.tick_margin[0];
        let above = if *side == TickSide::Above {
            look.tick_length_above_only
        } else {
            look.tick_length
        };
        let sides = [
            (side.above(), geometry.centre - toward - above, above),
            (side.below(), geometry.centre + toward, look.tick_length),
        ];
        let marks = |renderer: &mut Renderer| {
            for value_at in values {
                let (Some(at), Some(color)) = (
                    self.position(&geometry, *value_at),
                    parts
                        .ticks
                        .get(usize::from(*value_at <= value))
                        .copied()
                        .flatten(),
                ) else {
                    continue;
                };
                for (shown, over, long) in sides {
                    if let Some((bounds, share)) = mark(at, over, long).filter(|_| shown) {
                        let color = match share {
                            Some(share) => color.scale_alpha(share),
                            None => color,
                        };
                        renderer.fill_quad(
                            Quad {
                                bounds,
                                snap: true,
                                ..Quad::default()
                            },
                            Background::Color(ink(color)),
                        );
                    }
                }
            }
        };
        let groove = |renderer: &mut Renderer| {
            let groove = (geometry.centre - look.groove / 2.0, look.groove);
            paint_part(
                renderer,
                geometry.rect((0.0, geometry.length()), groove),
                &parts.track,
            );
            paint_part(
                renderer,
                geometry.rect((0.0, centre), groove),
                &parts.active_track,
            );
        };
        // The groove over the marks, as Breeze draws it, where the theme
        // states `layout.raster_rule` `QtRaster`: below scale 1 a mark's end
        // at the groove may fall in the groove's rows (K428). Else the
        // groove first and the marks over it.
        if qt {
            marks(renderer);
            groove(renderer);
        } else {
            groove(renderer);
            marks(renderer);
        }
        let Some(handle_bounds) = self.handle(&geometry) else {
            return;
        };
        paint_part(renderer, handle_bounds, &thumb);
        if let Some(dot) = dot {
            dot.paint(renderer, dot.centred(handle_bounds));
        }
        for ((pointer, key), around) in look.rings.into_iter().zip([geometry.bounds, handle_bounds])
        {
            let Some(ring) = focus.shown(pointer, key) else {
                continue;
            };
            for (quad, background) in [ring.quad(around), ring.inner_quad(around)]
                .into_iter()
                .flatten()
            {
                renderer.fill_quad(quad, background);
            }
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        if !self.enabled {
            mouse::Interaction::default()
        } else if state_of::<State>(tree).is_some_and(|state| state.dragging) {
            mouse::Interaction::Grabbing
        } else if cursor.is_over(layout.bounds()) {
            mouse::Interaction::Grab
        } else {
            mouse::Interaction::default()
        }
    }
}

impl<'a, T, Message, Renderer> From<Slider<'a, T, Message>>
    for Element<'a, Message, Theme, Renderer>
where
    T: Copy + Into<f64> + FromPrimitive + 'a,
    Message: Clone + 'a,
    Renderer: iced_core::Renderer + 'a,
{
    fn from(slider: Slider<'a, T, Message>) -> Self {
        Element::new(slider)
    }
}

#[cfg(test)]
pub(crate) mod tests;
