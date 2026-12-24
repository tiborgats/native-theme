//! [`Slider`]: a slider in the theme's look that takes the keyboard focus:
//! its groove, filled part, handle and tick marks as `slider.*` states them
//! at rest, hovered, pressed, focused and disabled, and the handle's focus
//! ring.

use std::ops::RangeInclusive;

use iced_core::layout::{self, Layout};
use iced_core::renderer::{self, Quad};
use iced_core::widget::operation::Focusable as _;
use iced_core::widget::{self, Operation, Tree, tree};
use iced_core::{
    Background, Clipboard, Color, Element, Event, Length, Point, Rectangle, Shell, Size, Theme,
    Widget, keyboard, mouse, touch, window,
};
use native_theme::{
    Corners, Direction, Orientation, PartStated, ResolvedTheme, StyleQuery, WidgetState,
};
use num_traits::FromPrimitive;

use super::text_field::{state_mut, state_of};
use crate::fade::{FadedPart, Fades};
use crate::focus_ring::{Focus, RingLook, key_or_pointer};
use crate::opacity::ink;
use crate::paint::{Look, paint_part, thin_pen};
use crate::scale::{device_scale, span};
use crate::toolkit::styles::faded_as_one;
use crate::{Mapped, RingHomes, fill_of, part_ring_look, to_color};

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
    /// A mark's colour past the value and up to it (`CHECKED`); `None`
    /// where the theme states no fill, and no mark is drawn.
    pub(crate) ticks: [Option<Color>; 2],
}

impl PartsLook {
    /// These parts faded by `opacity` as one slider over `backdrop`
    /// ([`Look::faded_over`]).
    fn faded_over(&self, backdrop: Color, opacity: f32) -> Self {
        Self {
            track: self.track.clone().faded_over(backdrop, opacity),
            active_track: self.active_track.clone().faded_over(backdrop, opacity),
            thumb: self.thumb.clone().faded_over(backdrop, opacity),
            ticks: self
                .ticks
                .map(|tick| tick.map(|tick| faded_as_one(backdrop, backdrop, tick, opacity))),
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
    /// The handle's fades, where the theme states them.
    thumb: Option<FadedPart>,
    /// The parts while disabled.
    pub(crate) disabled: PartsLook,
    /// The handle's size along the slider and across it.
    handle: [f32; 2],
    /// The handle's space along the slider and across it: its size with
    /// `slider.thumb`'s margin on both sides, in which it is centred.
    space: [f32; 2],
    /// The groove's thickness across the slider.
    groove: f32,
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
    /// The focus ring at `FOCUSED` and at `FOCUS_VISIBLE`.
    pub(crate) rings: (Option<RingLook>, Option<RingLook>),
    /// The rings go round the handle, whose part states its own focus;
    /// else round the whole slider.
    ring_on_handle: bool,
    /// `slider.disabled_opacity` where it is below 1, by which the disabled
    /// slider is faded as one, and the window's colour it is faded over
    /// where the theme states one.
    fade: Option<(f32, Option<Color>)>,
    /// A horizontal slider in a right-to-left context: its start is its
    /// right end.
    rtl: bool,
}

/// The [`SliderLook`] of a slider of `r` along `orientation`, each part
/// asked with the orientation: in each state the track's, the filled
/// part's and the handle's look ([`Look::of`]: a per-side line
/// meeting a rounded corner drawn as none; a handle whose corners the
/// theme leaves unstated is round, as `styles::slider` draws it) and the
/// marks' fill, past the value and up to it (`CHECKED`); the handle's
/// least size, iced's own handle's where unstated, and its space, that size
/// with `slider.thumb`'s margin on both sides; the groove's least size
/// across the slider (its height horizontal, its width vertical), iced's
/// own rail's where unstated; a mark `slider.tick_length` long
/// (`slider.tick_length_above_only` where the marks stand above or left of
/// the groove alone, where stated) and as thick
/// as `slider.tick`'s least size along the slider, 1 px where unstated;
/// the mark's margin toward the groove and away from it (`top` and
/// `bottom` horizontal, `left` and `right` vertical, as the theme writes it
/// for marks below or right of the groove); the handle's focus ring where
/// its part states one, else the global ring round the whole slider
/// ([`part_ring_look`]).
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
    let tick = s.tick(q(WidgetState::NONE));
    let [thickness, _] = screen(tick.min_size);
    let tick_margin = if vertical {
        [tick.margin.left, tick.margin.right]
    } else {
        [tick.margin.top, tick.margin.bottom]
    };
    let thumb = |flags: WidgetState| {
        let mut thumb = s.thumb(q(flags));
        if !thumb.stated.contains(PartStated::CORNERS) {
            thumb.corners = Corners::uniform(radius);
            thumb.stated |= PartStated::CORNERS;
        }
        thumb
    };
    let parts = |flags: WidgetState| -> Mapped<PartsLook> {
        Ok(PartsLook {
            track: Look::of(&s.track(q(flags)), "slider.track", None)?,
            active_track: Look::of(&s.active_track(q(flags)), "slider.active_track", None)?,
            thumb: Look::of(&thumb(flags), "slider.thumb", None)?,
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
    let ring_on_handle = thumb(WidgetState::FOCUSED)
        .stated
        .contains(PartStated::FOCUS);
    let ring_radius = if ring_on_handle { radius } else { 0.0 };
    let ring =
        |flags: WidgetState| part_ring_look(r, &thumb(flags), RingHomes::SLIDER_THUMB, ring_radius);
    let fade = s
        .disabled_opacity
        .filter(|opacity| opacity.is_finite() && *opacity < 1.0)
        .map(|opacity| (opacity, r.colors.window.background.map(to_color)));
    Ok(SliderLook {
        states: [row(POINTER[0])?, row(POINTER[1])?, row(POINTER[2])?],
        thumb: FadedPart::of(
            r,
            &rest,
            "slider.thumb(NONE).fades",
            &THUMB_FLAGS,
            |flags| Look::of(&thumb(flags), "slider.thumb", None),
        )?,
        disabled: parts(WidgetState::DISABLED)?,
        handle,
        space,
        groove: groove.unwrap_or(iced.rail.width),
        tick_length: s.tick_length,
        tick_length_above_only: s.tick_length_above_only.unwrap_or(s.tick_length),
        tick_thickness: thickness.unwrap_or(MARK_LINE),
        qt_raster: matches!(
            r.layout.raster_rule,
            Some(native_theme::RasterRule::QtRaster)
        ),
        tick_margin,
        rings: (
            ring(WidgetState::FOCUSED)?,
            ring(WidgetState::FOCUS_VISIBLE)?,
        ),
        ring_on_handle,
        fade,
        rtl: !vertical && r.context.direction == Direction::Rtl,
    })
}

/// A slider of the theme's look over a range of `T`, which takes the
/// keyboard focus: Tab and a press focus it, the arrows move it by `step`,
/// Page Up and Page Down by `shift_step`, Home and End to the range's ends.
/// The handle shows hovered while the pointer is over it, the other parts
/// while it is over the slider. With [`Slider::ticks`] it draws marks
/// beside the groove. From right to left a horizontal one starts at its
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
            vertical: false,
            enabled: true,
            backdrop: None,
            ticks: (Vec::new(), TickSide::Below),
            id: None,
            looks,
        })
    }

    /// The slider laid out vertically, its start at the bottom, as iced's
    /// `VerticalSlider`.
    #[must_use]
    pub fn vertical(mut self) -> Self {
        self.vertical = true;
        self
    }

    /// The step of a drag and of the arrow keys.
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

/// A slider's layout: its bounds, its orientation, whether it starts at its
/// right end, the groove's centre across it from the top (the left) and its
/// size across.
struct Geometry {
    bounds: Rectangle,
    vertical: bool,
    rtl: bool,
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
        if self.vertical {
            self.bounds.y + self.bounds.height - point.y
        } else if self.rtl {
            self.bounds.x + self.bounds.width - point.x
        } else {
            point.x - self.bounds.x
        }
    }

    /// The rectangle `along` long from `from` along the slider and
    /// `across` wide from `over` across it from the top (the left).
    fn rect(&self, (from, along): (f32, f32), (over, across): (f32, f32)) -> Rectangle {
        let b = self.bounds;
        if self.vertical {
            Rectangle {
                x: b.x + over,
                y: b.y + b.height - from - along,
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
    focus: Focus,
    pointer: Option<[usize; 2]>,
    /// The handle's fades.
    fades: Fades,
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

/// The state of the handle with the pointer's index into [`POINTER`].
fn thumb_state(enabled: bool, pointer: usize, focus: Focus) -> WidgetState {
    match (POINTER.get(pointer), FOCUS.get(focused(focus))) {
        (Some(pointer), Some(focus)) if enabled => *pointer | *focus,
        _ => WidgetState::DISABLED,
    }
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

    /// The slider's geometry in `bounds`: across it, the handle's space,
    /// the groove and, on each side that has them, the marks with their
    /// margins; where marks stand above (left of) the groove alone and
    /// reach beyond the handle's space, the slider as large as with marks
    /// `slider.tick_length` long and the groove's centre nearer them by
    /// what `slider.tick_length_above_only` takes off that length (S §3.1;
    /// kde-more.md K130: in 23 rows the groove at 9 to 14, the marks at 0
    /// to 7, row 22 empty).
    fn geometry(&self, bounds: Rectangle) -> Option<Geometry> {
        let look = self.look()?;
        let side = self.ticks.1;
        let marked = !self.ticks.0.is_empty();
        let [_, space] = look.space;
        let half = (space / 2.0).max(look.groove / 2.0);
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

    /// The value the pointer at `point` gives, on the step from the start.
    fn locate(&self, geometry: &Geometry, point: Point) -> Option<f64> {
        let [space, _] = self.look()?.space;
        let (start, end) = self.ends();
        let travel = geometry.length() - space;
        let at = geometry.along(point) - space / 2.0;
        let fraction = if travel > 0.0 {
            f64::from((at / travel).clamp(0.0, 1.0))
        } else {
            0.0
        };
        let value = start + fraction * (end - start);
        let stepped = match self.step {
            Some(step) if step.is_finite() && step > 0.0 => {
                start + ((value - start) / step).round() * step
            }
            _ => value,
        };
        Some(self.clamped(stepped))
    }

    /// `value` held to the range.
    fn clamped(&self, value: f64) -> f64 {
        let (start, end) = self.ends();
        value.clamp(start.min(end), start.max(end))
    }

    /// The value a key gives, from `value`; `None` for a key that does not
    /// move the slider. Right and Left go to where the handle then stands:
    /// from right to left Right lowers.
    fn keyed(&self, key: &keyboard::Key, value: f64) -> Option<f64> {
        use keyboard::key::Named;
        let (start, end) = self.ends();
        let key = match key {
            keyboard::Key::Named(Named::ArrowRight) if self.look()?.rtl => {
                &keyboard::Key::Named(Named::ArrowLeft)
            }
            keyboard::Key::Named(Named::ArrowLeft) if self.look()?.rtl => {
                &keyboard::Key::Named(Named::ArrowRight)
            }
            key => key,
        };
        let step = || self.step;
        let page = || self.shift_step.or(self.step);
        let moved = match key {
            keyboard::Key::Named(Named::ArrowRight | Named::ArrowUp) => value + step()?,
            keyboard::Key::Named(Named::ArrowLeft | Named::ArrowDown) => value - step()?,
            keyboard::Key::Named(Named::PageUp) => value + page()?,
            keyboard::Key::Named(Named::PageDown) => value - page()?,
            keyboard::Key::Named(Named::Home) => start,
            keyboard::Key::Named(Named::End) => end,
            _ => return None,
        };
        moved.is_finite().then(|| self.clamped(moved))
    }

    /// The handle's rectangle at the slider's value.
    fn handle(&self, geometry: &Geometry) -> Option<Rectangle> {
        let [along, across] = self.look()?.handle;
        let at = self.position(geometry, self.value.into())?;
        Some(geometry.rect(
            (at - along / 2.0, along),
            (geometry.centre - across / 2.0, across),
        ))
    }

    /// The pointer's states, the slider's and the handle's, as indices of
    /// [`POINTER`].
    fn pointer(&self, state: &State, geometry: &Geometry, cursor: mouse::Cursor) -> [usize; 2] {
        if state.dragging {
            [2, 2]
        } else {
            let over = |bounds: Option<Rectangle>| bounds.is_some_and(|b| cursor.is_over(b));
            [
                usize::from(over(Some(geometry.bounds))),
                usize::from(over(self.handle(geometry))),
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
}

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
            focus: Focus {
                field: false,
                window: true,
                key_last: false,
                by_key: false,
            },
            pointer: None,
            fades: Fades::default(),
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
        if self.enabled
            && let Some(state) = state_mut::<State>(tree)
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
        if let Some(key) = key_or_pointer(event) {
            state.focus.key_last = key;
        }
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
        if !self.enabled {
            state.focus.unfocus();
            state.dragging = false;
        } else if !shell.is_event_captured() {
            match event {
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                | Event::Touch(touch::Event::FingerPressed { .. }) => {
                    if let Some(point) = cursor.position_over(geometry.bounds) {
                        state.focus.focus();
                        state.dragging = true;
                        if let Some(value) = self.locate(&geometry, point) {
                            self.change(value, shell);
                        }
                        shell.capture_event();
                    }
                }
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
                | Event::Touch(
                    touch::Event::FingerLifted { .. } | touch::Event::FingerLost { .. },
                ) => {
                    if state.dragging {
                        state.dragging = false;
                        if let Some(message) = &self.on_release {
                            shell.publish(message.clone());
                        }
                    }
                }
                Event::Mouse(mouse::Event::CursorMoved { .. })
                | Event::Touch(touch::Event::FingerMoved { .. }) => {
                    if state.dragging {
                        if let Some(value) = cursor
                            .land()
                            .position()
                            .and_then(|point| self.locate(&geometry, point))
                        {
                            self.change(value, shell);
                        }
                        shell.capture_event();
                    }
                }
                Event::Keyboard(keyboard::Event::KeyPressed { key, .. }) if state.focus.field => {
                    if let Some(value) = self.keyed(key, self.value.into()) {
                        self.change(value, shell);
                        shell.capture_event();
                    }
                }
                _ => {}
            }
        }
        let pointer = self.pointer(state, &geometry, cursor);
        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            state.pointer = Some(pointer);
            if let Some(thumb) = self.look().and_then(|look| look.thumb.as_ref()) {
                let [_, handle] = pointer;
                let shown = thumb_state(self.enabled, handle, state.focus);
                let (_, running) = state.fades.frame(&thumb.runs, shown, *now);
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
        let at = |pointer: usize| {
            look.states
                .get(pointer)
                .and_then(|row| row.get(focused(focus)))
        };
        let (parts, thumb) = if self.enabled {
            let (Some(parts), Some(held)) = (at(slider), at(handle)) else {
                return;
            };
            let thumb = match &look.thumb {
                Some(thumb) => {
                    thumb.look(&state.fades, thumb_state(true, handle, focus), &held.thumb)
                }
                None => held.thumb.clone(),
            };
            (parts.clone(), thumb)
        } else {
            let disabled = match look.fade {
                Some((opacity, window)) => match self.backdrop.or(window) {
                    Some(backdrop) => look.disabled.faded_over(backdrop, opacity),
                    None => look.disabled.clone(),
                },
                None => look.disabled.clone(),
            };
            let thumb = disabled.thumb.clone();
            (disabled, thumb)
        };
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
            let centre = if geometry.vertical {
                b.y + b.height - at
            } else if geometry.rtl {
                b.x + b.width - at
            } else {
                b.x + at
            };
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
        if let Some(ring) = focus.shown(look.rings.0, look.rings.1) {
            let around = if look.ring_on_handle {
                handle_bounds
            } else {
                geometry.bounds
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
mod tests;
