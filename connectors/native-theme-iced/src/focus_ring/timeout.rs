//! How long a focus's indicator stays without a key
//! (`FocusIndicator::timeout_ms`): gone that long after the last key's
//! press, back with the next one. One that a click shows has had no key and
//! stays. Under a theme that states no time-out nothing is kept and no frame
//! asked for.

use iced_core::time::{Duration, Instant};
use iced_core::{Event, Shell, mouse, touch, window};

use super::turn::Indicator;
use super::{Focus, RingLook, UnderlineLook, key_or_pointer};
use crate::fade::Motion;

/// What one indicator takes of the clock.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Stay {
    /// Its time-out, in ms.
    pub(super) timeout_ms: Option<u32>,
    /// How it comes ([`super::turn`]).
    pub(super) motion: Option<Motion>,
    /// How it goes.
    pub(super) exit: Option<Motion>,
}

/// The [`Stay`]s of one indicator: for a focus that followed no key,
/// none where the indicator shows for a key's alone, and for one that
/// followed a key.
pub(crate) type Stays = [Option<Stay>; 2];

/// The [`Stays`] of a pair of rings: for any focus, and for a key's.
pub(crate) fn rings_stay((pointer, key): (Option<RingLook>, Option<RingLook>)) -> Stays {
    stays(pointer, key)
}

/// The [`Stays`] of a pair of lines: for any focus, and for a key's.
pub(crate) fn lines_stay([pointer, key]: [Option<UnderlineLook>; 2]) -> Stays {
    stays(pointer, key)
}

fn stays<I: Indicator>(pointer: Option<I>, key: Option<I>) -> Stays {
    let pointer = pointer.filter(|own| !own.keyboard_only());
    [pointer, key].map(|own| {
        own.map(|own| Stay {
            timeout_ms: own.timeout_ms(),
            motion: own.motion(),
            exit: own.exit(),
        })
    })
}

/// The time since the last key's press, as far as the time-outs need it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Quiet {
    /// When the last key was pressed; `None` for a focus a click gave, with
    /// no key since, and where no indicator states a time-out.
    pressed: Option<Instant>,
    /// The longest of the time-outs that had passed since then at the last
    /// frame, in ms: it changes only as one passes.
    passed: Option<u32>,
}

impl Quiet {
    /// Takes in a key's press at `now`.
    fn press(&mut self, now: Instant) {
        *self = Self {
            pressed: Some(now),
            passed: None,
        };
    }

    /// Takes in the frame at `now`, where the indicators state `timeouts`.
    fn frame(&mut self, timeouts: impl Iterator<Item = u32>, now: Instant) {
        self.passed = self.pressed.and_then(|pressed| {
            let since = now.saturating_duration_since(pressed);
            timeouts.filter(|ms| since >= millis(*ms)).max()
        });
    }

    /// When the next of `timeouts` passes; `None` where none is left.
    fn next(self, timeouts: impl Iterator<Item = u32>) -> Option<Instant> {
        let pressed = self.pressed?;
        timeouts
            .filter(|ms| !self.gone(Some(*ms)))
            .filter_map(|ms| pressed.checked_add(millis(ms)))
            .min()
    }

    /// Whether an indicator of `timeout_ms` is gone as of the last frame.
    pub(super) fn gone(self, timeout_ms: Option<u32>) -> bool {
        timeout_ms
            .zip(self.passed)
            .is_some_and(|(own, passed)| own <= passed)
    }
}

fn millis(ms: u32) -> Duration {
    Duration::from_millis(u64::from(ms))
}

/// When the last key was pressed, where no button and no finger has been
/// pressed since; the pointer's moves between leave it. By it a press gives
/// GTK's focus its ring (gnome-rows.md GN-92.28).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct LastKey(Option<Instant>);

impl LastKey {
    /// Takes in `event`.
    pub(crate) fn hear(&mut self, event: &Event) {
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(_))
            | Event::Touch(touch::Event::FingerPressed { .. }) => self.0 = None,
            _ if key_or_pointer(event) == Some(true) => self.0 = Some(Instant::now()),
            _ => {}
        }
    }

    /// The moment of that key's press.
    pub(crate) fn pressed(self) -> Option<Instant> {
        self.0
    }
}

impl Focus {
    /// Takes the focus from a pointer's press that followed a key pressed at
    /// `pressed`, as a key gives it: its indicators' time runs from that key.
    pub(crate) fn focus_after_key(&mut self, pressed: Instant) {
        self.field = true;
        self.by_key = true;
        self.quiet.press(pressed);
    }

    /// Takes in `event`, which a widget hands each event it sees before it
    /// answers it: whether the last key-or-pointer event was a key, and for
    /// the time-outs of `stays`, the indicators the widget shows the focus
    /// by, when the last key was pressed, the frame that shows an indicator
    /// again asked for at the press, and at each frame the next one at the
    /// moment an indicator shown goes. How they come and go is taken in after
    /// the widget's answer ([`Focus::come_and_go`]).
    pub(crate) fn see<Message>(
        &mut self,
        event: &Event,
        stays: &[Stays],
        shell: &mut Shell<'_, Message>,
    ) {
        let key = key_or_pointer(event);
        if let Some(key) = key {
            self.key_last = key;
        }
        let all = || (stays.iter().flatten().flatten()).filter_map(|stay| stay.timeout_ms);
        if all().next().is_none() {
            return;
        }
        let (held, by_key) = (self.field && self.window, self.by_key);
        let shown = || {
            stays
                .iter()
                .filter_map(move |[pointer, key]| if by_key { *key } else { *pointer })
                .filter_map(|stay| stay.timeout_ms)
                .filter(move |_| held)
        };
        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            self.quiet.frame(all(), *now);
            if let Some(at) = self.quiet.next(shown()) {
                shell.request_redraw_at(at);
            }
        } else if key == Some(true) {
            self.quiet.press(Instant::now());
            if shown().next().is_some() {
                shell.request_redraw();
            }
        }
    }

    /// The focus [`Focus::of`] `state`, a part's flags in a widget that
    /// holds this one, with the time since this one's last key and its
    /// indicator's way in or out.
    pub(crate) fn shown_as(self, state: native_theme::WidgetState) -> Self {
        Self {
            quiet: self.quiet,
            turn: self.turn,
            ..Self::of(state)
        }
    }
}

#[cfg(test)]
mod tests {
    use iced_core::widget::operation::Focusable as _;
    use iced_core::window::RedrawRequest;
    use iced_core::{Color, keyboard, mouse};
    use native_theme::WidgetState;

    use super::super::ring_look_from;
    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    /// A ring of `timeout_ms`, for a key's focus alone where
    /// `keyboard_only`.
    fn ring(timeout_ms: Option<u32>, keyboard_only: bool) -> Option<RingLook> {
        let ring = ring_look_from(Color::BLACK, 2.0, 1.0, 4.0, keyboard_only)?;
        Some(RingLook { timeout_ms, ..ring })
    }

    /// A Tab's press.
    fn tab() -> Event {
        let key = keyboard::Key::Named(keyboard::key::Named::Tab);
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key,
            physical_key: keyboard::key::Physical::Code(keyboard::key::Code::Tab),
            location: keyboard::Location::Standard,
            modifiers: keyboard::Modifiers::empty(),
            text: None,
            repeat: false,
        })
    }

    fn click() -> Event {
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
    }

    fn frame(now: Instant) -> Event {
        Event::Window(window::Event::RedrawRequested(now))
    }

    /// The frame `focus` asks for at `event` under `rings`.
    fn asked(
        focus: &mut Focus,
        event: &Event,
        rings: (Option<RingLook>, Option<RingLook>),
    ) -> RedrawRequest {
        let mut messages: Vec<()> = Vec::new();
        let mut shell = Shell::new(&mut messages);
        focus.see(event, &[rings_stay(rings)], &mut shell);
        shell.redraw_request()
    }

    /// The clock at 3000 ms, by given instants: there until the moment, gone
    /// from it on, back at the next press; the frame asked for is that
    /// moment, and none once it has passed.
    #[test]
    fn an_indicator_goes_its_time_after_the_last_press() {
        let start = Instant::now();
        let at = |ms: u32| start + millis(ms);
        let timeouts = || std::iter::once(3000);
        let mut quiet = Quiet::default();
        quiet.press(start);
        for (ms, gone) in [(0, false), (2999, false), (3000, true), (9000, true)] {
            quiet.frame(timeouts(), at(ms));
            assert_eq!(quiet.gone(Some(3000)), gone, "at {ms}");
            let next = (!gone).then(|| at(3000));
            assert_eq!(quiet.next(timeouts()), next, "at {ms}");
        }
        quiet.press(at(9500));
        assert!(!quiet.gone(Some(3000)), "back at the press");
        quiet.frame(timeouts(), at(12_499));
        assert!(!quiet.gone(Some(3000)), "counted from the second press");
        assert_eq!(quiet.next(timeouts()), Some(at(12_500)));
        quiet.frame(timeouts(), at(12_500));
        assert!(quiet.gone(Some(3000)));
    }

    /// Two indicators of other time-outs each go at their own, and one that
    /// states none stays.
    #[test]
    fn each_indicator_goes_at_its_own_time() {
        let start = Instant::now();
        let timeouts = || [1000, 3000].into_iter();
        let mut quiet = Quiet::default();
        quiet.press(start);
        quiet.frame(timeouts(), start + millis(1500));
        assert!(quiet.gone(Some(1000)));
        assert!(!quiet.gone(Some(3000)));
        assert!(!quiet.gone(None));
        assert_eq!(quiet.next(timeouts()), Some(start + millis(3000)));
        quiet.frame(timeouts(), start + millis(3000));
        assert!(quiet.gone(Some(3000)) && !quiet.gone(None));
        assert_eq!(quiet.next(timeouts()), None);
    }

    /// A ring of 3000 ms round a field a Tab focused: shown, the next frame
    /// asked for 3000 ms after the press; then gone, no frame asked for; the
    /// next key asks for a frame at once and shows it again. The press's own
    /// instant lies between the two read round it.
    #[test]
    fn a_keys_ring_goes_and_comes_back_with_the_next_key() -> TestResult {
        let rings = (None, ring(Some(3000), false));
        let shown = |focus: Focus| focus.shown(rings.0, rings.1).is_some();
        let mut focus = Focus::default();
        let before = Instant::now();
        assert_eq!(asked(&mut focus, &tab(), rings), RedrawRequest::Wait);
        let after = Instant::now();
        focus.focus();
        let RedrawRequest::At(at) = asked(&mut focus, &frame(after), rings) else {
            return Err("no frame asked for".into());
        };
        assert!(before + millis(3000) <= at && at <= after + millis(3000));
        assert!(shown(focus));
        let _ = asked(&mut focus, &frame(before + millis(2999)), rings);
        assert!(shown(focus), "before its time");
        assert_eq!(asked(&mut focus, &frame(at), rings), RedrawRequest::Wait);
        assert!(!shown(focus), "at its time");
        assert!(focus.field, "the focus stays");
        assert_eq!(asked(&mut focus, &tab(), rings), RedrawRequest::NextFrame);
        assert!(shown(focus), "after the next key");
        Ok(())
    }

    /// A ring a click shows has had no key and stays, a key before the click
    /// forgotten; without that the ring would go 3000 ms after that key.
    #[test]
    fn a_clicks_ring_stays() {
        let rings = (ring(Some(3000), false), ring(Some(3000), false));
        let mut focus = Focus::default();
        let _ = asked(&mut focus, &tab(), rings);
        let _ = asked(&mut focus, &click(), rings);
        focus.focus();
        let late = Instant::now() + millis(60_000);
        assert_eq!(asked(&mut focus, &frame(late), rings), RedrawRequest::Wait);
        assert!(focus.shown(rings.0, rings.1).is_some());
    }

    /// Where no indicator states a time-out, a key and a frame long after it
    /// ask for nothing and the ring stays; where one does but the focus, a
    /// click's, does not show it, a key and a frame ask for nothing either.
    #[test]
    fn no_frame_is_asked_for_where_nothing_goes() {
        let without = (ring(None, false), ring(None, false));
        let mut focus = Focus::default();
        let _ = asked(&mut focus, &tab(), without);
        focus.focus();
        assert_eq!(focus.quiet, Quiet::default());
        let late = Instant::now() + millis(60_000);
        for event in [tab(), frame(late)] {
            assert_eq!(asked(&mut focus, &event, without), RedrawRequest::Wait);
        }
        assert!(focus.shown(without.0, without.1).is_some());

        let keys = (ring(Some(3000), true), ring(Some(3000), true));
        let mut focus = Focus::default();
        let _ = asked(&mut focus, &click(), keys);
        focus.focus();
        for event in [tab(), frame(Instant::now())] {
            assert_eq!(asked(&mut focus, &event, keys), RedrawRequest::Wait);
        }
    }

    /// A line under a label goes by its own time-out too, asked with the
    /// flags of its part.
    #[test]
    fn a_line_goes_by_its_time_too() {
        let line = UnderlineLook {
            color: Color::BLACK,
            width: 1.0,
            offset: 0.0,
            keyboard_only: false,
            timeout_ms: Some(3000),
            motion: None,
            exit: None,
        };
        let drawn = |focus: Focus| focus.underlined([Some(line); 2]).is_some();
        let flags = WidgetState::FOCUSED | WidgetState::FOCUS_VISIBLE;
        let stays = [lines_stay([Some(line); 2])];
        let mut focus = Focus::default();
        let mut messages: Vec<()> = Vec::new();
        let mut shell = Shell::new(&mut messages);
        focus.see(&tab(), &stays, &mut shell);
        focus.focus();
        assert!(drawn(focus.shown_as(flags)));
        let late = Instant::now() + millis(3000);
        focus.see(&frame(late), &stays, &mut shell);
        assert!(!drawn(focus.shown_as(flags)));
        assert!(drawn(Focus::of(flags)), "with no clock");
    }
}
