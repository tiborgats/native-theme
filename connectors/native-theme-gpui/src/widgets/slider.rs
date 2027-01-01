//! `Slider` (gpui-widgets spec §2.4): gpui-base's headless slider state, rail, travel and
//! thumb, painted from `SliderWidget`, and made focusable with keyboard steps.

use gpui::{
    AccessibleAction, AnyElement, App, Axis, Bounds, ElementId, Entity, Hsla, InteractiveElement,
    IntoElement, KeyDownEvent, Length, MouseButton, Orientation, ParentElement, Pixels, RenderOnce,
    Role, SharedString, StatefulInteractiveElement as _, StyleRefinement, Styled, Window, canvas,
    div, point, prelude::FluentBuilder as _, px, relative,
};
use gpui_base::slider::{SliderState, SliderValue};
use gpui_base::{
    LogicalStyledExt as _, SliderIndicator, SliderThumb, SliderTrack, TestSupportExt as _,
};
use gpui_component::{ActiveTheme as _, StyledExt as _};

use native_theme::{PartStated, WidgetState};

use super::frame::{
    Fading, FramePointer, Place, Spot, has_gradients, painted_fill as fill,
    painted_state_fill as state_fill_of,
};
use super::interaction::{Toolkit, takes_tab};
use super::{
    A11yDisabled, FrameParts, KIT_DISABLED, Part, PartBounds, PartFrame, ThemeSource, faded,
    length, over, part_bounds,
};
use crate::{Mapped, control_line, state_stroke_color, stated};

/// The alpha of the thumb's outline, which `SliderWidget` does not state:
/// gpui-component's own, its fill colour at half alpha round the thumb
/// (slider.rs:310).
const THUMB_OUTLINE_ALPHA: f32 = 0.5;

/// The outline's width inside the thumb: gpui-component's `p(px(1.))`
/// (slider.rs:310).
const THUMB_OUTLINE_WIDTH: Pixels = gpui::px(1.);

/// The length of a vertical slider, which `SliderWidget` does not state:
/// gpui-component's own, `h(px(120.))` (slider.rs:375).
const VERTICAL_LENGTH: Pixels = gpui::px(120.);

/// The group name the thumb's hover style listens to.
const THUMB_GROUP: &str = "native-theme-slider-thumb";

/// What a slider paints, per state, from `SliderWidget`: gpui-component's own draws
/// its rail as the fill at a fifth of its alpha and sizes its parts itself.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct SliderLook {
    /// `slider.track(NONE).min_size[1]`: the rail's height.
    pub track_height: Pixels,
    /// `slider.thumb(NONE).min_size[0]`.
    pub thumb: Pixels,
    /// The larger of the thumb and the rail; the widget may be thicker ([`Slider`]).
    pub height: Pixels,
    /// The rail: `slider.track(NONE).fill`, or `(DISABLED)`'s disabled; of a
    /// fill with linear gradients what lies under them, transparent for
    /// gradients alone, which the widget paints over it. So are `fill` and
    /// `thumb_color`.
    pub track: Hsla,
    /// The filled part: `slider.active_track(NONE).fill`, or `(DISABLED)`'s disabled.
    pub fill: Hsla,
    /// The thumb: `slider.thumb(NONE).fill`, or `(DISABLED)`'s disabled.
    pub thumb_color: Hsla,
    /// The thumb under the pointer: `slider.thumb(HOVER).fill` over the thumb's (a 0.8.0
    /// theme's hovered thumb, its whole fill, as it is), or the thumb at rest where no
    /// hover is stated, where the slider is enabled.
    pub hover_thumb: Option<Hsla>,
    /// The thumb's outline, which the model does not state: gpui-component's
    /// fill colour at half alpha (gpui-component's, slider.rs:310).
    pub outline: Hsla,
    /// The whole control's opacity: disabled, `slider.disabled_opacity` on
    /// top of the disabled colours, or gpui-component's own half; else 1.
    pub opacity: f32,
}

impl SliderLook {
    /// This look faded as one control over `ground`, the colour it is drawn
    /// on: where [`opacity`](Self::opacity) is below 1, the rail composited
    /// over `ground`, the fill over the rail, the outline and the thumb over
    /// the fill, each faded by it over `ground`, the opacity then 1. As
    /// libadwaita fades a disabled scale, `filter: Opacity(..)` on the whole
    /// widget (docs/platform-facts.md §2.1.6), so the rail does not show
    /// through the fill nor the fill through the thumb, as fading each part
    /// on its own would show them.
    ///
    /// The outline is translucent (the fill at half alpha), and its 1 px
    /// ring lies partly over the fill and partly over the rail, so taking it
    /// over the fill is exact only where the ring covers the fill; the thumb,
    /// inside it, is taken over the fill too.
    #[must_use]
    pub fn faded_over(self, ground: Hsla) -> Self {
        if self.opacity >= 1. {
            return self;
        }
        let a = self.opacity;
        let rail = over(ground, self.track);
        let fill = over(rail, self.fill);
        Self {
            track: faded(ground, ground, self.track, a),
            fill: faded(ground, rail, self.fill, a),
            outline: faded(ground, fill, self.outline, a),
            thumb_color: faded(ground, fill, self.thumb_color, a),
            opacity: 1.,
            ..self
        }
    }
}

/// The thumb's outline where the theme states its width,
/// `slider.thumb(NONE).stroke.width` (docs/platform-facts.md §2.9), in place
/// of gpui-component's ring, [`SliderLook::outline`]: a band `width` wide
/// inside the thumb, in `rest` at rest, `focus` while the slider has the
/// focus and `hover` with the pointer on the thumb, over the focus. Where
/// the state's colour is `None` the band is the thumb's own colour, so the
/// thumb is shown whole at its outer size; a width of 0 draws no band in any
/// state.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct ThumbOutline {
    /// `slider.thumb(NONE).stroke.width`: the band's width; the widest
    /// side's where the theme states the line on some sides only (`sides`).
    pub width: Pixels,
    /// The band's width on each side, top, right, bottom, left, where the
    /// theme states the line per side and the sides differ; `None` where
    /// `width` is every side's.
    pub sides: Option<[Pixels; 4]>,
    /// `slider.thumb(NONE).stroke.color`: the band at rest.
    pub rest: Option<Hsla>,
    /// `slider.thumb(HOVER).stroke.color`, else `rest`: the band with the
    /// pointer on the thumb; `None` disabled.
    pub hover: Option<Hsla>,
    /// `slider.thumb(FOCUSED).stroke.color`, else `rest`: the band while the
    /// slider has the focus; `None` disabled.
    pub focus: Option<Hsla>,
}

impl ThumbOutline {
    /// The outline of a slider's thumb of a 0.8.0 theme, `disabled` or not:
    /// the thumb's stroke at rest (`slider.thumb(NONE).stroke`, its width and
    /// colour; no stroke is a width of 0), and its colour where a rule states
    /// it for `HOVER` and for `FOCUSED`. `None` where the theme leaves the
    /// stroke at rest unstated: the thumb then takes
    /// [`SliderLook::outline`]'s ring. A disabled thumb keeps its rest
    /// colour, with no hover or focus.
    ///
    /// A stroke stated per side whose sides draw one colour is a band of
    /// that colour on the sides that draw a line.
    ///
    /// # Errors
    ///
    /// [`Unmapped`](crate::Unmapped) where a stroke is stated per side in different colours
    /// or in gradients alone, or its width is not finite.
    pub fn of(r: &native_theme::ResolvedTheme, disabled: bool) -> Mapped<Option<Self>> {
        use native_theme::{PartStated, Stroke};
        let s = &r.slider;
        let rest = s.thumb(WidgetState::NONE);
        if !rest.stated.contains(PartStated::STROKE) {
            return Ok(None);
        }
        let (widths, colour) = match &rest.stroke.prevailing() {
            Stroke::None => ([0.0; 4], None),
            _ => {
                let (colour, widths) = control_line(&rest, "slider.thumb(NONE).stroke.color")?;
                (widths, Some(colour))
            }
        };
        super::finite(
            Self::from_reads(
                widths,
                colour,
                state_stroke_color(
                    &s.thumb(WidgetState::HOVER),
                    "slider.thumb(HOVER).stroke.color",
                ),
                state_stroke_color(
                    &s.thumb(WidgetState::FOCUSED),
                    "slider.thumb(FOCUSED).stroke.color",
                ),
                disabled,
            ),
            "slider.thumb(NONE).stroke.width",
        )
        .map(Some)
    }

    fn from_reads(
        widths: [f32; 4],
        rest: Option<Hsla>,
        hover: Option<Hsla>,
        focus: Option<Hsla>,
        disabled: bool,
    ) -> Option<Self> {
        let (width, sides) = super::line_widths(widths)?;
        let drawn = |c: Option<Hsla>| c.filter(|_| width > px(0.));
        let rest = drawn(rest);
        let hover = drawn(hover).or(rest);
        let focus = drawn(focus).or(rest);
        Some(Self {
            width,
            sides,
            rest,
            hover: hover.filter(|_| !disabled),
            focus: focus.filter(|_| !disabled),
        })
    }

    /// This outline faded over `ground` with `look`, the slider's look
    /// before its own fade ([`SliderLook::faded_over`]): where
    /// [`opacity`](SliderLook::opacity) is below 1, `rest` faded by it over
    /// the fill composited on the rail over `ground`, as the look fades its
    /// ring.
    #[must_use]
    pub fn faded_over(self, ground: Hsla, look: &SliderLook) -> Self {
        if look.opacity >= 1. {
            return self;
        }
        let a = look.opacity;
        let fill = over(over(ground, look.track), look.fill);
        Self {
            rest: self.rest.map(|rest| faded(ground, fill, rest, a)),
            ..self
        }
    }
}

impl SliderLook {
    /// The look of a slider of a 0.8.0 theme, `disabled` or not, each field
    /// read at its home: the rail, the filled stretch and the thumb at the
    /// slider's state (`slider.track`, `active_track` and `thumb`, at
    /// `DISABLED` where disabled, where a theme without a rule for the state
    /// gives the enabled part, the disabled colour's `None`), the hovered
    /// thumb's fill where a rule states it for `HOVER`, the rail's thickness
    /// (its minimum height, an exact thickness being stated as its minimum
    /// and maximum), the thumb's minimum width and its opacity (`fade_of`).
    ///
    /// # Errors
    ///
    /// [`Unmapped`](crate::Unmapped) where the theme leaves one of them
    /// unstated, states a fill, or a dot (`slider.thumb_dot`), gpui cannot
    /// draw, or gives a length that is not finite.
    pub fn of(r: &native_theme::ResolvedTheme, disabled: bool) -> Mapped<Self> {
        let s = &r.slider;
        let state = if disabled {
            WidgetState::DISABLED
        } else {
            WidgetState::NONE
        };
        let at = |none: &'static str, off: &'static str| if disabled { off } else { none };
        let rest_thumb = s.thumb(WidgetState::NONE);
        thumb_dot(r, state, disabled, |colour| colour)?;
        super::finite(
            Self::from_reads(
                &SliderReads {
                    track: fill(
                        &s.track(state),
                        at("slider.track(NONE).fill", "slider.track(DISABLED).fill"),
                    )?,
                    fill: fill(
                        &s.active_track(state),
                        at(
                            "slider.active_track(NONE).fill",
                            "slider.active_track(DISABLED).fill",
                        ),
                    )?,
                    thumb: fill(
                        &s.thumb(state),
                        at("slider.thumb(NONE).fill", "slider.thumb(DISABLED).fill"),
                    )?,
                    rest_thumb: fill(&rest_thumb, "slider.thumb(NONE).fill")?,
                    hover: state_fill_of(&s.thumb(WidgetState::HOVER), "slider.thumb(HOVER).fill")?,
                    track_height: stated(
                        s.track(WidgetState::NONE).min_size[1],
                        "slider.track(NONE).min_size[1]",
                    )?,
                    thumb_diameter: stated(
                        rest_thumb.min_size[0],
                        "slider.thumb(NONE).min_size[0]",
                    )?,
                    disabled_opacity: fade_of(s),
                },
                disabled,
            ),
            "slider.track(NONE).min_size[1]",
        )
    }

    fn from_reads(s: &SliderReads, disabled: bool) -> Option<Self> {
        let hover_thumb = (!disabled).then(|| s.hover.unwrap_or(s.rest_thumb));
        let track_height = length(s.track_height)?;
        let thumb_diameter = length(s.thumb_diameter)?;
        Some(Self {
            track_height,
            thumb: thumb_diameter,
            height: thumb_diameter.max(track_height),
            track: s.track,
            fill: s.fill,
            thumb_color: s.thumb,
            hover_thumb,
            outline: s.fill.opacity(THUMB_OUTLINE_ALPHA),
            opacity: super::disabled_opacity_of(disabled, s.disabled_opacity),
        })
    }
}

/// The values [`SliderLook::of`] builds the look from: the rail, the
/// filled stretch and the thumb at the slider's state, the thumb at rest and
/// its hovered fill, the whole fill (0.8.0 spec §6, step 2).
struct SliderReads {
    track: Hsla,
    fill: Hsla,
    thumb: Hsla,
    rest_thumb: Hsla,
    hover: Option<Hsla>,
    track_height: f32,
    thumb_diameter: f32,
    disabled_opacity: Option<f32>,
}

/// A slider over a gpui-base `SliderState` whose rail, fill and thumbs are
/// `SliderWidget`'s, where gpui-component's are its own ([`SliderLook`]),
/// horizontal or vertical ([`Slider::axis`]).
///
/// gpui-base's parts own the pointer: a press on the rail sets the value, a
/// drag of the rail or the thumb moves it, and `SliderEvent::Change` /
/// `Release` are emitted as for gpui-component's slider. It reports itself as
/// a slider with its value, range and step, its
/// [`accessibility_label`](Slider::accessibility_label) and, while disabled,
/// its disabled state, as gpui-component's does, and answers AccessKit's
/// Increment, Decrement and SetValue while enabled. With gpui-base's
/// `test-support`, gpui-kit's test API finds it as it finds
/// gpui-component's, by the id `("slider", state.entity_id())`, its label or
/// its role. It takes keyboard focus: Left and Down step it down, Right and
/// Up up, Page Down and Page Up ten steps, Home and End to the ends, a key
/// held with a modifier not at all; the value lands on the step grid from
/// the minimum, and a change emits `SliderEvent::Change` then `Release`; a
/// horizontal slider in a right-to-left layout (`LayoutDirection::global`)
/// swaps Left and Right. These are gpui-base's slider's rules (gpui-base
/// 1.0.0 slider.rs, `key_delta`, `step_thumb`), ported in `slider/steps.rs`. Its
/// focus ring is the thumb's, and `slider.container`'s round it all where stated.
/// The thumb's centre travels the length less a thumb radius at each end.
///
/// A horizontal slider runs from the start edge of the layout direction, the
/// right in a right-to-left layout, where gpui-base maps the pointer from
/// (gpui-base 0.10.0 slider.rs, `offset_along`): the thumbs and the fill are
/// laid out from it, as gpui-component's slider lays them out (`inset_s`).
///
/// A range state (`SliderState::default_value(20.0..80.0)`) draws a thumb at
/// each end and the fill between them, as gpui-component's slider does
/// (gpui-component 0.8.1 slider.rs:157-164, :316-319): a press moves the nearer thumb, as
/// gpui-base picks it, and the keys move the end, which stops at the start.
/// The start moves by pointer only: a screen reader is told the range's end
/// alone, as gpui-base's slider reports it (slider.rs:802), and AccessKit's
/// Increment and Decrement step the end.
///
/// Where the theme states `slider.thumb(NONE).stroke.width`, a thumb takes
/// [`ThumbOutline`]'s band in place of gpui-component's ring: its hover
/// colour with the pointer on the thumb, though not while the thumb is
/// dragged, since gpui applies no hover style during a drag (gpui-pre 0.3.12
/// `elements/div.rs:3498`, `has_active_drag`), and on the end thumb its focus
/// colour while the slider has the focus, from a key or a press on the rail;
/// a press on a thumb gives no focus, since gpui-base's thumb stops the
/// mouse-down (gpui-base 0.10.0 slider.rs, `SliderThumb::render`), but where
/// the theme states `slider.interaction` `QSlider`.
///
/// Where the theme states `slider.interaction` `QSlider` (kde-breeze), a
/// slider of one value takes the wheel and the presses as Qt's `QSlider`
/// does (kde-more.md K919, K920, K1013 to K1015, K1033): the wheel over it,
/// focused or not, three single steps a notch, a page step with Control or
/// Shift, sideways too, a touchpad's turn in pixels not taken; a press of any
/// button gives it the focus; a left press on the rail moves a page step
/// towards the pointer and, held, repeats after 500 ms and every 50 ms to
/// the range's end; a middle press puts the thumb under the pointer and
/// holds it. A press anywhere on the thumb's square box holds the thumb.
///
/// Under `WinUiSlider` a left press anywhere on it gives it the focus and
/// puts a single thumb under the pointer, one on the thumb too, and Page Up
/// and Page Down do nothing. Under `NsSlider` no press gives it the focus,
/// Left and Right, with Option too, move a twentieth of the range and no less
/// than a step, and Page Up and Page Down go to the ends. Where
/// `button.takes_tab` is false Tab passes it by.
///
/// Under `GtkScale` it answers as GTK's (gnome-rows.md GN-93.1 to GN-93.3):
/// `+` and `-` step it too, Control makes an arrow's, `+`'s and `-`'s step
/// ten, Control with Page Up goes ten to the left and with Page Down to the
/// right, and a key that moves nothing at an end is used up. A notch of the
/// wheel over a slider of one value moves it ten steps, focused or not; a
/// press of any button gives it the focus, whose ring shows where a key was
/// the input before; a left press beside the thumb puts the thumb under the
/// pointer, off the steps, and a drag of the thumb keeps its place under the
/// pointer; with Shift, and for the middle button, a press beside the thumb
/// moves ten steps towards the pointer, held with Shift again after 750 ms
/// and every 250 ms; the right button held lets the value creep towards the
/// pointer. A vertical slider has its greatest value at the top, where GTK's
/// own has the least, and Up goes up in both.
///
/// The thumb takes `slider.thumb(HOVER)` (kde-breeze's focused look, K1115)
/// with the pointer anywhere on its square box, the corners outside the
/// round thumb drawn included, and nowhere else, the rail taking none,
/// fading as its fades state (K1113, K1114, K1116; native-theme
/// `SliderInteraction`, "The hover"): its hitbox is that box.
///
/// Where the theme states `slider.thumb_dot`'s fill, a dot of its size at
/// rest, hovered, pressed and disabled lies in the middle of the thumb
/// (Windows' accent dot).
///
/// Its length is the caller's (`Styled`): a horizontal slider's width, a
/// vertical one's height, gpui-component's 120 px where not given; across, `slider.container`'s
/// `min_size` is its least. Without a native theme it renders gpui-component's `Slider`.
pub struct Slider {
    state: Entity<SliderState>,
    axis: Axis,
    disabled: bool,
    style: StyleRefinement,
    observer: Option<PartBounds>,
    backdrop: Option<Hsla>,
    accessibility_label: Option<SharedString>,
    ticks: Option<(Vec<f32>, TickSide)>,
}

/// The side of the rail a [`Slider`]'s tick marks stand on: above a
/// horizontal rail, or left of a vertical one; below it, or right of it; or
/// both.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum TickSide {
    /// Above a horizontal rail, left of a vertical one.
    Above,
    /// Below a horizontal rail, right of a vertical one.
    Below,
    /// On both sides.
    Both,
}

impl Slider {
    /// A horizontal slider over `state`.
    #[must_use]
    pub fn new(state: &Entity<SliderState>) -> Self {
        Self {
            state: state.clone(),
            axis: Axis::Horizontal,
            disabled: false,
            style: StyleRefinement::default(),
            observer: None,
            backdrop: None,
            accessibility_label: None,
            ticks: None,
        }
    }

    /// Tick marks at `values` on `side` of the rail, none by default, as
    /// Qt's `QSlider::setTickPosition` asks for them (kde-more.md K130): each
    /// a line `slider.tick`'s width on the slider's axis wide (1 px under
    /// kde-breeze), `slider.tick_length` long (above or left alone,
    /// `slider.tick_length_above_only` where stated), `slider.tick`'s margin
    /// from the rail (written for marks below or right of it, mirrored for
    /// the other side), whose first edge is under the handle's centre at its
    /// value, in `slider.tick`'s fill, asked with `CHECKED` for the marks up
    /// to and with the value (a range's, those from its start to its end)
    /// (K129). A value outside the slider's range or not finite has no mark;
    /// where the theme states no fill, or no width on the slider's axis
    /// (`slider.tick`'s `min_size`, the first horizontal, the second
    /// vertical), none is drawn, and a slider with no
    /// mark drawn is as large as without marks. With marks, the slider is
    /// counted from the thumb and its stated margin (`slider.thumb(NONE)`),
    /// and each side with marks makes it larger by what they reach beyond
    /// that (KDE: 20, 23, 26, K130). The marks
    /// stand where a linear mapping puts their values: gpui-base 1.0.0 gives
    /// no reading of a state's other mappings.
    ///
    /// Breeze draws a mark every `tickInterval` from the minimum while it is
    /// not past the maximum, so one at the maximum only where the range is a
    /// multiple of it: `(0..=n).map(|i| min + i as f32 * interval)`.
    #[must_use]
    pub fn ticks(mut self, values: impl IntoIterator<Item = f32>, side: TickSide) -> Self {
        self.ticks = Some((values.into_iter().collect(), side));
        self
    }

    /// The axis it lies along: `Axis::Horizontal`, its minimum at the start
    /// edge (the left, or the right in a right-to-left layout), or
    /// `Axis::Vertical`, its minimum at the bottom, as gpui-base maps the
    /// pointer (gpui-base 0.10.0 slider.rs, `offset_along`).
    #[must_use]
    pub fn axis(mut self, axis: Axis) -> Self {
        self.axis = axis;
        self
    }

    /// Whether it is disabled: inert, unfocusable, in the disabled colours.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The colour under the slider, which a disabled one is faded over as
    /// one control ([`SliderLook::faded_over`]); the window's,
    /// `colors.window.background`, where not given.
    #[must_use]
    pub fn backdrop(mut self, backdrop: Hsla) -> Self {
        self.backdrop = Some(backdrop);
        self
    }

    /// The name a screen reader announces: a slider draws no text of its
    /// own to be named by.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Hands `observer` the bounds of the rail, its fill and the thumbs as
    /// a frame lays them out ([`PartBounds`]).
    #[must_use]
    pub fn on_part_bounds(mut self, observer: PartBounds) -> Self {
        self.observer = Some(observer);
        self
    }

    fn fallback(self) -> AnyElement {
        gpui_component::slider::Slider::new(&self.state)
            .when(self.axis == Axis::Vertical, |slider| slider.vertical())
            .disabled(self.disabled)
            .when_some(self.accessibility_label, |slider, label| {
                slider.accessibility_label(label)
            })
            .refine_style(&self.style)
            .into_any_element()
    }
}

impl Styled for Slider {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

mod gtk;
mod qt;
pub(super) mod steps;

/// `slider.thumb(NONE)`'s margin across the rail of a slider `vertical` or
/// not, both sides together: the room round the thumb, with marks or
/// without (Breeze's 20 round its 18 px handle, kde-more.md K130); `None`
/// where it is not a finite length.
fn thumb_room(r: &native_theme::ResolvedTheme, vertical: bool) -> Option<Pixels> {
    let thumb = r.slider.thumb(native_theme::WidgetState::NONE).margin;
    super::length(if vertical {
        thumb.left + thumb.right
    } else {
        thumb.top + thumb.bottom
    })
}

/// The tick marks a [`Slider`] draws ([`Slider::ticks`]), read from the
/// theme.
struct TickMarks {
    /// Each mark's place along the travel, 0 at the minimum and 1 at the
    /// maximum, and its colour.
    marks: Vec<(f32, Hsla)>,
    /// The marks above or left of the rail, and their length.
    above: Option<Pixels>,
    /// The marks below or right of the rail, and their length.
    below: Option<Pixels>,
    /// `slider.tick_length`, from which a marked side's growth is counted.
    length: Pixels,
    /// A mark's width, its thickness along the slider's axis:
    /// `slider.tick`'s `min_size` on that axis, the first for a horizontal
    /// slider, the second for a vertical one.
    width: Pixels,
    /// The margin between a mark and the rail.
    toward: Pixels,
    /// The margin beyond a mark, away from the rail.
    away: Pixels,
    /// `slider.thumb(NONE)`'s margin across the rail, both sides together:
    /// the room round the thumb a slider with marks counts them from
    /// (Breeze's 20 round its 18 px handle, kde-more.md K130).
    room: Pixels,
    /// `layout.raster_rule`, by which a mark is drawn below scale 1
    /// ([`mark_pen`]).
    raster_rule: Option<native_theme::RasterRule>,
}

impl TickMarks {
    /// The marks at `values` on `side` of a slider at `value` in
    /// `min..=max`, `vertical` or not, `disabled` or not; `None` where the
    /// range is empty, a length is not finite or no mark is drawn (no value
    /// in the range, or no colour stated), and the slider is then as large
    /// as without marks.
    #[allow(
        clippy::too_many_arguments,
        reason = "each is one of the slider's own inputs"
    )]
    fn of(
        r: &native_theme::ResolvedTheme,
        values: &[f32],
        side: TickSide,
        value: SliderValue,
        min: f32,
        max: f32,
        vertical: bool,
        disabled: bool,
    ) -> Option<Self> {
        use native_theme::{Orientation, StyleQuery};
        let range = max - min;
        if !(range.is_finite() && range > 0.0) {
            return None;
        }
        let orientation = if vertical {
            Orientation::Vertical
        } else {
            Orientation::Horizontal
        };
        let at = if disabled {
            WidgetState::DISABLED
        } else {
            WidgetState::NONE
        };
        let tick = |state| {
            r.slider
                .tick(StyleQuery::new(state).orientation(orientation))
        };
        let passed = |v: f32| v <= value.end() && (!value.is_range() || v >= value.start());
        let marks = values
            .iter()
            .filter(|v| v.is_finite() && (min..=max).contains(*v))
            .filter_map(|&v| {
                let state = if passed(v) {
                    at | WidgetState::CHECKED
                } else {
                    at
                };
                let colour = crate::fill(&tick(state), "slider.tick.fill").ok()?;
                Some(((v - min) / range, colour))
            })
            .collect::<Vec<_>>();
        if marks.is_empty() {
            return None;
        }
        let (margin, size) = (tick(at).margin, tick(at).min_size);
        let (toward, away, width) = if vertical {
            (margin.left, margin.right, size[1])
        } else {
            (margin.top, margin.bottom, size[0])
        };
        let width = super::length(width?)?;
        let length = length(r.slider.tick_length)?;
        let above_only = match r.slider.tick_length_above_only {
            Some(only) => super::length(only)?,
            None => length,
        };
        let (above, below) = match side {
            TickSide::Above => (Some(above_only), None),
            TickSide::Below => (None, Some(length)),
            _ => (Some(length), Some(length)),
        };
        Some(Self {
            marks,
            above,
            below,
            length,
            width,
            toward: super::length(toward)?,
            away: super::length(away)?,
            room: thumb_room(r, vertical)?,
            raster_rule: r.layout.raster_rule,
        })
    }

    /// How much a side with marks makes a slider `size` across, its rail
    /// `rail` thick, larger: what the marks, `slider.tick_length` long, and
    /// their margins reach beyond half its size from the rail's middle.
    fn growth(&self, size: Pixels, rail: Pixels) -> Pixels {
        let reach = f32::from(rail) / 2.
            + f32::from(self.toward)
            + f32::from(self.length)
            + f32::from(self.away);
        px((reach - f32::from(size) / 2.).max(0.))
    }

    /// The space before and after a slider `size` across, its rail `rail`
    /// thick, with these marks: counted from the thumb's room, `size` and
    /// the thumb's margin ([`room`](Self::room)), the rail's middle at half
    /// the room, or past the marks above it and their margins where they
    /// reach further, and the room [`growth`](Self::growth) larger on each
    /// marked side (KDE: 20, 23 with marks on one side, 26 on both, K130).
    /// Above alone, the marks may be shorter (`tick_length_above_only`) and
    /// the slider as large as with them below: Breeze lays its groove
    /// nearer them (K130).
    fn padding(&self, size: Pixels, rail: Pixels) -> (Pixels, Pixels) {
        let room = f32::from(size) + f32::from(self.room);
        let grow = self.growth(px(room), rail);
        let total = room
            + f32::from(grow)
                * (f32::from(u8::from(self.above.is_some()))
                    + f32::from(u8::from(self.below.is_some())));
        let middle = match self.above {
            Some(above) => (f32::from(self.away)
                + f32::from(above)
                + f32::from(self.toward)
                + f32::from(rail) / 2.)
                .max(room / 2.),
            None => room / 2.,
        };
        let half = f32::from(size) / 2.;
        let before = (middle - half).max(0.);
        let after = (total - middle - half).max(0.);
        (px(before), px(after))
    }

    /// The marks, each placed by `place` along the travel at its share,
    /// beside a rail `rail` thick: across, a mark below (right) starts its
    /// margin past the rail, one above (left) ends its margin before it.
    fn draw(
        &self,
        rail: Pixels,
        vertical: bool,
        place: impl Fn(gpui::Div, f32) -> gpui::Div,
    ) -> Vec<gpui::Div> {
        let below = self
            .below
            .map(|length| (f32::from(rail) + f32::from(self.toward), length));
        let above = self
            .above
            .map(|length| (-(f32::from(self.toward) + f32::from(length)), length));
        let width = self.width;
        let rule = self.raster_rule;
        let mut drawn = Vec::new();
        for &(share, colour) in &self.marks {
            for (from, length) in [above, below].into_iter().flatten() {
                let long = f32::from(length);
                let mark = div().absolute().child(
                    canvas(
                        |_, _, _| {},
                        move |laid, (), window, _| {
                            let (line, share) = mark_pen(
                                rule,
                                laid,
                                long,
                                f32::from(width),
                                vertical,
                                window.scale_factor(),
                            );
                            let colour = Hsla {
                                a: colour.a * share,
                                ..colour
                            };
                            window.paint_quad(gpui::fill(line, colour));
                        },
                    )
                    .size_full(),
                );
                let mark = if vertical {
                    mark.left(px(from)).w(length).h(width)
                } else {
                    mark.top(px(from)).h(length).w(width)
                };
                drawn.push(place(mark, share));
            }
        }
        drawn
    }
}

/// The box a tick mark laid on `laid`, `length` long, fills at `scale`, and
/// the share of its colour. Below scale 1 the mark, a pen `width` wide (1
/// under kde-breeze), is one device pixel across on
/// floor(s × x), x its logical place across at scale 1, at the share of its
/// colour its width times s gives, and along it on the device pixels
/// floor(s × u0) to floor(s × u1), u0 and u1 its first and last logical
/// pixel (kde-more.md K130: x 10, 46 and 82 on columns 9, 41, 73 at 0.9 to
/// 4, 18, 32 at 0.4; probe F4: the ends the same at every scale; the ruling
/// on scales below 1, part 2 section 4, its third amendment, item 4). An
/// edge gpui laid on a whole device pixel is that pixel. Else, and under a
/// theme whose `rule` is not Qt's ([`super::frame::thin_pen`]), `laid`,
/// whole.
pub(super) fn mark_pen(
    rule: Option<native_theme::RasterRule>,
    laid: Bounds<Pixels>,
    length: f32,
    width: f32,
    vertical: bool,
    scale: f32,
) -> (Bounds<Pixels>, f32) {
    let Some(pen) = super::frame::thin_pen(rule, 0.0, 0.0, width, scale) else {
        return (laid, 1.0);
    };
    let s = super::frame::device_scale(scale);
    let device = |logical: Pixels| {
        let at = s * f64::from(f32::from(logical));
        if (at - at.round()).abs() < 1e-3 {
            at.round()
        } else {
            at
        }
    };
    let (across, along) = if vertical {
        (laid.top(), laid.left())
    } else {
        (laid.left(), laid.top())
    };
    let column = device(across).floor();
    let first = device(along);
    let last = (first + s * f64::from(length - 1.0)).floor();
    let logical = |device: f64| px((device / s) as f32);
    let (from, to) = ([column, first.floor()], [column + 1.0, last + 1.0]);
    let corner = |[across, along]: [f64; 2]| {
        if vertical {
            point(logical(along), logical(across))
        } else {
            point(logical(across), logical(along))
        }
    };
    (Bounds::from_corners(corner(from), corner(to)), pen.share)
}

/// The part of an enabled thumb at `state` by the fades the theme states for
/// it, which hold each flag's own progress; `None` where it states none. A
/// held thumb keeps its hovered look wherever the pointer is, as Breeze's
/// does (K921) and gpui-component's ring does, its pressed look
/// [`thumb_part`]'s; and it is gpui-component's circle, here `size` across,
/// where the theme states no corners.
fn fading_thumb(
    r: &native_theme::ResolvedTheme,
    state: WidgetState,
    size: Pixels,
) -> Option<PartFrame> {
    let part = move |r: &native_theme::ResolvedTheme, state| thumb_part(r, state, size);
    let fading = Fading::of(r, state, part)?;
    let parts = FrameParts::pointed(state, |state| part(r, state));
    let frame = PartFrame::answering("thumb", &parts, "slider.thumb").ok()?;
    Some(frame.fading(Some(fading.holding_hover())))
}

/// `slider.thumb` at `state`, gpui-component's circle `size` across where
/// the theme states no corners.
fn thumb_part(
    r: &native_theme::ResolvedTheme,
    state: WidgetState,
    size: Pixels,
) -> native_theme::PartStyle {
    use native_theme::{Corners, PartStated};
    let mut part = r.slider.thumb(state);
    if !part.stated.contains(PartStated::CORNERS) {
        // The radius itself: a pill's is one no shade is computed at
        // (`shadows_fit`).
        part.corners = Corners::uniform(f32::from(size) / 2.);
        part.stated |= PartStated::CORNERS;
    }
    part
}

/// The thumb drawn as its part, its fill ending under its line where the
/// line's alignment says (kde-more.md K215: Breeze's at the line's centre):
/// enabled, by the fades the theme states for it ([`fading_thumb`]), else
/// answering the pointer over the part's `transition`; disabled, the part
/// at `DISABLED`, its fill and line in what `fade` makes of them, the
/// slider's fade over its filled rail ([`SliderLook::faded_over`]). `None`
/// where the theme states neither a line nor a shadow nor a dot at rest nor a
/// linear gradient, the
/// thumb then taking gpui-component's ring ([`SliderLook::outline`]).
fn framed_thumb(
    r: &native_theme::ResolvedTheme,
    state: WidgetState,
    size: Pixels,
    disabled: bool,
    fade: impl Fn(Hsla) -> Hsla,
) -> Option<PartFrame> {
    use native_theme::PartStated;
    if !disabled && let Some(frame) = fading_thumb(r, state, size) {
        return Some(frame);
    }
    let rest = r.slider.thumb(WidgetState::NONE);
    let shadowed = rest
        .shadows
        .as_deref()
        .is_some_and(|layers| !layers.is_empty());
    let dot = r.slider.thumb_dot(WidgetState::NONE);
    let drawn = rest.stated.contains(PartStated::STROKE)
        || dot.stated.contains(PartStated::FILL)
        || has_gradients(&rest)
        || (disabled && has_gradients(&r.slider.thumb(WidgetState::DISABLED)));
    if !drawn && !shadowed {
        return None;
    }
    if disabled {
        let part = thumb_part(r, WidgetState::DISABLED, size);
        let home = "slider.thumb(DISABLED)";
        let frame = PartFrame::new(&part, home).ok()?.lined(&fade);
        return match fill(&part, home) {
            Ok(fill) => Some(frame.filled([fade(fill); 3], fade)),
            Err(_) => Some(frame),
        };
    }
    let parts = FrameParts::pointed(state, |state| thumb_part(r, state, size));
    PartFrame::answering("thumb", &parts, "slider.thumb").ok()
}

/// The dot in the middle of a thumb at `state`, `slider.thumb_dot`, at its
/// size in each state; disabled, in what `fade` makes of its colour where
/// the theme states no other for `DISABLED`. `None` where the theme states
/// no fill for it.
///
/// # Errors
///
/// [`Unmapped`](crate::Unmapped) where the theme states a dot gpui cannot
/// draw.
fn thumb_dot(
    r: &native_theme::ResolvedTheme,
    state: WidgetState,
    disabled: bool,
    fade: impl Fn(Hsla) -> Hsla,
) -> Mapped<Option<Spot>> {
    let dot = |s: WidgetState| r.slider.thumb_dot(s);
    let parts = if disabled {
        FrameParts::inert(WidgetState::DISABLED, false, dot)
    } else {
        FrameParts::pointed(state, dot)
    };
    let own = disabled && parts.rest.fill != dot(WidgetState::NONE).fill;
    let spot = Spot::of(&parts, "slider.thumb_dot", Place::Middle)?;
    Ok(spot.map(|spot| {
        if disabled && !own {
            spot.filled(fade)
        } else {
            spot
        }
    }))
}

/// The rail, or its filled part, as `part` draws it: `colour`, the look's,
/// under the gradients the part states and its line, in what `line` makes of
/// their colours; `pill` round where the theme states no corners, as
/// gpui-component's rail is unless the theme squares its corners (slider.rs:246). `part` is given the
/// pointer's flags: an enabled slider's (`pointer`, which it answers) takes
/// the looks the theme states under the pointer and pressed.
fn groove(
    part: impl Fn(WidgetState) -> native_theme::PartStyle,
    home: &'static str,
    pill: Pixels,
    colour: Hsla,
    line: impl Fn(Hsla) -> Hsla,
    pointer: Option<&FramePointer>,
) -> Mapped<PartFrame> {
    use native_theme::{Corners, PartStated};
    let round = |flags| {
        let mut part = part(flags);
        if !part.stated.contains(PartStated::CORNERS) {
            part.corners = Corners::uniform(f32::from(pill));
            part.stated |= PartStated::CORNERS;
        }
        part
    };
    let Some(pointer) = pointer else {
        let part = round(WidgetState::NONE);
        return Ok(PartFrame::new(&part, home)?
            .filled([colour; 3], &line)
            .lined(line));
    };
    let pointed = WidgetState::HOVER;
    let fills = [
        colour,
        fill(&part(pointed), home)?,
        fill(&part(pointed | WidgetState::PRESSED), home)?,
    ];
    let parts = FrameParts::pointed(WidgetState::NONE, round);
    Ok(PartFrame::answering(home, &parts, home)?
        .filled(fills, &line)
        .lined(line)
        .sharing(pointer))
}

/// A thumb of `state` at `position` of the travel along `axis`, from its
/// start edge, the range's start thumb if `start`: `framed` where it is
/// drawn as its part ([`framed_thumb`]); else the thumb's colour inside its outline, centred
/// across the rail. The outline is `outline`'s, in its focus colour where
/// `focused` and its hover colour under the pointer (the thumb's own hover
/// colour where the outline has none), where the theme states one; else
/// gpui-component's ring, [`SliderLook::outline`].
#[allow(
    clippy::too_many_arguments,
    reason = "each is one of the thumb's own inputs"
)]
fn thumb(
    state: &Entity<SliderState>,
    look: &SliderLook,
    framed: Option<PartFrame>,
    outline: Option<&ThumbOutline>,
    axis: Axis,
    position: f32,
    start: bool,
    focused: bool,
    disabled: bool,
    cx: &App,
) -> SliderThumb {
    let across = px((f32::from(look.track_height) - f32::from(look.thumb)) / 2.);
    let back = px(-f32::from(look.thumb) / 2.);
    let thumb = SliderThumb::new(state)
        .axis(axis)
        .start(start)
        .disabled(disabled)
        .group(THUMB_GROUP)
        .absolute()
        .map(|thumb| match axis {
            Axis::Vertical => thumb.left(across).bottom(relative(position)).mb(back),
            Axis::Horizontal => thumb
                .top(across)
                .inset_s(relative(position), cx)
                .ms(back, cx),
        })
        .size(look.thumb)
        .rounded_full();
    if let Some(frame) = framed {
        return thumb.child(frame.size_full());
    }
    thumb
        .map(|thumb| match outline {
            Some(o) => match o.sides {
                Some([top, right, bottom, left]) => thumb.pt(top).pr(right).pb(bottom).pl(left),
                None => thumb.p(o.width),
            }
            .bg(if focused { o.focus } else { o.rest }.unwrap_or(look.thumb_color))
            .when_some(o.hover.or(look.hover_thumb), |thumb, hover| {
                thumb.hover(move |s| s.bg(hover))
            }),
            None => thumb.bg(look.outline).p(THUMB_OUTLINE_WIDTH),
        })
        .child(
            div()
                .size_full()
                .rounded_full()
                .bg(look.thumb_color)
                .when_some(look.hover_thumb, |inner, hover| {
                    inner.group_hover(THUMB_GROUP, move |style| style.bg(hover))
                }),
        )
}

impl RenderOnce for Slider {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let disabled = self.disabled;
        let Some(theme) = ThemeSource::of(cx) else {
            return self.fallback();
        };
        let Some(look) = theme.look(|r| SliderLook::of(r, disabled)) else {
            return self.fallback();
        };
        let Some(ground) = self.backdrop.or_else(|| theme.background()) else {
            return self.fallback();
        };
        let outline = theme
            .look(|r| ThumbOutline::of(r, disabled))
            .flatten()
            .map(|o| o.faded_over(ground, &look));
        let axis = self.axis;
        let vertical = axis == Axis::Vertical;
        // Each line faded with the look, over its own fill.
        let line = |under: Hsla| {
            move |line| match look.opacity {
                opacity if opacity < 1. => faded(ground, under, line, opacity),
                _ => line,
            }
        };
        let rail = over(ground, look.track);
        let (rail_line, fill_line) = (line(rail), line(over(rail, look.fill)));
        let look = look.faded_over(ground);
        let ThemeSource::Next(r) = theme;
        let toolkit = Toolkit::slider(r);
        let at = native_theme::StyleQuery::new(super::checked_disabled(false, disabled))
            .orientation(if vertical {
                native_theme::Orientation::Vertical
            } else {
                native_theme::Orientation::Horizontal
            });
        let pill = cx.theme().radius_full();
        // The whole slider is what the pointer hovers and presses for its
        // rail and its filled part, each of which keeps its own press.
        let pointers = (!disabled).then(<[FramePointer; 2]>::default);
        let [rail_pointer, fill_pointer] = match &pointers {
            Some([rail, fill]) => [Some(rail), Some(fill)],
            None => [None, None],
        };
        let (Ok(rail), Ok(filled)) = (
            groove(
                |flags| r.slider.track(at.with_state(flags)),
                "slider.track(NONE).stroke.color",
                pill,
                look.track,
                rail_line,
                rail_pointer,
            ),
            groove(
                |flags| r.slider.active_track(at.with_state(flags)),
                "slider.active_track(NONE).stroke.color",
                pill,
                look.fill,
                fill_line,
                fill_pointer,
            ),
        ) else {
            return self.fallback();
        };
        let label = self.accessibility_label.take();
        let observer = self.observer.as_ref();
        let state = self.state.clone();
        let entity_id = state.entity_id();
        let (value, range, min, max, step, start, end) = {
            let s = state.read(cx);
            let percentage = s.percentage();
            (
                s.value().end(),
                s.value().is_range(),
                s.min_value(),
                s.max_value(),
                s.accessibility_step(),
                percentage.start.clamp(0., 1.),
                percentage.end.clamp(0., 1.),
            )
        };
        let ticks = self.ticks.take().and_then(|(values, side)| {
            let ThemeSource::Next(r) = ThemeSource::of(cx)?;
            let full = state.read(cx).value();
            TickMarks::of(r, &values, side, full, min, max, vertical, disabled)
        });
        // Without marks, the thumb's room alone, its margin on each side.
        let (before, after) = match &ticks {
            Some(t) => t.padding(look.height, look.track_height),
            None => {
                let room = ThemeSource::of(cx)
                    .and_then(|ThemeSource::Next(r)| thumb_room(r, vertical))
                    .map_or(px(0.), |room| px(room.as_f32() / 2.));
                (room, room)
            }
        };
        // The thumb stays in the middle of the least thickness, which the
        // marks lie within as far as they fit.
        let spare = ThemeSource::of(cx)
            .and_then(|ThemeSource::Next(r)| least_across(r, at, vertical))
            .map_or(px(0.), |least| {
                px((least.as_f32() - look.height.as_f32()) / 2.)
            });
        let (before, after) = (before.max(spare), after.max(spare));
        // gpui-base's slider's id (slider.rs:794), under which gpui-kit's
        // test API finds gpui-component's slider, so one query finds either.
        let id = ElementId::from(("slider", entity_id));
        let focus_handle = window
            .use_keyed_state(id.clone(), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let focused = !disabled && focus_handle.is_focused(window);
        // Under `QSlider` the wheel and the presses are Qt's
        // (`slider/qt.rs`); a range, which no `QSlider` has, keeps
        // gpui-base's.
        let qt_layer = (toolkit == Some(Toolkit::Qt) && !disabled && !range).then(|| {
            let held =
                window.use_keyed_state((id.clone(), "qt-held"), cx, |_, _| qt::Held::default());
            let rtl = gpui_base::LayoutDirection::global(cx).is_rtl();
            qt::pointer(state.clone(), held, focus_handle.clone(), axis, rtl)
                .absolute()
                .inset_0()
        });
        // Under `GtkScale` GTK's (`slider/gtk.rs`), a range's gpui-base's
        // likewise.
        let gtk_held = (toolkit == Some(Toolkit::Gtk) && !disabled && !range).then(|| {
            let key = (id.clone(), "gtk-held");
            window.use_keyed_state(key, cx, |window, cx| gtk::Held::new(window, cx))
        });
        let after_key = gtk_held
            .as_ref()
            .is_some_and(|held| held.update(cx, |held, _| held.take_after_key()));
        let gtk_layer = gtk_held.map(|held| {
            let rtl = gpui_base::LayoutDirection::global(cx).is_rtl();
            let (focus, size) = (focus_handle.clone(), f32::from(look.thumb));
            gtk::pointer(state.clone(), held, focus, axis, rtl, size)
                .absolute()
                .inset_0()
        });
        // The thumb's own ring and the whole slider's where the theme states
        // them, else the global ring, round the thumb.
        let states = (super::checked_disabled(false, disabled), at);
        let key = (id.clone(), "focus-visible");
        let seen = super::focus_seen_pressed(key, focused, after_key, window, cx);
        let [ring, whole_ring] = super::part_rings::slider_rings(&id, states, seen, window, cx);
        let framed = |state: WidgetState| {
            let ThemeSource::Next(r) = ThemeSource::of(cx)?;
            let frame = framed_thumb(r, state, look.thumb, disabled, fill_line)?;
            let Ok(Some(dot)) = thumb_dot(r, state, disabled, fill_line) else {
                return Some(frame);
            };
            let pointer = FramePointer::default();
            let dot = dot.sharing(&pointer).over();
            Some(frame.sharing(&pointer).child(dot))
        };
        let end_frame = framed(seen.map_or(WidgetState::NONE, super::focus_state));
        let start_frame = framed(WidgetState::NONE);
        let radius = px(f32::from(look.thumb) / 2.);
        let beyond = px(-f32::from(radius));

        // The end thumb, the one the keys move, draws the focus ring.
        let end_thumb = thumb(
            &state,
            &look,
            end_frame,
            outline.as_ref(),
            axis,
            end,
            false,
            focused,
            disabled,
            cx,
        )
        .debug_selector(|| "native-slider-thumb".into())
        .children(observer.map(|o| part_bounds(Part::Thumb, o, px(0.))))
        // WinUI 3's thumb goes under the pointer where it is pressed itself,
        // as gpui-base's goes at a press beside it.
        .when(
            toolkit == Some(Toolkit::WinUi) && !disabled && !range,
            |thumb| {
                let pressed = state.clone();
                thumb.capture_any_mouse_down(move |event, window, cx| {
                    if event.button == MouseButton::Left {
                        pressed.update(cx, |s, cx| {
                            s.update_value_by_position(axis, event.position, false, window, cx);
                        });
                    }
                })
            },
        )
        .when_some(ring, |thumb, ring| ring.draw(thumb, window));
        let start_thumb = range.then(|| {
            thumb(
                &state,
                &look,
                start_frame,
                outline.as_ref(),
                axis,
                start,
                true,
                false,
                disabled,
                cx,
            )
            .debug_selector(|| "native-slider-start-thumb".into())
            .children(observer.map(|o| part_bounds(Part::StartThumb, o, px(0.))))
        });
        // The fill from the rail's start end, or a range's start thumb, to
        // the end thumb.
        let fill_from: Length = if range {
            relative(start).into()
        } else {
            beyond.into()
        };
        let fill_to = relative(1. - end);
        // The travel the thumb's centre covers, and the pointer maps onto
        // (gpui-base records its bounds, slider.rs `SliderIndicator`): the
        // rail and the fill reach one thumb radius past it at each end.
        let travel = SliderIndicator::new(&state)
            .relative()
            .map(|travel| {
                if vertical {
                    travel.h_full().w(look.track_height)
                } else {
                    travel.w_full().h(look.track_height)
                }
            })
            // The marks under the rail and the thumbs, as Breeze paints its
            // groove over a mark's end that reaches it below scale 1 and its
            // handle over them (K130; probe F4).
            .children(
                ticks
                    .as_ref()
                    .map(|t| {
                        t.draw(look.track_height, vertical, |mark, share| {
                            if vertical {
                                mark.bottom(relative(share)).mb(px(-1.))
                            } else {
                                mark.inset_s(relative(share), cx)
                            }
                        })
                        .into_iter()
                        .enumerate()
                        .map(|(ix, mark)| {
                            mark.debug_selector(move || format!("native-slider-tick-{ix}"))
                        })
                    })
                    .into_iter()
                    .flatten(),
            )
            .child(
                div()
                    .absolute()
                    .map(|rail| {
                        if vertical {
                            rail.left_0().right_0().top(beyond).bottom(beyond)
                        } else {
                            rail.top_0().bottom_0().left(beyond).right(beyond)
                        }
                    })
                    .child(rail.size_full())
                    .debug_selector(|| "native-slider-rail".into())
                    .children(observer.map(|o| part_bounds(Part::Track, o, px(0.)))),
            )
            .child(
                div()
                    .absolute()
                    .map(|fill| {
                        if vertical {
                            fill.left_0().right_0().bottom(fill_from).top(fill_to)
                        } else {
                            fill.top_0()
                                .bottom_0()
                                .inset_s(fill_from, cx)
                                .inset_e(fill_to, cx)
                        }
                    })
                    .child(filled.size_full())
                    .debug_selector(|| "native-slider-fill".into())
                    .children(observer.map(|o| part_bounds(Part::Fill, o, px(0.)))),
            )
            .children(start_thumb)
            .child(end_thumb);
        let track = SliderTrack::new(&state)
            .axis(axis)
            .disabled(disabled)
            .flex()
            .size_full()
            .map(|track| {
                if vertical {
                    track.justify_center().py(radius).pl(before).pr(after)
                } else {
                    track.items_center().px(radius).pt(before).pb(after)
                }
            })
            .children(pointers.map(super::frame::pressed_area))
            .children(qt_layer)
            .children(gtk_layer)
            .child(travel);

        let root = div()
            .id(id)
            .role(Role::Slider)
            .when_some(label, |root, label| root.aria_label(label))
            .aria_numeric_value(f64::from(value))
            .aria_min_numeric_value(f64::from(min))
            .aria_max_numeric_value(f64::from(max))
            .aria_numeric_value_step(f64::from(step))
            .aria_orientation(if vertical {
                Orientation::Vertical
            } else {
                Orientation::Horizontal
            })
            .flex()
            .map(|root| {
                let across = px(f32::from(look.height) + f32::from(before) + f32::from(after));
                if vertical {
                    root.justify_center().w(across).h(VERTICAL_LENGTH)
                } else {
                    root.items_center().h(across)
                }
            })
            .opacity(look.opacity)
            .refine_style(&self.style)
            .debug_selector(|| "native-slider".into())
            .when(!disabled, |root| {
                let keys = state.clone();
                let increment = state.clone();
                let decrement = state.clone();
                let set = state.clone();
                let own = focus_handle.clone();
                root.when(
                    matches!(toolkit, Some(Toolkit::WinUi | Toolkit::AppKit)),
                    |root| {
                        root.capture_any_mouse_down(move |event, window, cx| {
                            if toolkit == Some(Toolkit::AppKit) {
                                // gpui gives the focus at a press whose
                                // default is not prevented.
                                window.prevent_default();
                            } else if event.button == MouseButton::Left {
                                window.focus(&own, cx);
                            }
                        })
                    },
                )
                .on_key_down(move |event: &KeyDownEvent, window, cx| {
                    let rtl = gpui_base::LayoutDirection::global(cx).is_rtl();
                    let s = keys.read(cx);
                    let range = s.max_value() - s.min_value();
                    let step = s.accessibility_step();
                    let Some(delta) =
                        steps::key_delta_of(toolkit, &event.keystroke, vertical, rtl, step, range)
                    else {
                        return;
                    };
                    steps::commit(&keys, |s| steps::stepped(s, delta), window, cx);
                    cx.stop_propagation();
                })
                .on_a11y_action(AccessibleAction::Increment, move |_, window, cx| {
                    let step = |s: &SliderState| steps::stepped(s, s.accessibility_step());
                    steps::commit(&increment, step, window, cx);
                })
                .on_a11y_action(AccessibleAction::Decrement, move |_, window, cx| {
                    let step = |s: &SliderState| steps::stepped(s, -s.accessibility_step());
                    steps::commit(&decrement, step, window, cx);
                })
                .on_a11y_action(AccessibleAction::SetValue, move |data, window, cx| {
                    if let Some(gpui::accesskit::ActionData::NumericValue(target)) = data {
                        let target = *target;
                        steps::commit(&set, |s| steps::set_to(s, target), window, cx);
                    }
                })
                .on_mouse_up(
                    MouseButton::Left,
                    window.listener_for(&state, |state, _, _, cx| state.handle_release(cx)),
                )
                .on_mouse_up_out(
                    MouseButton::Left,
                    window.listener_for(&state, |state, _, _, cx| state.handle_release(cx)),
                )
            })
            .child(track)
            .when_some(whole_ring, |root, ring| ring.draw(root, window));
        // Registered for gpui-kit's test API outside the disabled mark, so its
        // snapshot sees the flag, and the focus bound after the registration,
        // so the snapshot sees the binding (gpui-base a11y_disabled.rs:63-72,
        // observe.rs:25).
        A11yDisabled::new(root, disabled)
            .test_support()
            .when(!disabled, |root| {
                root.track_focus(&focus_handle.tab_stop(takes_tab(cx)))
            })
            .into_any_element()
    }
}

/// `slider.container`'s `min_size` across a slider `vertical` or not, laid
/// out as `at` says: the least thickness of the whole control, its thumb and
/// rail in the middle (Windows' 32 round its 22 px thumb, windows.md W-10);
/// `None` where the theme states none, or no finite length.
fn least_across(
    r: &native_theme::ResolvedTheme,
    at: native_theme::StyleQuery,
    vertical: bool,
) -> Option<Pixels> {
    let [width, height] = r.slider.container(at).min_size;
    let least = if vertical { width } else { height };
    least.and_then(super::length)
}

/// What fades the disabled slider `s` as a whole: `slider.disabled_opacity`
/// (docs/platform-facts.md §2.1.6), or where that fades nothing and no rule
/// states a fill of it for `DISABLED`, gpui-component's own half, its
/// disabled slider being the enabled one at it ([`KIT_DISABLED`]; 0.8.0 spec
/// §10, rule 0).
fn fade_of(s: &native_theme::SliderWidget) -> Option<f32> {
    let off = WidgetState::DISABLED;
    let stated = [s.track(off), s.active_track(off), s.thumb(off)]
        .iter()
        .any(|part| part.from_state.contains(PartStated::FILL));
    match s.disabled_opacity {
        Some(opacity) if opacity < 1.0 || stated => Some(opacity),
        None if stated => None,
        _ => Some(KIT_DISABLED),
    }
}
