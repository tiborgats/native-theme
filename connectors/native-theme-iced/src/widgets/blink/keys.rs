//! What a key and a press of the pointer do to a blink that runs and to one
//! that has ended (`caret.blink_timeout_ms`).

use iced_core::keyboard;
use iced_core::time::{Duration, Instant};
use iced_core::{Event, mouse, touch};
use native_theme::CaretTyping;

use super::{Blink, Typed, is_modifier};

/// Whether `event` is the press that places a field's caret: the left
/// button's, or a finger's.
pub(crate) fn places_the_caret(event: &Event) -> bool {
    matches!(
        event,
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. })
    )
}

/// Whether `key` is one of the four arrows, which start GTK's entry's blink
/// again; that Home and End do is not measured, and they are as a letter.
pub(super) fn is_arrow(key: &keyboard::Key) -> bool {
    use keyboard::key::Named;
    matches!(
        key,
        keyboard::Key::Named(
            Named::ArrowLeft | Named::ArrowRight | Named::ArrowUp | Named::ArrowDown
        )
    )
}

impl Blink {
    /// Whether the blink is past its time-out at `now`, its clock started at
    /// `started` and typed in since as `typed` holds.
    fn ended(self, started: Instant, typed: Typed, now: Instant) -> bool {
        (self.timeout).is_some_and(|t| typed.quiet(started, now).as_millis() > u128::from(t))
    }

    /// Takes in `event`, a key the focused field received at `now`, its clock
    /// started at `started` and typed in since as `typed` holds, under
    /// `typing`; when the clock is started after it. Under
    /// [`CaretTyping::Unaffected`] a key's press but an arrow's leaves a
    /// blink that runs as it is, its end too, and starts one that has ended
    /// again as the focus does (gnome-rows.md GN-86.6, GN-86.7); what every
    /// other does is [`Typed::key`]'s.
    pub(crate) fn key(
        self,
        started: Instant,
        typed: &mut Typed,
        typing: Option<CaretTyping>,
        event: &keyboard::Event,
        now: Instant,
    ) -> Instant {
        let again = typing == Some(CaretTyping::Unaffected)
            && matches!(event, keyboard::Event::KeyPressed { key, .. } if !is_modifier(key))
            && self.ended(started, *typed, now);
        if typed.key(typing, event, now) {
            now
        } else if again {
            typed.clear();
            now
        } else {
            started
        }
    }

    /// Takes in a press of the pointer at `now` that places the focused
    /// field's caret, under a `caret_typing` that [keeps the blink at
    /// it](Typed::keeps_at_a_click), its clock started at `started`; when the
    /// clock is started after it. The blink goes on in its phase and its end
    /// is put off to the whole time-out after the press; one that has ended
    /// starts again where `again`, as the focus starts it (GN-86.5, GN-86.6).
    pub(crate) fn click(
        self,
        started: Instant,
        typed: &mut Typed,
        again: bool,
        now: Instant,
    ) -> Instant {
        if !self.ended(started, *typed, now) {
            typed.kept = Some(now);
            started
        } else if again {
            typed.clear();
            now
        } else {
            started
        }
    }

    /// How long after its clock's start the blink begins: a hidden part
    /// later after the key that showed the caret ([`Typed::late`]), so that
    /// its next fade comes a whole cycle less one fade after the key.
    pub(super) fn wait(self, typed: Typed) -> Duration {
        if typed.late {
            Duration::from_millis(u64::from(self.off))
        } else {
            Duration::ZERO
        }
    }
}

#[cfg(test)]
mod tests {
    use iced_core::keyboard::key::Named;
    use native_theme::CaretSpec;

    use super::*;
    use crate::widgets::drop_down::tests::key_event;
    use crate::widgets::text_field::tests::home_key;

    const UNAFFECTED: Option<CaretTyping> = Some(CaretTyping::Unaffected);
    const RESTARTS: Option<CaretTyping> = Some(CaretTyping::RestartsAtPress);

    /// The blink of 600 ms shown and hidden, its fade 300, that ends after
    /// `timeout` ms.
    fn blink(timeout: Option<u32>) -> Blink {
        let mut caret = CaretSpec::default();
        caret.blink_on_ms = Some(600);
        caret.blink_off_ms = Some(600);
        caret.fade_ms = Some(300);
        caret.blink_timeout_ms = timeout;
        Blink::of(&caret)
    }

    fn keyed(event: Event) -> Result<keyboard::Event, &'static str> {
        match event {
            Event::Keyboard(key) => Ok(key),
            _ => Err("no key"),
        }
    }

    fn letter() -> Result<keyboard::Event, &'static str> {
        let d = keyboard::Key::Character("d".into());
        keyed(key_event(d, Some("d"), false))
    }

    fn arrow() -> Result<keyboard::Event, &'static str> {
        keyed(key_event(
            keyboard::Key::Named(Named::ArrowLeft),
            None,
            false,
        ))
    }

    /// The opacity of `blink` at each of `wants`' times, in ms after `from`.
    fn assert_opacities(
        blink: Blink,
        (started, typed): (Instant, Typed),
        from: Instant,
        wants: &[(u64, f32)],
    ) {
        for &(t, want) in wants {
            let got = blink.opacity_at(started, typed, from + Duration::from_millis(t));
            assert!((got - want).abs() < 1e-5, "at {t}: {got}, expected {want}");
        }
    }

    /// `Unaffected` (GN-34, GN-74): letters every 330 ms, pressed and
    /// released, leave the clock, the blink's phase, its fade and its end as
    /// they were without any (GN-86.7).
    #[test]
    fn letters_leave_the_blink_alone_where_the_theme_says_so() -> Result<(), &'static str> {
        let blink = blink(Some(10_000));
        let start = Instant::now();
        let mut typed = Typed::default();
        let release = keyed(home_key(false))?;
        for ms in (0..9_900).step_by(330) {
            let now = start + Duration::from_millis(ms);
            for event in [letter()?, release.clone()] {
                let clock = blink.key(start, &mut typed, UNAFFECTED, &event, now);
                assert_eq!(clock, start, "at {ms}");
                assert_eq!(typed, Typed::default(), "at {ms}");
            }
        }
        assert!(!Typed::restarts_at_press(UNAFFECTED));
        Ok(())
    }

    /// A letter after the end of the blink starts it again as the focus
    /// does, its first fade 300 ms after it; its release does not
    /// (GN-86.6).
    #[test]
    fn a_letter_after_the_end_starts_the_blink_again() -> Result<(), &'static str> {
        let blink = blink(Some(10_000));
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        let mut typed = Typed::default();
        let released = blink.key(
            start,
            &mut typed,
            UNAFFECTED,
            &keyed(home_key(false))?,
            at(11_500),
        );
        assert_eq!(released, start);
        let again = blink.key(start, &mut typed, UNAFFECTED, &letter()?, at(11_500));
        assert_eq!(again, at(11_500));
        let wants = [(0, 1.0), (300, 1.0), (450, 0.5), (600, 0.0), (1200, 1.0)];
        assert_opacities(blink, (again, typed), again, &wants);
        Ok(())
    }

    /// An arrow under `Unaffected` and any key under `RestartsAtPress`,
    /// pressed 700 ms into the blink, in its hidden half, or after its end,
    /// start it again, shown at once: the next fade 900 ms after the key,
    /// its end at 1200, the caret back at 1800, the blink's end 10 s after
    /// the key (GN-86.7: 882 to 904 ms).
    #[test]
    fn a_key_that_starts_the_blink_again_holds_the_caret_a_cycle_less_a_fade()
    -> Result<(), &'static str> {
        let blink = blink(Some(10_000));
        let start = Instant::now();
        for (typing, key) in [
            (UNAFFECTED, arrow()?),
            (RESTARTS, arrow()?),
            (RESTARTS, letter()?),
        ] {
            for after in [700, 11_500] {
                let now = start + Duration::from_millis(after);
                let mut typed = Typed::default();
                let clock = blink.key(start, &mut typed, typing, &key, now);
                assert_eq!(clock, now, "{typing:?} {after}");
                let wants = [
                    (0, 1.0),
                    (899, 1.0),
                    (1_050, 0.5),
                    (1_200, 0.0),
                    (1_500, 0.0),
                    (1_650, 0.5),
                    (1_800, 1.0),
                    (10_001, 1.0),
                ];
                assert_opacities(blink, (clock, typed), now, &wants);
                let next = |ms| blink.next_change_at(clock, typed, now + Duration::from_millis(ms));
                assert_eq!(next(0), Some(Duration::from_millis(900)), "{typing:?}");
                assert_eq!(next(10_001), None, "{typing:?}: the end");
                // 10 400 falls 200 into a shown part, 9 600 600 before it.
                let hidden = blink.opacity_at(clock, typed, now + Duration::from_millis(9_700));
                assert!(hidden < 1.0, "{typing:?}: blinking before its end");
            }
            assert!(!Typed::restarts_at_press(typing));
        }
        Ok(())
    }

    /// Keys closer together than 900 ms keep the caret shown under
    /// `RestartsAtPress`; a modifier's press and every release start
    /// nothing.
    #[test]
    fn keys_in_a_row_keep_the_caret_shown_where_each_restarts() -> Result<(), &'static str> {
        let blink = blink(Some(10_000));
        let start = Instant::now();
        let mut typed = Typed::default();
        let mut clock = start;
        for ms in (0..4_000).step_by(800) {
            let now = start + Duration::from_millis(ms);
            clock = blink.key(clock, &mut typed, RESTARTS, &letter()?, now);
            assert_eq!(clock, now);
            assert_opacities(blink, (clock, typed), now, &[(0, 1.0), (799, 1.0)]);
        }
        let now = clock + Duration::from_millis(1_250);
        let shift = keyboard::Key::Named(Named::Shift);
        for event in [key_event(shift, None, false), home_key(false)] {
            let after = blink.key(clock, &mut typed, RESTARTS, &keyed(event)?, now);
            assert_eq!(after, clock);
        }
        Ok(())
    }

    /// A press of the pointer under both (GN-86.5, GN-86.6): 5 s into the
    /// blink it leaves the phase and puts the end off to 15 s; after that
    /// end one that starts it again does, its first fade 300 ms later, one
    /// at the caret's own place in an entry does not.
    #[test]
    fn a_click_keeps_the_phase_and_puts_off_the_end() {
        for typing in [UNAFFECTED, RESTARTS] {
            assert!(Typed::keeps_at_a_click(typing));
        }
        for typing in [
            None,
            Some(CaretTyping::ShownAtPress),
            Some(CaretTyping::SolidUntilRelease),
        ] {
            assert!(!Typed::keeps_at_a_click(typing));
        }
        let blink = blink(Some(10_000));
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        let mut typed = Typed::default();
        assert!(blink.shown_at(start, typed, at(11_500)), "ended");
        let clock = blink.click(start, &mut typed, true, at(5_000));
        assert_eq!(clock, start);
        // 5 100 is 300 into a shown part, 11 500 in a hidden one.
        assert!(!blink.shown_at(start, typed, at(5_500)));
        assert!(!blink.shown_at(start, typed, at(11_500)), "put off");
        assert!(blink.shown_at(start, typed, at(16_300)), "ended at 15 s");
        assert_eq!(blink.next_change_at(start, typed, at(16_300)), None);

        let own = blink.click(start, &mut typed, false, at(16_300));
        assert_eq!(own, start);
        assert_eq!(blink.next_change_at(start, typed, at(16_300)), None);
        let again = blink.click(start, &mut typed, true, at(16_300));
        assert_eq!(again, at(16_300));
        let wants = [(0, 1.0), (300, 1.0), (450, 0.5), (700, 0.0)];
        assert_opacities(blink, (again, typed), again, &wants);
    }
}
