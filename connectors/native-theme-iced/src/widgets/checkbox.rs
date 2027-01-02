//! [`Checkbox`] and [`Radio`]: a check box and a radio button in the
//! theme's look that take the keyboard focus: the indicator, its mark or
//! dot and the label as `checkbox.*` and `radio.*` state them at rest,
//! hovered, pressed, focused and disabled, and the focus ring round the
//! indicator where its part states one and round the whole control where its
//! container does, else the theme's own round the whole control.

use std::sync::Arc;

use iced_core::layout::{self, Layout};
use iced_core::time::Instant;
use iced_core::widget::operation::Focusable as _;
use iced_core::widget::{self, Operation, Tree, tree};
use iced_core::{
    Clipboard, Color, Element, Event, Length, Padding, Pixels, Point, Rectangle, Shell, Size,
    Theme, Vector, Widget, alignment, keyboard, mouse, overlay, renderer, svg, text, touch, window,
};
use native_theme::fonts::{MnemonicControl, MnemonicControlKind, MnemonicEffect};
use native_theme::{
    Direction, FocusKind, IconStated, IndicatorPass, Paint, PartStated, PartStyle, ResolvedTheme,
    StyleQuery, TextStated, TextStyle, WidgetState, indicator_passes,
};

use super::button::{AnswerRule, ButtonAnswers, KeyPress};
use super::mark::{MarkPaint, Turn, Written};
use super::mnemonic::{Disabled, MnemonicLine, Spot, focuses, owner, publishes};
use super::row::PASSING;
use super::text_field::{state_mut, state_of};
use crate::fade::{
    Crossing, Fades, FlagRuns, MIXED, Motion, PartFade, PartMoves, faded_focus, faded_look,
};
use crate::focus_ring::{
    Focus, RingLook, UnderlineLook, lines_stay, rings_stay, text_box, weighted,
};
use crate::opacity::ink;
use crate::paint::bar::Bar;
use crate::paint::{Look, paint_indicator, paint_part, paint_part_at, rounded_or};
use crate::scale::on_pixels;
use crate::toolkit::styles::{composite_over, faded_as_one};
use crate::undrawn::Undrawn;
use crate::{Mapped, RingHomes, part_ring_look, text_color_of, to_color};

mod reveal;

use reveal::{Drawn, MarkComes};

/// A check box's state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Checked {
    /// Not checked.
    Off,
    /// Checked.
    On,
    /// Half-checked: some of what it stands for is checked.
    Mixed,
}

impl Checked {
    /// The index of the state in a check box's looks.
    fn index(self) -> usize {
        match self {
            Self::Off => 0,
            Self::On => 1,
            Self::Mixed => 2,
        }
    }
}

/// Which control a [`ToggleLook`] is of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Control {
    /// The check box, `checkbox.*`: off, on and mixed.
    Checkbox,
    /// The radio button, `radio.*`: not selected and selected.
    Radio,
}

impl Control {
    /// The flags each check state adds to a query, by index.
    fn checks(self) -> &'static [WidgetState] {
        match self {
            Self::Checkbox => &[
                WidgetState::NONE,
                WidgetState::CHECKED,
                WidgetState::INDETERMINATE,
            ],
            Self::Radio => &[WidgetState::NONE, WidgetState::CHECKED],
        }
    }
}

/// The pointer's part of a query, by index: at rest, hovered, pressed
/// under the pointer, and pressed by a key with the pointer away (Breeze
/// draws the hover line only for `State_MouseOver`; a key's press sets
/// `State_Sunken` alone, all-lanes item 8a).
const POINTER: [WidgetState; 4] = [
    WidgetState::NONE,
    WidgetState::HOVER,
    WidgetState::HOVER.union(WidgetState::PRESSED),
    WidgetState::PRESSED,
];

/// The focus's part of a query, by index: none, focused, focused by a key.
const FOCUSED: [WidgetState; 3] = [
    WidgetState::NONE,
    WidgetState::FOCUSED,
    WidgetState::FOCUSED.union(WidgetState::FOCUS_VISIBLE),
];

/// What a check box or a radio button draws in one state.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct StateLook {
    /// The box or the circle.
    pub(crate) indicator: Look,
    /// The check box's mark: its colour and opacity where stated.
    pub(crate) mark: MarkPaint,
    /// The radio button's dot, drawn while selected.
    pub(crate) dot: Option<Bar>,
    /// The label's colour, where stated.
    pub(crate) label: Option<Color>,
    /// The box of the whole control, `checkbox.container` or
    /// `radio.container`.
    pub(crate) container: Look,
    /// How a change of the check to this state runs: the indicator's
    /// `transition` here.
    pub(crate) check: Option<Motion>,
}

impl StateLook {
    /// This state, a disabled control's, faded by `opacity` as one control
    /// over `backdrop`, each part where it is drawn as at `rest`: another
    /// look is the one the theme states for the disabled part, which no
    /// opacity dims, and a faded part on such a one is faded over it.
    fn dimmed_over(&self, rest: &Self, backdrop: Color, opacity: f32) -> Self {
        let on = |fill: Option<Color>, ground: Color| {
            fill.map_or(ground, |fill| composite_over(fill, ground))
        };
        let inside = on(self.container.fill(), backdrop);
        let under = on(self.indicator.fill(), inside);
        let around = if self.container == rest.container {
            backdrop
        } else {
            inside
        };
        let on_box = if self.indicator == rest.indicator {
            around
        } else {
            under
        };
        Self {
            container: self
                .container
                .clone()
                .dimmed_over(&rest.container, backdrop, opacity),
            indicator: if self.indicator == rest.indicator {
                self.indicator
                    .clone()
                    .filled_over(inside)
                    .faded_over(around, opacity)
            } else {
                self.indicator.clone()
            },
            mark: if self.mark == rest.mark {
                MarkPaint {
                    color: self
                        .mark
                        .color
                        .map(|color| faded_as_one(on_box, under, color, opacity)),
                    ..self.mark
                }
            } else {
                self.mark
            },
            dot: match (&self.dot, &rest.dot) {
                (Some(dot), Some(rest)) => {
                    let look = dot.look().clone();
                    Some(dot.in_look(look.dimmed_over(rest.look(), on_box, opacity)))
                }
                (dot, _) => dot.clone(),
            },
            label: if self.label == rest.label {
                self.label
                    .map(|color| faded_as_one(around, inside, color, opacity))
            } else {
                self.label
            },
            check: self.check,
        }
    }
}

/// The check's own flag in `state`: `CHECKED`, `INDETERMINATE` or none.
fn check_of(state: WidgetState) -> WidgetState {
    if state.contains(WidgetState::INDETERMINATE) {
        WidgetState::INDETERMINATE
    } else if state.contains(WidgetState::CHECKED) {
        WidgetState::CHECKED
    } else {
        WidgetState::NONE
    }
}

/// What an indicator keeps of its motion in its widget's tree: its fades,
/// its way from state to state where it states none, the change of its check,
/// and its dot's way.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct IndicatorFades {
    pub(crate) flags: Fades,
    way: PartFade,
    check: Option<CheckFade>,
    dot: PartFade,
    /// How far the mark is drawn, where it comes by a motion of its own.
    drawn: Drawn,
}

/// The change of a check between off and on or partial, made at the first
/// frame.
#[derive(Clone, Debug, PartialEq)]
struct CheckFade {
    progress: Crossing,
    /// The flag it runs to or comes from.
    flag: WidgetState,
    /// The check's flag at the last frame, and that frame's time.
    shown: (WidgetState, Instant),
}

impl IndicatorFades {
    /// The frame at `now` of `toggle`'s indicator showing `state`: its
    /// fades' ([`Fades::frame`]), or its way's to the state, its dot's, and
    /// its check's, which sets off from where
    /// it stands towards off or on over the state's transition; between
    /// checked and partially checked the mark changes at once (K178), a
    /// change still running going on with the new one. Whether anything
    /// drawn still changes after it.
    pub(crate) fn frame(&mut self, toggle: &ToggleLook, state: WidgetState, now: Instant) -> bool {
        let mut fading = match &toggle.fades {
            Some(runs) => self.flags.frame(runs, state, now).1,
            None => false,
        };
        fading |= self.way.frame(toggle.moves.as_ref(), state, now);
        fading |= self.dot.frame(toggle.dot_moves.as_ref(), state, now)
            && state.contains(WidgetState::CHECKED);
        let to = check_of(state);
        let on = to != WidgetState::NONE;
        let check = self.check.get_or_insert_with(|| CheckFade {
            progress: Crossing::settled(on, now),
            flag: to,
            shown: (to, now),
        });
        let motion = toggle.at(state).and_then(|look| look.check);
        check.progress.go(on, motion, now);
        if on {
            check.flag = to;
        }
        let drawing = (self.drawn).frame(toggle.mark_comes, (check.shown.0, to), now);
        check.shown = (to, now);
        fading || drawing || check.progress.running(now).is_some()
    }

    /// The share of its lines a mark that comes by a motion of its own is
    /// drawn to at the last frame; `None` whole, and where `state`'s check is
    /// not the last frame's.
    fn drawn(&self, state: WidgetState) -> Option<f32> {
        let (shown, now) = self.check.as_ref()?.shown;
        self.drawn.share(now).filter(|_| shown == check_of(state))
    }

    /// While the check changes between off and on, the flag it runs to or
    /// comes from and how far on it is, as the last frame showed it: what
    /// [`native_theme::indicator_passes`] takes, a curve that overshoots
    /// held to 0 to 1; `None` settled, and where
    /// `state`'s check is not the last frame's, which shows the change at
    /// once until a frame takes it.
    fn check(&self, state: WidgetState) -> Option<(WidgetState, f32)> {
        let check = self.check.as_ref()?;
        let (shown, now) = check.shown;
        let c = check.progress.running(now)?.clamp(0.0, 1.0);
        (shown == check_of(state)).then_some((check.flag, c))
    }
}

/// What a [`Checkbox`] or a [`Radio`] draws, read once from the theme
/// ([`toggle_look`]).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ToggleLook {
    /// By the check's state (off, on and, for a check box, mixed), by the
    /// pointer's ([`POINTER`]) and by the focus's ([`FOCUSED`]).
    pub(crate) states: Vec<[[StateLook; 3]; 4]>,
    /// Disabled, by the check's state.
    pub(crate) disabled: Vec<StateLook>,
    /// The indicator's fades, where the theme states them.
    fades: Option<FlagRuns>,
    /// How the box or the circle goes from one state's look to the next's by
    /// its transition, its check's change with it: where the theme states
    /// neither its fades nor lines laid one over the other
    /// ([`Self::lines`]), by which the check's change then goes alone.
    moves: Option<PartMoves>,
    /// How the radio button's dot goes from one state's look and size to the
    /// next's while it is selected, but where it grows ([`Self::dot_grows`]).
    dot_moves: Option<PartMoves>,
    /// How the platform lays the indicator's lines: `checked_fill_alpha`
    /// and `hover_line_over`, as stated
    /// ([`native_theme::indicator_passes`]).
    pub(crate) lines: (Option<f32>, Option<bool>),
    /// The box of the whole control.
    pub(crate) container: ContainerLook,
    /// The indicator's side.
    pub(crate) size: f32,
    /// The space between the indicator and the label.
    pub(crate) gap: f32,
    /// The check box's marks, on and mixed, where the theme states a shape
    /// [`super::mark()`] draws; else none on, where iced's own check stands
    /// ([`iced_check`]), and [`minus`] mixed.
    pub(crate) marks: [Option<Written>; 2],
    /// How a check box's mark comes as the box is checked.
    pub(crate) mark_comes: MarkComes,
    /// The focus ring at `FOCUSED` and at `FOCUS_VISIBLE`.
    pub(crate) rings: (Option<RingLook>, Option<RingLook>),
    /// The rings go round the indicator, whose part states its own focus;
    /// else round the whole control.
    pub(crate) ring_on_indicator: bool,
    /// The disabled opacity where it is below 1, by which a disabled
    /// control is faded as one, and the window's colour it is faded over
    /// where the theme states one.
    pub(crate) fade: Option<(f32, Option<Color>)>,
    /// The context's direction is right to left: the indicator stands at
    /// the right, the label left of it.
    rtl: bool,
    /// `radio.dot_reveal` `BreezeGrow`: a radio button's dot grows and
    /// fades in and out with the check's change (K179); else it is whole,
    /// or gone, from the change's first frame.
    pub(crate) dot_grows: bool,
    /// `button.interaction` and `button.takes_tab`. Under `QAbstractButton`,
    /// `GtkButton` and `WinUiButton` the control toggles at the pointer's
    /// release and a press gives it the focus; the keys toggle it as
    /// [`ButtonAnswers::key`] says (K177, gnome-rows.md GN-89.25, GN-89.26).
    /// Else it answers as iced's own `checkbox` and `radio`, at a left
    /// press that gives no focus. Held, it is drawn pressed either way.
    pub(crate) answers: ButtonAnswers,
}

impl ToggleLook {
    /// The look at `state`: its check's, and disabled, or its pointer's
    /// ([`POINTER`]) and its focus's ([`FOCUSED`]).
    pub(crate) fn at(&self, state: WidgetState) -> Option<&StateLook> {
        let check = if state.contains(WidgetState::INDETERMINATE) {
            2
        } else {
            usize::from(state.contains(WidgetState::CHECKED))
        };
        if state.contains(WidgetState::DISABLED) {
            return self.disabled.get(check);
        }
        let pointer = match (
            state.contains(WidgetState::HOVER),
            state.contains(WidgetState::PRESSED),
        ) {
            (false, false) => 0,
            (true, false) => 1,
            (true, true) => 2,
            (false, true) => 3,
        };
        let focus = if state.contains(WidgetState::FOCUS_VISIBLE) {
            2
        } else {
            usize::from(state.contains(WidgetState::FOCUSED))
        };
        self.states.get(check)?.get(pointer)?.get(focus)
    }

    /// The look at `state`, a disabled one faded over `backdrop`, the
    /// opaque colour under it, the window's where `None`, where the theme
    /// states an opacity ([`StateLook::dimmed_over`]).
    pub(crate) fn faded_at(
        &self,
        state: WidgetState,
        backdrop: Option<Color>,
    ) -> Option<StateLook> {
        let look = self.at(state)?;
        match self.fade {
            Some((opacity, window)) if state.contains(WidgetState::DISABLED) => {
                let enabled = state.difference(WidgetState::DISABLED);
                let rest = self.at(enabled.difference(PASSING))?;
                Some(match backdrop.or(window) {
                    Some(backdrop) => look.dimmed_over(rest, backdrop, opacity),
                    None => look.clone(),
                })
            }
            _ => Some(look.clone()),
        }
    }

    /// The passes that paint the indicator's fill and line at `state`, its
    /// fades and its check where `fades` left them; those of `state` alone
    /// where the check goes with them ([`Self::moves`]).
    pub(crate) fn passes(&self, fades: &IndicatorFades, state: WidgetState) -> Vec<IndicatorPass> {
        let (runs, drawn) = match &self.fades {
            Some(runs) => (runs.fades(), fades.flags.drawn(runs, state)),
            None => (&[][..], Vec::new()),
        };
        let (checked_fill_alpha, hover_line_over) = self.lines;
        indicator_passes(
            runs,
            state,
            fades.check(state).filter(|_| self.moves.is_none()),
            &drawn,
            checked_fill_alpha,
            hover_line_over,
        )
    }
}

/// The box of a whole check box or radio button, as `checkbox.container`
/// and `radio.container` state it: the indicator and the label stand inside
/// its line and its padding, and a focus draws a line under the label or a
/// ring round the whole; what it paints is in each [`StateLook`].
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ContainerLook {
    /// The room between its edge and its content: its line at rest plus its
    /// padding, 0 on a side the theme leaves unstated.
    padding: Padding,
    /// 0 where unstated.
    min_size: Size,
    /// The line at `FOCUSED` and at `FOCUS_VISIBLE`.
    underlines: [Option<UnderlineLook>; 2],
    /// The ring round it at `FOCUSED` and at `FOCUS_VISIBLE`, where it
    /// states one.
    pub(crate) rings: (Option<RingLook>, Option<RingLook>),
    /// Whether at `FOCUSED` and at `FOCUS_VISIBLE` it states a focus, a
    /// line, a ring or none: the theme's `focus_ring` does not go round the
    /// whole control then.
    rings_itself: [bool; 2],
    /// Its fades, where the theme states them.
    fades: Option<FlagRuns>,
}

/// What a container states for a focus.
#[derive(Clone, Copy)]
enum ContainerFocus {
    /// Nothing.
    Unstated,
    /// A line under the label; `None` where it draws none.
    Line(Option<UnderlineLook>),
    /// A ring round the whole control, or that it shows no focus.
    Ring(Option<RingLook>),
}

impl ContainerFocus {
    fn line(self) -> Option<UnderlineLook> {
        match self {
            Self::Line(line) => line,
            Self::Unstated | Self::Ring(_) => None,
        }
    }

    fn ring(self) -> Option<RingLook> {
        match self {
            Self::Ring(ring) => ring,
            Self::Unstated | Self::Line(_) => None,
        }
    }
}

impl ContainerLook {
    /// The container of `control` in `r`.
    ///
    /// # Errors
    ///
    /// [`crate::Unmapped`] where it states a focus that is neither a line
    /// under the label nor a ring, or a ring in a form iced cannot draw.
    fn of(r: &ResolvedTheme, control: Control) -> Mapped<Self> {
        let part = |q: WidgetState| container(r, control, q);
        let (homes, fades_home) = match control {
            Control::Checkbox => (
                RingHomes::CHECKBOX_CONTAINER,
                "checkbox.container(NONE).fades",
            ),
            Control::Radio => (RingHomes::RADIO_CONTAINER, "radio.container(NONE).fades"),
        };
        let focus = |q: WidgetState| -> Mapped<ContainerFocus> {
            let part = part(q);
            if !part.stated.contains(PartStated::FOCUS) {
                return Ok(ContainerFocus::Unstated);
            }
            match part.focus.as_deref() {
                Some(line) if line.kind == FocusKind::Underline => {
                    crate::mapping::underline_look(r, line, &homes).map(ContainerFocus::Line)
                }
                _ => {
                    let radius = container_look(r, control, q)?.radius();
                    part_ring_look(r, &part, homes, radius).map(ContainerFocus::Ring)
                }
            }
        };
        let (pointer, key) = (
            focus(WidgetState::FOCUSED)?,
            focus(WidgetState::FOCUS_VISIBLE)?,
        );
        let rest = part(WidgetState::NONE);
        let stated = crate::padding_with(&rest, 0.0, Padding::ZERO);
        let [top, right, bottom, left] =
            container_look(r, control, WidgetState::NONE)?.line_sides();
        let [width, height] = rest.min_size.map(Option::unwrap_or_default);
        Ok(Self {
            padding: Padding {
                top: stated.top + top,
                right: stated.right + right,
                bottom: stated.bottom + bottom,
                left: stated.left + left,
            },
            min_size: Size::new(width, height),
            underlines: [pointer.line(), key.line()],
            rings: (pointer.ring(), key.ring()),
            rings_itself: [pointer, key].map(|focus| !matches!(focus, ContainerFocus::Unstated)),
            fades: FlagRuns::of(
                r,
                rest.stated_fades(),
                fades_home,
                MIXED.union(PartStated::FOCUS),
            ),
        })
    }
}

/// The parts and the label of one control at `q`.
fn parts(r: &ResolvedTheme, control: Control, q: WidgetState) -> (PartStyle, TextStyle) {
    match control {
        Control::Checkbox => (r.checkbox.indicator(q), r.checkbox.label(q)),
        Control::Radio => (r.radio.indicator(q), r.radio.label(q)),
    }
}

/// Whether the mark or the dot of `control` at `q` takes its label's
/// colour, as [`crate::styles::checkbox`]'s mark does: disabled, where the
/// theme states the indicator's disabled fill, which the mark no longer
/// stands on the accent with, and no disabled mark or dot (macos-monterey
/// dark).
fn marked_by_label(r: &ResolvedTheme, control: Control, q: WidgetState) -> bool {
    let off = WidgetState::DISABLED;
    if !q.contains(off) {
        return false;
    }
    [StyleQuery::new(q).asking(off), StyleQuery::new(off)]
        .into_iter()
        .map(|q| match control {
            Control::Checkbox => (
                r.checkbox.indicator(q).from_state,
                r.checkbox
                    .checkmark(q)
                    .from_state
                    .contains(IconStated::COLOR),
            ),
            Control::Radio => (
                r.radio.indicator(q).from_state,
                r.radio.dot(q).from_state.contains(PartStated::FILL),
            ),
        })
        .fold((false, false), |(filled, own), (indicator, mark)| {
            (filled || indicator.contains(PartStated::FILL), own || mark)
        })
        == (true, false)
}

/// The state a check box at `q` is drawn in: a mixed one's `CHECKED` in
/// place of `INDETERMINATE` where the theme states neither a fill nor a line
/// for a mixed box (material-3, macOS), which would be the unchecked one.
fn drawn_at(r: &ResolvedTheme, q: WidgetState) -> WidgetState {
    const MIXED: WidgetState = WidgetState::INDETERMINATE;
    let states_mixed =
        (r.checkbox.indicator(MIXED).from_state).intersects(PartStated::FILL | PartStated::STROKE);
    if q.contains(MIXED) && !states_mixed {
        q.difference(MIXED) | WidgetState::CHECKED
    } else {
        q
    }
}

/// The box of the whole `control` at `q`.
fn container(r: &ResolvedTheme, control: Control, q: WidgetState) -> PartStyle {
    match control {
        Control::Checkbox => r.checkbox.container(q),
        Control::Radio => r.radio.container(q),
    }
}

/// What [`container`] draws.
fn container_look(r: &ResolvedTheme, control: Control, q: WidgetState) -> Mapped<Look> {
    let home = match control {
        Control::Checkbox => "checkbox.container",
        Control::Radio => "radio.container",
    };
    Look::of(&container(r, control, q), home, None)
}

/// The [`ToggleLook`] of `control` in `r`: in each state the indicator's
/// look ([`Look::of`]; corners where the theme states none iced's
/// own, a check box's iced's `checkbox::primary`'s, a radio button's
/// round), the check box's mark colour and opacity (`checkbox.checkmark`),
/// the radio button's dot (`radio.dot`, round where its corners are
/// unstated, the state's least size across, else the one at rest, else
/// iced's half of the circle) and the label's colour; the indicator's least
/// size, iced's own where unstated; the label gap; the marks `marks.check` and `marks.mixed` in
/// `checkbox.checkmark(CHECKED)` and `(INDETERMINATE)`, the mixed one
/// [`minus`] where the theme states none, all of a mixed box in `CHECKED`
/// where the theme states no mixed box ([`drawn_at`]); the indicator's
/// focus ring where its part states one, else the global ring round the
/// whole control ([`part_ring_look`]) where the container states none of
/// its own; the indicator's fades, how it and the dot go by their
/// transitions, and how its lines are laid; the container ([`ContainerLook`]); and the disabled
/// opacity.
///
/// # Errors
///
/// [`crate::Unmapped`] where the theme states a value the painter cannot
/// draw, or a focus ring in a form iced cannot draw.
pub(crate) fn toggle_look(r: &ResolvedTheme, control: Control) -> Mapped<ToggleLook> {
    let (rest, _) = parts(r, control, WidgetState::NONE);
    let [own, _] = rest.min_size;
    let size = match (own, control) {
        (Some(own), _) => own,
        (None, Control::Checkbox) => iced_checkbox_size(),
        (None, Control::Radio) => iced_widget::Radio::<(), Theme, Undrawn>::DEFAULT_SIZE,
    };
    let own_corners = match control {
        Control::Checkbox => {
            let status = iced_widget::checkbox::Status::Active { is_checked: false };
            iced_widget::checkbox::primary(&Theme::Light, status)
                .border
                .radius
                .top_left
        }
        Control::Radio => size / 2.0,
    };
    let [own_dot, _] = r.radio.dot(WidgetState::NONE).min_size;
    let dot = own_dot.unwrap_or(size / 2.0);
    let (home, check_home, ring_homes) = match control {
        Control::Checkbox => (
            "checkbox.indicator",
            "checkbox.indicator.transition",
            RingHomes::CHECKBOX,
        ),
        Control::Radio => (
            "radio.indicator",
            "radio.indicator.transition",
            RingHomes::RADIO,
        ),
    };
    let asked = |q: WidgetState| drawn_at(r, q);
    let state = |q: WidgetState| -> Mapped<StateLook> {
        let q = asked(q);
        let (indicator, label) = parts(r, control, q);
        let by_label = marked_by_label(r, control, q);
        Ok(StateLook {
            check: Motion::of(r, indicator.transition, check_home),
            indicator: Look::of(&rounded_or(indicator, own_corners), home, None)?,
            mark: match control {
                Control::Checkbox => {
                    let mark = MarkPaint::of(&r.checkbox.checkmark(q));
                    MarkPaint {
                        color: if by_label {
                            text_color_of(&label).or(mark.color)
                        } else {
                            mark.color
                        },
                        ..mark
                    }
                }
                Control::Radio => MarkPaint::default(),
            },
            dot: match control {
                Control::Checkbox => None,
                Control::Radio => {
                    let mut own = r.radio.dot(q);
                    if by_label && label.stated.contains(TextStated::COLOR) {
                        own.fill = Paint::solid(label.color);
                        own.stated |= PartStated::FILL;
                    }
                    let [side, _] = own.min_size;
                    let side = side.unwrap_or(dot);
                    let look = Look::of(&rounded_or(own, side / 2.0), "radio.dot", None)?;
                    Some(Bar::square(look, side))
                }
            },
            label: text_color_of(&label),
            container: container_look(r, control, q)?,
        })
    };
    let mut states = Vec::new();
    let mut disabled = Vec::new();
    let [unfocused, focused, by_key] = FOCUSED;
    let [rest, hovered, pressed, key_pressed] = POINTER;
    for &check in control.checks() {
        let row = |pointer: WidgetState| -> Mapped<[StateLook; 3]> {
            Ok([
                state(check | pointer | unfocused)?,
                state(check | pointer | focused)?,
                state(check | pointer | by_key)?,
            ])
        };
        states.push([row(rest)?, row(hovered)?, row(pressed)?, row(key_pressed)?]);
        disabled.push(state(check | WidgetState::DISABLED)?);
    }
    let (focused_part, _) = parts(r, control, WidgetState::FOCUSED);
    let ring_on_indicator = focused_part.stated.contains(PartStated::FOCUS);
    let ring_radius = if ring_on_indicator {
        Look::of(&rounded_or(focused_part, own_corners), home, None)?.radius()
    } else {
        0.0
    };
    let container = ContainerLook::of(r, control)?;
    let ring = |flags: WidgetState, container_rings: bool| {
        let (part, _) = parts(r, control, flags);
        if container_rings && !part.stated.contains(PartStated::FOCUS) {
            return Ok(None);
        }
        part_ring_look(r, &part, ring_homes, ring_radius)
    };
    let [pointer, by_key] = container.rings_itself;
    let rings = (
        ring(WidgetState::FOCUSED, pointer)?,
        ring(WidgetState::FOCUS_VISIBLE, by_key)?,
    );
    let mark = |shape: &Option<native_theme::MarkShape>, q: WidgetState| {
        shape
            .as_ref()
            .and_then(|shape| Written::of(shape, &r.checkbox.checkmark(q), Turn::Down).ok())
    };
    let mixed = asked(WidgetState::INDETERMINATE);
    let marks = match control {
        Control::Checkbox => [
            mark(&r.marks.check, WidgetState::CHECKED),
            mark(&r.marks.mixed, mixed).or_else(|| minus(&r.checkbox.checkmark(mixed), size)),
        ],
        Control::Radio => [None, None],
    };
    let (gap, opacity, lines, fades_home) = match control {
        Control::Checkbox => (
            r.checkbox.label_gap,
            r.checkbox.disabled_opacity,
            (r.checkbox.checked_fill_alpha, r.checkbox.hover_line_over),
            "checkbox.indicator(NONE).fades",
        ),
        Control::Radio => (
            r.radio.label_gap,
            r.radio.disabled_opacity,
            (r.radio.checked_fill_alpha, r.radio.hover_line_over),
            "radio.indicator(NONE).fades",
        ),
    };
    let (rest, _) = parts(r, control, WidgetState::NONE);
    let fade = opacity
        .filter(|opacity| opacity.is_finite() && *opacity < 1.0)
        .map(|opacity| (opacity, r.colors.window.background.map(to_color)));
    let shown = || {
        control.checks().iter().flat_map(|&check| {
            let enabled = POINTER
                .into_iter()
                .flat_map(move |pointer| FOCUSED.map(|focus| check | pointer | focus));
            enabled.chain([check | WidgetState::DISABLED])
        })
    };
    let (_, lines_over) = lines;
    let moves = if lines.0.is_some() || lines_over == Some(true) {
        None
    } else {
        PartMoves::by_transition(r, check_home, shown(), |q| parts(r, control, asked(q)).0)
    };
    let dot_grows = control == Control::Radio
        && matches!(
            r.radio.dot_reveal,
            Some(native_theme::DotReveal::BreezeGrow)
        );
    let dot_moves = if control == Control::Radio && !dot_grows {
        let homes = ("radio.dot(NONE).transition", "radio.dot(NONE).fades");
        PartMoves::of(r, homes, shown(), |q| r.radio.dot(q))
    } else {
        None
    };
    Ok(ToggleLook {
        states,
        disabled,
        moves,
        dot_moves,
        fades: FlagRuns::of(
            r,
            rest.stated_fades(),
            fades_home,
            MIXED.union(PartStated::FOCUS),
        ),
        lines,
        container,
        size,
        gap,
        marks,
        mark_comes: MarkComes::of(r, control),
        rings,
        ring_on_indicator,
        fade,
        rtl: r.context.direction == Direction::Rtl,
        dot_grows,
        answers: ButtonAnswers::of(r),
    })
}

/// Lucide's `minus` (native-theme's `icons/lucide/minus.svg`), the mark
/// gpui-component's check box draws while mixed: a line with round ends from
/// (5, 12) to (19, 12) of its box of 24, 2 wide.
const MINUS: [[f32; 2]; 2] = [[5.0 / 24.0, 0.5], [19.0 / 24.0, 0.5]];

/// [`MINUS`]' width, in shares of its box.
const MINUS_STROKE: f32 = 2.0 / 24.0;

/// The mark of a mixed box `side` wide where the theme states no
/// `marks.mixed` that can be drawn, for which iced has none of its own:
/// Lucide's `minus` at the size and the stroke width `style` states, where
/// it states none at the share of the box iced's own check takes and at
/// Lucide's width.
fn minus(style: &native_theme::IconStyle, side: f32) -> Option<Written> {
    let size = if style.stated.contains(IconStated::SIZE) {
        style.size
    } else {
        side * ICED_CHECK
    };
    let stroke = style
        .stroke_width
        .filter(|_| style.stated.contains(IconStated::STROKE_WIDTH))
        .unwrap_or(size * MINUS_STROKE);
    let shape = native_theme::MarkShape::Lines {
        lines: Arc::from([Arc::from(MINUS)]),
        round: true,
    };
    Written::at(&shape, size, Some(stroke), Turn::Down).ok()
}

/// The side of iced's own check box's box: an iced `Checkbox` with no
/// label laid out (its `DEFAULT_SIZE` is private).
fn iced_checkbox_size() -> f32 {
    let mut iced = iced_widget::Checkbox::<(), Theme, Undrawn>::new(false);
    let mut tree = Tree::new(&iced as &dyn Widget<(), Theme, Undrawn>);
    let limits = layout::Limits::new(Size::ZERO, Size::INFINITE);
    iced.layout(&mut tree, &Undrawn, &limits).size().width
}

/// `Unmapped` at the window's colour where the look fades a disabled
/// control and the theme states no window to fade it over.
pub(crate) fn fade_needs_window(look: &ToggleLook) -> Mapped<()> {
    if look.fade.is_some_and(|(_, window)| window.is_none()) {
        Err(crate::Unmapped("colors.window.background"))
    } else {
        Ok(())
    }
}

/// A check box of the theme's look, which takes the keyboard focus.
///
/// Its box (`checkbox.indicator`), mark and label are drawn as the theme
/// states them for its state (`CHECKED` on, `INDETERMINATE` mixed) at rest,
/// hovered (also while checked or mixed), pressed, focused and disabled;
/// the box is `checkbox.indicator`'s least size, `checkbox.label_gap` from
/// the label. The mark is `marks.check`, and `marks.mixed` while mixed, in
/// `checkbox.checkmark`'s size, stroke and colour ([`super::mark()`]); where
/// the theme states no shape, or one the mark cannot be drawn from, the
/// mark is iced's own check glyph, and a mixed box's, for which iced has
/// none, Lucide's `minus`. The focus ring goes round the box where
/// `checkbox.indicator` states a focus, and round the box with its label
/// where `checkbox.container` states a ring; where neither does, round the
/// whole control (`focus_ring`).
///
/// A left press anywhere on it gives it the focus and a press elsewhere
/// takes it away; a click toggles it, and so do Space and Select while it
/// holds the focus, once for each press of the key, at its release, as
/// Qt's buttons, the box drawn pressed while the key is held and let go
/// untoggled by Escape or the focus leaving; Enter is left to the
/// application (a dialog's default
/// button). Where the theme states `button.interaction` `GtkButton`, Space
/// and Return toggle it at the key's press and the release does nothing
/// (gnome-rows.md GN-89.26); where `WinUiButton`, Space alone toggles it at
/// its release, another key pressed meanwhile letting it go, and the
/// keypad's `+` checks it and `-` unchecks it at the key's press, neither on
/// a mixed one; where `NsButton`, a press toggles it and gives no focus, and
/// the keys are those above, as no source gives macOS'. Under
/// `button.takes_tab` `false` Tab passes it by. Off and mixed ask
/// `true`, on asks `false`. A check box with no message is disabled: no
/// Tab stop, no focus. A disabled box is faded as one over the window
/// where `checkbox.disabled_opacity` is below 1 ([`Checkbox::backdrop`]),
/// but for a part the theme states another look for while disabled.
///
/// Between off and on or mixed, the checked fill and line fade by
/// `checkbox.indicator`'s `transition`, `marks.mixed` standing at its end
/// alone; `marks.check` stands from the first frame and goes at once, and on
/// and mixed change at once into each other. Where the theme states no fades
/// of the box, they go by it under the pointer, pressed and focused too.
///
/// Requires the `widgets` feature (on by default) and a renderer that draws
/// svgs (iced's `svg` feature).
pub struct Checkbox<'a, Message, Renderer> {
    label: Element<'a, Message, Theme, Renderer>,
    checked: Checked,
    on_toggle: Option<Box<dyn Fn(bool) -> Message + 'a>>,
    backdrop: Option<Color>,
    id: Option<widget::Id>,
    look: Arc<ToggleLook>,
    /// The letter its label marks ([`Self::mnemonic`]).
    mnemonic: Option<char>,
    /// It is the title of a group box ([`Self::in_a_title`]).
    titles_group: bool,
}

impl<'a, Message, Renderer> Checkbox<'a, Message, Renderer> {
    /// A check box of `r` in `checked` showing `label`, disabled until
    /// [`Self::on_toggle_maybe`] gives it a message.
    ///
    /// # Errors
    ///
    /// [`crate::Unmapped`] where the theme states the box, its focus ring or
    /// a value the painter cannot draw, and, where
    /// `checkbox.disabled_opacity` is below 1, at `colors.window.background`
    /// where the theme states no window colour to fade a disabled box over.
    pub fn new(
        r: &ResolvedTheme,
        label: impl Into<Element<'a, Message, Theme, Renderer>>,
        checked: Checked,
    ) -> Mapped<Self> {
        let look = toggle_look(r, Control::Checkbox)?;
        fade_needs_window(&look)?;
        Ok(Self {
            label: label.into(),
            checked,
            on_toggle: None,
            backdrop: None,
            id: None,
            look: Arc::new(look),
            mnemonic: None,
            titles_group: false,
        })
    }

    /// [`Self::new`] showing `label`, whose marked letter takes Alt and it
    /// across the window under a [`super::window_scale`], as
    /// `native_theme::fonts::mnemonic_in_window` has it: the box toggles
    /// and takes the focus, or, where controls share the letter, takes the
    /// focus alone on its turn (kde-more.md K617, K621, K622).
    ///
    /// # Errors
    ///
    /// As [`Self::new`].
    pub fn mnemonic(r: &ResolvedTheme, label: MnemonicLine, checked: Checked) -> Mapped<Self>
    where
        Message: 'a,
        Renderer: text::Renderer<Font = iced_core::Font> + 'a,
    {
        let key = label.key();
        Ok(Self {
            mnemonic: key,
            ..Self::new(r, label, checked)?
        })
    }

    /// The message a toggle sends, from the state it asks for: `true` from
    /// off and from mixed, `false` from on; `None` disables the box.
    #[must_use]
    pub fn on_toggle_maybe(mut self, on_toggle: Option<impl Fn(bool) -> Message + 'a>) -> Self {
        self.on_toggle = on_toggle.map(|f| Box::new(f) as Box<dyn Fn(bool) -> Message + 'a>);
        self
    }

    /// As a list's row of the theme: at least `least` high, `padding` above
    /// and below its content, which stays in the middle.
    pub(super) fn in_a_row(mut self, least: Option<f32>, padding: Padding) -> Self {
        let container = &mut Arc::make_mut(&mut self.look).container;
        container.padding.top += padding.top;
        container.padding.bottom += padding.bottom;
        container.min_size.height = container.min_size.height.max(least.unwrap_or_default());
        self
    }

    /// As the title of a group box that can be checked: no larger than the
    /// box and the label, and its letter that of the group box, which it
    /// toggles on its turn too where controls share it (kde-more.md K650).
    pub(super) fn in_a_title(mut self) -> Self {
        let container = &mut Arc::make_mut(&mut self.look).container;
        container.padding = Padding::ZERO;
        container.min_size = Size::ZERO;
        self.titles_group = true;
        self
    }

    /// The opaque colour under the box, over which a disabled box is faded
    /// where `checkbox.disabled_opacity` is below 1; the window's,
    /// `colors.window.background`, where unset.
    #[must_use]
    pub fn backdrop(mut self, color: Color) -> Self {
        self.backdrop = Some(color);
        self
    }

    /// The box's id, by which iced's focus operations find it.
    #[must_use]
    pub fn id(mut self, id: impl Into<widget::Id>) -> Self {
        self.id = Some(id.into());
        self
    }
}

/// A radio button of the theme's look, which takes the keyboard focus.
///
/// Its circle (`radio.indicator`), its dot (`radio.dot`, while selected, as
/// large as its least size in the state, half the circle where unstated,
/// centred)
/// and its label are drawn as the theme states them for its state
/// (`CHECKED` selected) at rest, hovered, pressed, focused and disabled;
/// the circle is `radio.indicator`'s least size, `radio.label_gap` from the
/// label. The focus ring goes round the circle where `radio.indicator`
/// states a focus, and round the circle with its label where
/// `radio.container` states a ring; where neither does, round the whole
/// control (`focus_ring`).
///
/// A left press anywhere on it gives it the focus and a press elsewhere
/// takes it away; a click sends its message, and so do Space and Select
/// while it holds the focus, once for each press of the key, at its
/// release; Enter is left to the application. Where the theme states
/// `button.interaction` `GtkButton`, Space and Return send it at the key's
/// press, and nothing while it is selected, and the arrow keys go through
/// the buttons of a [`super::radio_group`] (gnome-rows.md GN-89.26); where
/// `WinUiButton`, Space alone sends it, at its release, and the group's
/// arrows too; where `NsButton`, a press sends it and gives no focus. Under
/// `button.takes_tab` `false` Tab passes it by. A radio
/// button with no message is disabled: drawn in `radio.*(DISABLED)`, no
/// Tab stop, no focus.
///
/// Selected or let go, its fill and line fade by `radio.indicator`'s
/// `transition`, as they do from any state to the next where the theme
/// states no fades of the circle; where the theme states `radio.dot_reveal`
/// the dot grows from the centre and fades with them, else it goes from
/// state to state by its own transition while the button is selected.
///
/// Requires the `widgets` feature (on by default) and a renderer that draws
/// svgs (iced's `svg` feature), as the check box it shares its widget with.
pub struct Radio<'a, Message, Renderer> {
    label: Element<'a, Message, Theme, Renderer>,
    selected: bool,
    on_press: Option<Message>,
    backdrop: Option<Color>,
    id: Option<widget::Id>,
    look: Arc<ToggleLook>,
    /// The letter its label marks ([`Self::mnemonic`]).
    mnemonic: Option<char>,
}

impl<'a, Message, Renderer> Radio<'a, Message, Renderer> {
    /// A radio button of `r`, `selected` or not, showing `label`, disabled
    /// until [`Self::on_press_maybe`] gives it a message.
    ///
    /// # Errors
    ///
    /// As [`Checkbox::new`], at `radio.*`.
    pub fn new(
        r: &ResolvedTheme,
        label: impl Into<Element<'a, Message, Theme, Renderer>>,
        selected: bool,
    ) -> Mapped<Self> {
        let look = toggle_look(r, Control::Radio)?;
        fade_needs_window(&look)?;
        Ok(Self {
            label: label.into(),
            selected,
            on_press: None,
            backdrop: None,
            id: None,
            look: Arc::new(look),
            mnemonic: None,
        })
    }

    /// [`Self::new`] showing `label`, whose marked letter takes Alt and it
    /// across the window under a [`super::window_scale`], as
    /// `native_theme::fonts::mnemonic_in_window` has it: a button that is
    /// not selected sends its message and takes the focus, a selected one
    /// takes the focus, and, where controls share the letter, it takes the
    /// focus alone on its turn (kde-more.md K618, K621, K622).
    ///
    /// # Errors
    ///
    /// As [`Self::new`].
    pub fn mnemonic(r: &ResolvedTheme, label: MnemonicLine, selected: bool) -> Mapped<Self>
    where
        Message: 'a,
        Renderer: text::Renderer<Font = iced_core::Font> + 'a,
    {
        let key = label.key();
        Ok(Self {
            mnemonic: key,
            ..Self::new(r, label, selected)?
        })
    }

    /// The message a press sends; `None` disables the button.
    #[must_use]
    pub fn on_press_maybe(mut self, message: Option<Message>) -> Self {
        self.on_press = message;
        self
    }

    /// The opaque colour under the button, over which a disabled button is
    /// faded where `radio.disabled_opacity` is below 1; the window's where
    /// unset.
    #[must_use]
    pub fn backdrop(mut self, color: Color) -> Self {
        self.backdrop = Some(color);
        self
    }

    /// The button's id, by which iced's focus operations find it.
    #[must_use]
    pub fn id(mut self, id: impl Into<widget::Id>) -> Self {
        self.id = Some(id.into());
        self
    }
}

/// The widget a [`Checkbox`] or a [`Radio`] becomes.
struct Toggle<'a, Message, Renderer> {
    control: Control,
    label: Element<'a, Message, Theme, Renderer>,
    /// The check's state, an index into the look's states.
    check: usize,
    /// The message a click or a key sends; `None`: disabled.
    message: Option<Message>,
    backdrop: Option<Color>,
    id: Option<widget::Id>,
    look: Arc<ToggleLook>,
    /// The letter its label marks, which takes Alt and it across the window.
    mnemonic: Option<char>,
    /// It is the title of a group box ([`Checkbox::in_a_title`]).
    titles_group: bool,
}

/// The control's own state: pressed, its focus, the pointer's index at the
/// last redraw request, the indicator's fades with the check's, and the
/// container's.
struct State {
    pressed: bool,
    /// Space or Select went down while focused and is not yet released.
    key_held: bool,
    focus: Focus,
    pointer: Option<usize>,
    indicator: IndicatorFades,
    container: Fades,
    /// What Alt and the label's letter does to it, marked by the window
    /// (`super::mnemonic::dispatch`) and taken on the same key press.
    mnemonic: Option<MnemonicEffect>,
    /// An arrow brought the focus from another radio button of the group,
    /// marked by [`super::RadioGroup`] and taken on the same key press.
    arrived: Option<Arrival>,
    /// Another radio button of its group is the group's Tab stop, as
    /// [`super::RadioGroup`] said last.
    passed_by: bool,
}

/// What an arrow does that brings the focus to a radio button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Arrival {
    /// It chooses the button too.
    Chooses,
    /// It moves the focus alone.
    Alone,
}

/// What an enabled radio button of GTK's or WinUI's hands an operation
/// (`Operation::custom`), for the group it stands in
/// ([`super::RadioGroup`]): whether it is the chosen one, whether it holds
/// the focus, which the operation may take from it, whether the operation
/// gives it the focus, and whether the Tab key passes it by.
pub(crate) struct RadioSpot {
    pub(crate) chosen: bool,
    pub(crate) focused: bool,
    pub(crate) goes_here: Option<Arrival>,
    pub(crate) passed_by: bool,
}

impl<Message, Renderer> Toggle<'_, Message, Renderer> {
    fn enabled(&self) -> bool {
        self.message.is_some()
    }

    /// Whether the Tab key reaches the control, or the group it stands in
    /// where another radio button is the group's Tab stop.
    fn is_tab_stop(&self) -> bool {
        self.enabled() && self.look.answers.is_tab_stop()
    }

    /// Whether it says to the group it stands in that it is a radio button
    /// of it, for the arrows.
    fn goes_by_arrows(&self) -> bool {
        self.control == Control::Radio
            && matches!(self.look.answers.rule, AnswerRule::Gtk | AnswerRule::WinUi)
    }

    /// The pointer's state, an index of [`POINTER`]: pressed while Space or
    /// Select holds the focused control down, hovered too only where the
    /// pointer is over it.
    fn pointer(&self, state: &State, bounds: Rectangle, cursor: mouse::Cursor) -> usize {
        if state.key_held {
            if cursor.is_over(bounds) { 2 } else { 3 }
        } else if !cursor.is_over(bounds) {
            0
        } else if state.pressed {
            2
        } else {
            1
        }
    }

    /// The state the control is drawn in.
    fn shown(&self, state: &State) -> WidgetState {
        let check = self.control.checks().get(self.check).copied();
        let check = check.unwrap_or(WidgetState::NONE);
        if !self.enabled() {
            return check | WidgetState::DISABLED;
        }
        let [unfocused, focused, by_key] = FOCUSED;
        let focus = if !(state.focus.field && state.focus.window) {
            unfocused
        } else if state.focus.by_key {
            by_key
        } else {
            focused
        };
        let pointer = state.pointer.and_then(|i| POINTER.get(i)).copied();
        check | focus | pointer.unwrap_or(WidgetState::NONE)
    }

    /// The look at `state`, a disabled one faded where the theme states an
    /// opacity.
    fn look_at(&self, state: WidgetState) -> Option<StateLook> {
        self.look.faded_at(state, self.backdrop)
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Toggle<'_, Message, Renderer>
where
    Message: Clone,
    Renderer: text::Renderer + svg::Renderer,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            pressed: false,
            key_held: false,
            focus: Focus::default(),
            pointer: None,
            indicator: IndicatorFades::default(),
            container: Fades::default(),
            mnemonic: None,
            arrived: None,
            passed_by: false,
        })
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.label)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.label));
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    /// The indicator, the gap and the label side by side in the container's
    /// padding, from the right in a right-to-left context (the indicator on
    /// the whole pixel at or left of its place), each centred in its height, an odd pixel below it (kde fact
    /// K183), the container at least its least size; no gap before a label
    /// of no width.
    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let Some(child) = tree.children.first_mut() else {
            return layout::Node::new(Size::ZERO);
        };
        let ContainerLook {
            padding, min_size, ..
        } = self.look.container;
        let (side, gap) = (self.look.size, self.look.gap);
        let room = limits.shrink(padding).shrink(Size::new(side + gap, 0.0));
        let label = self.label.as_widget_mut().layout(child, renderer, &room);
        let text = label.size();
        let gap = if text.width > 0.0 { gap } else { 0.0 };
        let content = side.max(text.height);
        let size = Size::new(
            (side + gap + text.width + padding.x()).max(min_size.width),
            (content + padding.y()).max(min_size.height),
        );
        let top = |height: f32| {
            padding.top
                + ((size.height - padding.y() - height) / 2.0)
                    .max(0.0)
                    .floor()
        };
        let (box_x, label_x) = if self.look.rtl {
            // On a whole pixel, as `top` places it: the label's width,
            // in the control's, is a fraction.
            let box_x = (size.width - padding.right - side).floor();
            (box_x, box_x - gap - text.width)
        } else {
            (padding.left, padding.left + side + gap)
        };
        layout::Node::with_children(
            size,
            vec![
                layout::Node::new(Size::new(side, side)).move_to(Point::new(box_x, top(side))),
                label.move_to(Point::new(label_x, top(text.height))),
            ],
        )
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let bounds = layout.bounds();
        if let Some(mark) = self.mnemonic {
            let kind = match self.control {
                Control::Checkbox if self.titles_group => MnemonicControlKind::CheckableGroupBox,
                Control::Checkbox => MnemonicControlKind::CheckBox,
                Control::Radio => MnemonicControlKind::Radio {
                    checked: self.check > 0,
                },
            };
            let control = MnemonicControl::new(Some(mark), self.enabled(), true, kind);
            let takes_focus = self.is_tab_stop();
            let mut spot = Spot::new(control, takes_focus, owner(tree, 0));
            operation.custom(self.id.as_ref(), bounds, &mut spot);
            if spot.set
                && let Some(state) = state_mut::<State>(tree)
            {
                state.mnemonic = spot.effect;
                // A button its group passes by hands its focus to no
                // operation ([`super::RadioGroup`]) until it has it.
                if takes_focus && state.passed_by && spot.effect.is_some_and(focuses) {
                    state.focus.focus();
                }
            }
        }
        if !self.enabled() {
            operation.custom(self.id.as_ref(), bounds, &mut Disabled(self.id.clone()));
        } else if let Some(state) = state_mut::<State>(tree) {
            // iced 0.14's own `checkbox` and `radio` take no focus
            // (iced_widget 0.14.2 `src/checkbox.rs`, `src/radio.rs`).
            if self.look.answers.reports(state.focus) && (state.focus.field || !state.passed_by) {
                operation.focusable(self.id.as_ref(), bounds, &mut state.focus);
            }
            if self.goes_by_arrows() {
                let mut spot = RadioSpot {
                    chosen: self.check > 0,
                    focused: state.focus.field,
                    goes_here: None,
                    passed_by: state.passed_by,
                };
                operation.custom(self.id.as_ref(), bounds, &mut spot);
                state.passed_by = spot.passed_by;
                if spot.goes_here.is_some() {
                    state.arrived = spot.goes_here;
                    state.focus.focus();
                } else if !spot.focused {
                    state.focus.unfocus();
                }
            } else {
                state.passed_by = false;
            }
        }
        operation.container(self.id.as_ref(), bounds);
        let (Some(child), Some(label)) = (tree.children.first_mut(), layout.children().nth(1))
        else {
            return;
        };
        operation.traverse(&mut |operation| {
            self.label
                .as_widget_mut()
                .operate(child, label, renderer, operation);
        });
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let enabled = self.enabled();
        let Some(state) = state_mut::<State>(tree) else {
            return;
        };
        let before = state.focus;
        let stays = [
            rings_stay(self.look.rings),
            rings_stay(self.look.container.rings),
            lines_stay(self.look.container.underlines),
        ];
        // How the indicators come and go is taken in below, once this event
        // has changed the focus.
        state.focus.see(event, &stays, shell);
        // Alt and the label's letter, as the window marked it: toggled,
        // checked or focused, the focus shown as a key's (K617, K618).
        if let Event::Keyboard(keyboard::Event::KeyPressed { .. }) = event
            && let Some(effect) = state.mnemonic.take()
        {
            if publishes(effect)
                && let Some(message) = &self.message
            {
                shell.publish(message.clone());
            }
            if state.focus.field {
                state.focus.by_key = true;
            }
            shell.capture_event();
            shell.request_redraw();
            return;
        }
        match event {
            // A check box's focus back with the window's is no keyboard
            // focus: no ring until the next (K949, K1009: a `QCheckBox`'s
            // `QFocusFrame` gone after the window is made inactive and
            // active again; a radio button's not measured).
            Event::Window(window_event) if self.control == Control::Checkbox => {
                state.focus.window_event(window_event);
            }
            Event::Window(window::Event::Focused) => state.focus.window = true,
            Event::Window(window::Event::Unfocused) => state.focus.window = false,
            _ => {}
        }
        if !enabled {
            state.focus.unfocus();
            state.pressed = false;
            state.key_held = false;
        }
        // A theme switched to one that states no interaction leaves no
        // focus, as the box takes none there.
        let answers = self.look.answers;
        if !answers.holds_focus() {
            state.focus.unfocus();
        }
        // The focus an arrow brought from another radio button of the group
        // chooses this one where the arrow does, which that press of the key
        // tells ([`super::RadioGroup`]).
        if let Event::Keyboard(keyboard::Event::KeyPressed { .. }) = event
            && let Some(arrived) = state.arrived.take()
        {
            if self.check == 0
                && arrived == Arrival::Chooses
                && let Some(message) = &self.message
            {
                shell.publish(message.clone());
            }
            state.focus.by_key = true;
            shell.capture_event();
            shell.request_redraw();
            return;
        }
        if let (Some(child), Some(label)) = (tree.children.first_mut(), layout.children().nth(1)) {
            self.label.as_widget_mut().update(
                child, event, label, cursor, renderer, clipboard, shell, viewport,
            );
        }
        let Some(state) = state_mut::<State>(tree) else {
            return;
        };
        // A press elsewhere takes the focus even where a widget before this
        // one captured it, as iced's text input lets it go: iced's `Column`
        // hands every child each event.
        if let Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
        | Event::Touch(touch::Event::FingerPressed { .. }) = event
            && !cursor.is_over(bounds)
        {
            state.focus.unfocus();
        }
        // Where the theme states no `button.interaction`, iced's own
        // `checkbox`'s and `radio`'s: toggled at a left press, no key, no
        // focus at a press (iced_widget 0.14.2 `src/checkbox.rs`,
        // `src/radio.rs`, `update`); under `NsButton` the pointer's are
        // these too. The release then only ends the pressed look, whoever
        // captured it.
        if !answers.press_focuses()
            && matches!(
                event,
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
                    | Event::Touch(
                        touch::Event::FingerLifted { .. } | touch::Event::FingerLost { .. }
                    )
            )
        {
            state.pressed = false;
        }
        if enabled && !shell.is_event_captured() {
            match event {
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                | Event::Touch(touch::Event::FingerPressed { .. }) => {
                    if cursor.is_over(bounds) {
                        state.pressed = true;
                        if answers.press_focuses() {
                            state.focus.focus();
                        } else if let Some(message) = &self.message {
                            shell.publish(message.clone());
                        }
                        shell.capture_event();
                    }
                }
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
                | Event::Touch(touch::Event::FingerLifted { .. }) => {
                    if state.pressed {
                        state.pressed = false;
                        if cursor.is_over(bounds)
                            && let Some(message) = &self.message
                        {
                            shell.publish(message.clone());
                        }
                        shell.capture_event();
                    }
                }
                Event::Touch(touch::Event::FingerLost { .. }) => state.pressed = false,
                Event::Keyboard(keyboard::Event::KeyPressed {
                    key: keyboard::Key::Named(named),
                    repeat,
                    ..
                }) if state.focus.field && answers.key(*named, false) == Some(KeyPress::Acts) => {
                    let chosen = self.control == Control::Radio && self.check > 0;
                    if !repeat
                        && !chosen
                        && let Some(message) = &self.message
                    {
                        shell.publish(message.clone());
                    }
                    shell.capture_event();
                }
                Event::Keyboard(keyboard::Event::KeyPressed {
                    key: keyboard::Key::Named(named),
                    repeat,
                    ..
                }) if state.focus.field && answers.key(*named, false) == Some(KeyPress::Holds) => {
                    if !repeat {
                        state.key_held = true;
                    }
                    shell.capture_event();
                }
                Event::Keyboard(keyboard::Event::KeyReleased {
                    key: keyboard::Key::Named(named),
                    ..
                }) if state.key_held && answers.key(*named, false) == Some(KeyPress::Holds) => {
                    state.key_held = false;
                    if state.focus.field
                        && let Some(message) = &self.message
                    {
                        shell.publish(message.clone());
                    }
                    shell.capture_event();
                }
                // The keypad's `+` checks a check box that is not mixed and
                // `-` unchecks it, each at its press.
                Event::Keyboard(keyboard::Event::KeyPressed { .. })
                    if state.focus.field
                        && self.control == Control::Checkbox
                        && self.check < 2
                        && answers.keypad_checks(event).is_some() =>
                {
                    state.key_held = false;
                    if answers.keypad_checks(event) != Some(self.check > 0)
                        && let Some(message) = &self.message
                    {
                        shell.publish(message.clone());
                    }
                    shell.capture_event();
                }
                Event::Keyboard(keyboard::Event::KeyPressed { .. })
                    if state.key_held && answers.another_key_drops() =>
                {
                    state.key_held = false;
                }
                // Escape while the key holds the control pressed lets it go
                // without toggling it, as `QAbstractButton` does.
                Event::Keyboard(keyboard::Event::KeyPressed {
                    key: keyboard::Key::Named(keyboard::key::Named::Escape),
                    ..
                }) if state.key_held => {
                    state.key_held = false;
                    shell.capture_event();
                }
                _ => {}
            }
        }
        // A control the key holds pressed that loses the focus, or whose
        // window loses it, is let go without being toggled.
        if state.key_held && !(state.focus.field && state.focus.window) {
            state.key_held = false;
        }
        let pointer = self.pointer(state, bounds, cursor);
        state.focus.come_and_go(event, &stays, shell);
        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            state.pointer = Some(pointer);
            let shown = self.shown(state);
            let mut running = state.indicator.frame(&self.look, shown, *now);
            if let Some(runs) = &self.look.container.fades {
                running |= state.container.frame(runs, shown, *now).1;
            }
            if running {
                shell.request_redraw();
            }
        } else if state.pointer.is_some_and(|last| last != pointer) || state.focus != before {
            shell.request_redraw();
        }
    }

    /// The container; the indicator in its passes; the check box's mark, or the radio
    /// button's dot, centred on it; the label in the state's colour, the
    /// container's line under it; the focus ring round the indicator or the
    /// whole control, and the container's own round the whole.
    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let Some(state) = state_of::<State>(tree) else {
            return;
        };
        let (shown, focus) = (self.shown(state), state.focus);
        let (Some(look), Some(indicator)) = (self.look_at(shown), layout.children().next()) else {
            return;
        };
        let container = faded_look(
            self.look.container.fades.as_ref(),
            &state.container,
            shown,
            |state| {
                self.look_at(state)
                    .map_or_else(|| look.container.clone(), |look| look.container)
            },
        );
        let bounds = indicator.bounds();
        crate::scale::with_widget(layout.bounds(), || {
            paint_part(renderer, layout.bounds(), &container);
            draw_indicator(
                renderer,
                bounds,
                (&self.look, self.control),
                (shown, &state.indicator),
                |state| self.look_at(state),
                style.text_color,
                viewport,
            );
        });
        if let (Some(child), Some(label)) = (tree.children.first(), layout.children().nth(1)) {
            self.label.as_widget().draw(
                child,
                renderer,
                theme,
                &renderer::Style {
                    text_color: look.label.map_or(style.text_color, ink),
                },
                label,
                cursor,
                viewport,
            );
            let container = &self.look.container;
            // The control ends at the label's text box where that rounds
            // the label out to a whole pixel.
            let text = text_box(label.bounds());
            let whole = layout.bounds();
            let start = whole.x.min(text.x);
            let end = (whole.x + whole.width).max(text.x + text.width);
            let clip = Rectangle {
                x: start,
                width: end - start,
                ..whole
            };
            if let Some((line, weight)) =
                faded_focus(container.fades.as_ref(), &state.container, shown, |state| {
                    focus.shown_as(state).underlined(container.underlines)
                })
                && let Some(quad) = line.quad(text, clip, crate::scale::current())
            {
                let (quad, background) = weighted(quad, weight);
                renderer.fill_quad(quad, background);
            }
        }
        let whole = layout.bounds();
        let drawn = |rings: (Option<RingLook>, Option<RingLook>), runs, fades: &Fades| {
            faded_focus(runs, fades, shown, |state| {
                focus.shown_as(state).shown(rings.0, rings.1)
            })
        };
        let ring = drawn(
            self.look.rings,
            self.look.fades.as_ref(),
            &state.indicator.flags,
        );
        let container = &self.look.container;
        let round_whole = drawn(container.rings, container.fades.as_ref(), &state.container);
        let around = if self.look.ring_on_indicator {
            bounds
        } else {
            whole
        };
        for ((ring, weight), around) in ring
            .map(|ring| (ring, around))
            .into_iter()
            .chain(round_whole.map(|ring| (ring, whole)))
        {
            for quad in [ring.quad(around), ring.inner_quad(around)]
                .into_iter()
                .flatten()
            {
                let (quad, background) = weighted(quad, weight);
                renderer.fill_quad(quad, background);
            }
        }
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        if self.enabled() && cursor.is_over(layout.bounds()) {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let child = tree.children.first_mut()?;
        let label = layout.children().nth(1)?;
        self.label
            .as_widget_mut()
            .overlay(child, label, renderer, viewport, translation)
    }
}

/// The indicator of `control` drawn on `bounds` at `state`, its fades and
/// its check where `fades` left them, `look_at` giving the look of its
/// `toggle` at any state: the box or the circle in its passes
/// ([`native_theme::indicator_passes`]), then the check box's mark (iced's
/// own where the theme states no shape for the checked one) in the mark's
/// colour, else `text_color`, or the radio button's dot.
///
/// While the check changes, `c` of the way on: where the theme states
/// `checkbox.check_reveal` `DrawnAlong`, towards checked the mark is drawn
/// along its lines ([`Written::drawn_along`]) at `c` of its opacity
/// (iced's own glyph, whole, at `c` of its colour's alpha) and towards
/// partially checked there is no mark yet (K178); where it states
/// `checkbox.check_reveal_transition` too, the mark is drawn from unchecked
/// to checked by that, at its whole opacity, iced's glyph and the partial
/// mark whole at once (windows.md E146); where it states no reveal,
/// either mark is whole at once (gnome-rows.md GN-92.9); towards off there
/// is none; where the theme states `radio.dot_reveal` `BreezeGrow` the dot is
/// `c` of its size at opacity `c` both ways (K179), else whole towards
/// checked and gone towards off, and of the size and look on its way from
/// state to state by its own transition (WinUI's grows under the pointer).
pub(crate) fn draw_indicator<Renderer: text::Renderer + svg::Renderer>(
    renderer: &mut Renderer,
    bounds: Rectangle,
    (toggle, control): (&ToggleLook, Control),
    (state, fades): (WidgetState, &IndicatorFades),
    look_at: impl Fn(WidgetState) -> Option<StateLook>,
    text_color: Color,
    viewport: &Rectangle,
) {
    let Some(look) = look_at(state) else {
        return;
    };
    let bounds = on_pixels(bounds);
    let indicator =
        |state| look_at(state).map_or_else(|| look.indicator.clone(), |look| look.indicator);
    match fades.way.look(toggle.moves.as_ref(), state, indicator) {
        Some(way) => paint_part(renderer, bounds, &way),
        None => {
            let passes = toggle.passes(fades, state);
            paint_indicator(renderer, bounds, &look.indicator, &passes, indicator);
        }
    }
    let check = if state.contains(WidgetState::INDETERMINATE) {
        2
    } else {
        usize::from(state.contains(WidgetState::CHECKED))
    };
    let changing = fades.check(state).map(|(_, c)| c);
    match (control, check) {
        (Control::Checkbox, 1) => {
            let color = look.mark.over(text_color);
            let coming = changing.filter(|_| toggle.mark_comes == MarkComes::WithFade);
            let mark = toggle.marks.first().and_then(Option::as_ref);
            let in_part = fades
                .drawn(state)
                .and_then(|share| mark.map(|mark| mark.drawn_to(share)));
            match (in_part.as_ref().or(mark), coming) {
                (Some(mark), Some(c)) => {
                    let opacity = Some(look.mark.opacity.map_or(c, |own| own * c));
                    mark.drawn_along(c)
                        .draw(renderer, bounds.center(), color, opacity, *viewport);
                }
                (Some(mark), None) => {
                    mark.draw(
                        renderer,
                        bounds.center(),
                        color,
                        look.mark.opacity,
                        *viewport,
                    );
                }
                (None, Some(c)) => iced_check(renderer, bounds, color.scale_alpha(c), viewport),
                (None, None) => iced_check(renderer, bounds, color, viewport),
            }
        }
        (Control::Checkbox, 2) => {
            let is_coming = changing.is_some() && toggle.mark_comes == MarkComes::WithFade;
            if let Some(mark) = toggle.marks.get(1).and_then(Option::as_ref)
                && !is_coming
            {
                let color = look.mark.over(text_color);
                mark.draw(
                    renderer,
                    bounds.center(),
                    color,
                    look.mark.opacity,
                    *viewport,
                );
            }
        }
        (Control::Radio, _) => {
            let selected =
                |at: WidgetState| look_at(at | WidgetState::CHECKED).and_then(|look| look.dot);
            let dot = match changing.filter(|_| toggle.dot_grows) {
                Some(c) => {
                    selected(state).map(|dot| (dot.look().clone().grown_to(c), dot.width() * c))
                }
                None => selected(state).filter(|_| check == 1).map(|dot| {
                    let moves = toggle.dot_moves.as_ref();
                    let dot = dot.on_its_way(&fades.dot, moves, state, selected);
                    (dot.look().clone(), dot.width())
                }),
            };
            if let Some((dot, side)) = dot.filter(|(_, side)| *side > 0.0) {
                let centre = bounds.center();
                let at = Rectangle {
                    x: centre.x - side / 2.0,
                    y: centre.y - side / 2.0,
                    width: side,
                    height: side,
                };
                paint_part_at(renderer, at, &dot);
            }
        }
        _ => {}
    }
}

/// The share of its box's height iced's check box sets its check mark at
/// (iced_widget 0.14.2 `src/checkbox.rs`, `draw`).
const ICED_CHECK: f32 = 0.7;

/// iced's own check mark, as its check box draws it: the renderer's
/// `CHECKMARK_ICON` of its icon font at [`ICED_CHECK`] of the box, centred.
fn iced_check<Renderer: text::Renderer>(
    renderer: &mut Renderer,
    bounds: Rectangle,
    color: Color,
    viewport: &Rectangle,
) {
    renderer.fill_text(
        text::Text {
            content: Renderer::CHECKMARK_ICON.to_string(),
            font: Renderer::ICON_FONT,
            size: Pixels(bounds.height * ICED_CHECK),
            line_height: text::LineHeight::default(),
            bounds: bounds.size(),
            align_x: text::Alignment::Center,
            align_y: alignment::Vertical::Center,
            shaping: text::Shaping::Basic,
            wrapping: text::Wrapping::default(),
        },
        bounds.center(),
        color,
        *viewport,
    );
}

impl<'a, Message, Renderer> From<Checkbox<'a, Message, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: Clone + 'a,
    Renderer: text::Renderer + svg::Renderer + 'a,
{
    fn from(checkbox: Checkbox<'a, Message, Renderer>) -> Self {
        let asks = checkbox.checked != Checked::On;
        Element::new(Toggle {
            control: Control::Checkbox,
            label: checkbox.label,
            check: checkbox.checked.index(),
            message: checkbox.on_toggle.map(|f| f(asks)),
            backdrop: checkbox.backdrop,
            id: checkbox.id,
            look: checkbox.look,
            mnemonic: checkbox.mnemonic,
            titles_group: checkbox.titles_group,
        })
    }
}

impl<'a, Message, Renderer> From<Radio<'a, Message, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: Clone + 'a,
    Renderer: text::Renderer + svg::Renderer + 'a,
{
    fn from(radio: Radio<'a, Message, Renderer>) -> Self {
        Element::new(Toggle {
            control: Control::Radio,
            label: radio.label,
            check: usize::from(radio.selected),
            message: radio.on_press,
            backdrop: radio.backdrop,
            id: radio.id,
            look: radio.look,
            mnemonic: radio.mnemonic,
            titles_group: false,
        })
    }
}

#[cfg(test)]
mod tests;
