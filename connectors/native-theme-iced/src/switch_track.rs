//! A switch's track, and its thumb's fill, on the way from one look to the
//! next, each by the transition the theme states for it (`switch.track`,
//! `switch.thumb`).
//!
//! iced hands a widget its theme only as it draws, so what the switch's tree
//! keeps is not the look but the states it is of, each with its share.

use iced_core::time::Instant;
use iced_core::{Background, Color};
use iced_widget::toggler::Style;
use native_theme::{PartStyle, ResolvedTheme, WidgetState};

use crate::fade::{Blend, Fade, Motion};
use crate::mapping::ramp::Ramp;

/// A state the track has a look of, off and on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Face {
    Rest,
    Hovered,
    /// With the keyboard's focus shown.
    Focused,
    FocusedHovered,
    /// Held by a key, the pointer away.
    Pressed,
    /// Held by the pointer on it, or by a key with the pointer on it.
    PressedHovered,
    Disabled,
    /// Disabled, under the pointer.
    DisabledHovered,
}

impl Face {
    pub(crate) const ALL: [Self; 8] = [
        Self::Rest,
        Self::Hovered,
        Self::Focused,
        Self::FocusedHovered,
        Self::Pressed,
        Self::PressedHovered,
        Self::Disabled,
        Self::DisabledHovered,
    ];

    pub(crate) fn state(self) -> WidgetState {
        match self {
            Self::Rest => WidgetState::NONE,
            Self::Hovered => WidgetState::HOVER,
            Self::Focused => WidgetState::FOCUS_VISIBLE,
            Self::FocusedHovered => WidgetState::FOCUS_VISIBLE | WidgetState::HOVER,
            Self::Pressed => WidgetState::PRESSED | WidgetState::FOCUS_VISIBLE,
            Self::PressedHovered => WidgetState::PRESSED | WidgetState::HOVER,
            Self::Disabled => WidgetState::DISABLED,
            Self::DisabledHovered => WidgetState::DISABLED | WidgetState::HOVER,
        }
    }
}

/// The motions of the track, or of the thumb's fill, to a [`Face`], off and
/// on; all `None`, at once, where the theme states none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct FaceMotions {
    rest: [Option<Motion>; 2],
    hovered: [Option<Motion>; 2],
    focused: [Option<Motion>; 2],
    focused_hovered: [Option<Motion>; 2],
    pressed: [Option<Motion>; 2],
    pressed_hovered: [Option<Motion>; 2],
    disabled: [Option<Motion>; 2],
    disabled_hovered: [Option<Motion>; 2],
}

/// The homes of the track's transition and of its fades, which a track does
/// not draw.
pub(crate) const HOMES: (&str, &str) = ("switch.track.transition", "switch.track.fades");

/// The homes of the thumb's transition and of its fades, which a thumb does
/// not draw.
pub(crate) const THUMB_HOMES: (&str, &str) = ("switch.thumb.transition", "switch.thumb.fades");

impl FaceMotions {
    /// The track's: each the `transition` of `switch.track` in the state the
    /// track goes to.
    pub(crate) fn of_track(r: &ResolvedTheme) -> Self {
        Self::of(r, |state| r.switch.track(state), HOMES)
    }

    /// The thumb's fill's: each the `transition` of `switch.thumb` in the
    /// state the thumb goes to.
    pub(crate) fn of_thumb(r: &ResolvedTheme) -> Self {
        Self::of(r, |state| r.switch.thumb(state), THUMB_HOMES)
    }

    /// `part`'s, stated at `homes` ([`Motion::of_part`]); none where the
    /// checked fill follows the thumb (`switch.slide_fill`): the thumb's way
    /// is then the switch's one motion.
    fn of(
        r: &ResolvedTheme,
        part: impl Fn(WidgetState) -> PartStyle,
        homes: (&'static str, &'static str),
    ) -> Self {
        let to = |face: Face| {
            [WidgetState::NONE, WidgetState::CHECKED].map(|on| {
                Motion::of_part(r, &part(face.state() | on), homes)
                    .filter(|_| r.switch.slide_fill.is_none())
            })
        };
        Self {
            rest: to(Face::Rest),
            hovered: to(Face::Hovered),
            focused: to(Face::Focused),
            focused_hovered: to(Face::FocusedHovered),
            pressed: to(Face::Pressed),
            pressed_hovered: to(Face::PressedHovered),
            disabled: to(Face::Disabled),
            disabled_hovered: to(Face::DisabledHovered),
        }
    }

    pub(crate) fn to(&self, (face, is_toggled): (Face, bool)) -> Option<Motion> {
        let [off, on] = match face {
            Face::Rest => self.rest,
            Face::Hovered => self.hovered,
            Face::Focused => self.focused,
            Face::FocusedHovered => self.focused_hovered,
            Face::Pressed => self.pressed,
            Face::PressedHovered => self.pressed_hovered,
            Face::Disabled => self.disabled,
            Face::DisabledHovered => self.disabled_hovered,
        };
        if is_toggled { on } else { off }
    }
}

/// The looks a track shows at once, each a face off or on, with its share:
/// all above 0 and 1 together.
#[derive(Clone, Debug, PartialEq)]
struct Shares(Vec<((Face, bool), f32)>);

impl Blend for Shares {
    /// Held to the two looks where a curve passes its end, as no share can
    /// be below 0.
    fn blend(&self, to: &Self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        let mut shares: Vec<_> = (self.0.iter())
            .map(|(look, share)| (*look, share * (1.0 - t)))
            .collect();
        for (look, share) in &to.0 {
            match shares.iter_mut().find(|(own, _)| own == look) {
                Some((_, own)) => *own += share * t,
                None => shares.push((*look, share * t)),
            }
        }
        shares.retain(|(_, share)| *share > 0.0);
        Self(shares)
    }
}

/// What a switch's tree keeps of its track, or of its thumb's fill, made at
/// the first frame.
pub(crate) struct Fading {
    fade: Fade<Shares>,
    /// What the last frame showed it go to, and that frame's time.
    shown: ((Face, bool), Instant),
}

impl Fading {
    pub(crate) fn new(look: (Face, bool), now: Instant) -> Self {
        Self {
            fade: Fade::new(Shares(vec![(look, 1.0)]), now),
            shown: (look, now),
        }
    }

    /// The frame at `now` of a part in `look`: set off towards it from what
    /// it shows. Whether it changes after it.
    pub(crate) fn go(&mut self, look: (Face, bool), motions: &FaceMotions, now: Instant) -> bool {
        self.fade
            .go(Shares(vec![(look, 1.0)]), motions.to(look), now);
        self.shown = (look, now);
        self.fade.is_running(now)
    }

    /// The fill, its line's colour and its line's width between the
    /// looks it is on its way through, each as `style` has it, a gradient
    /// mixed stop by stop ([`Ramp::mixed`]); `None` where it stands at its
    /// own, where the switch has changed since the last frame, which shows the
    /// change at once until a frame takes it, and between two gradients of
    /// different angles, which change at once.
    pub(crate) fn between(
        &self,
        look: (Face, bool),
        style: impl Fn((Face, bool)) -> Style,
    ) -> Option<(Background, Color, f32)> {
        let (shown, now) = self.shown;
        if shown != look || !self.fade.is_running(now) {
            return None;
        }
        let looks: Vec<(Style, f32)> = (self.fade.look(now).0.into_iter())
            .map(|(look, share)| (style(look), share))
            .collect();
        let (mut passed, mut mix) = (0.0_f32, None);
        for (style, share) in &looks {
            let fill = match style.background {
                Background::Color(fill) => fill,
                Background::Gradient(_) => Color::TRANSPARENT,
            };
            let next = (
                fill,
                style.background_border_color,
                style.background_border_width,
            );
            passed += share;
            let part = share / passed;
            mix = Some(match mix {
                None => next,
                Some((fill, line, width)) => (
                    Color::blend(&fill, &next.0, part),
                    Color::blend(&line, &next.1, part),
                    f32::blend(&width, &next.2, part),
                ),
            });
        }
        let (fill, line, width) = mix?;
        let ramps: Vec<(Option<Ramp>, Option<Color>, f32)> = (looks.iter())
            .map(|(style, share)| match &style.background {
                Background::Color(fill) => (None, Some(*fill), *share),
                Background::Gradient(gradient) => (Some(Ramp::of_iced(gradient)), None, *share),
            })
            .collect();
        let fill = if ramps.iter().any(|(ramp, ..)| ramp.is_some()) {
            let fills: Vec<_> = (ramps.iter())
                .map(|(ramp, fill, share)| (ramp.as_ref(), *fill, *share))
                .collect();
            Ramp::mixed(&fills)?.background()
        } else {
            fill.into()
        };
        Some((fill, line, width))
    }
}
