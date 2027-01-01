//! What a key does to a blink that runs and to one that has ended
//! (`caret.blink_timeout_ms`).

use iced_core::keyboard;
use iced_core::time::Instant;
use native_theme::CaretTyping;

use super::{Blink, Typed};

impl Blink {
    /// Takes in `event`, a key the focused field received at `now`, its clock
    /// started at `started` and typed in since as `typed` holds, under
    /// `typing`; when the clock is started after it. Under
    /// [`CaretTyping::Unaffected`] a key's press leaves a blink that runs as
    /// it is and puts off its end, and starts one that has ended again,
    /// shown, as GTK's does at a key after the time-out (gnome-rows.md
    /// GN-74).
    pub(crate) fn key(
        self,
        started: Instant,
        typed: &mut Typed,
        typing: Option<CaretTyping>,
        event: &keyboard::Event,
        now: Instant,
    ) -> Instant {
        let ended = (self.timeout)
            .is_some_and(|t| typed.quiet(started, now).as_millis() > u128::from(t))
            && typing == Some(CaretTyping::Unaffected)
            && matches!(event, keyboard::Event::KeyPressed { .. });
        if typed.key(typing, event, now) || ended {
            now
        } else {
            started
        }
    }
}

#[cfg(test)]
mod tests {
    use iced_core::Event;
    use iced_core::time::Duration;
    use native_theme::CaretSpec;

    use super::*;
    use crate::widgets::text_field::tests::home_key;

    const UNAFFECTED: Option<CaretTyping> = Some(CaretTyping::Unaffected);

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

    fn key(pressed: bool) -> Result<keyboard::Event, &'static str> {
        match home_key(pressed) {
            Event::Keyboard(key) => Ok(key),
            _ => Err("no key"),
        }
    }

    /// `Unaffected` (GN-34, GN-74): keys every 330 ms, pressed and released,
    /// leave the clock, the blink's phase and its fade as they were without
    /// any.
    #[test]
    fn keys_leave_the_blink_alone_where_the_theme_says_so() -> Result<(), &'static str> {
        let blink = blink(None);
        let start = Instant::now();
        let mut typed = Typed::default();
        for ms in (0..4_000).step_by(330) {
            let now = start + Duration::from_millis(ms);
            for pressed in [true, false] {
                let clock = blink.key(start, &mut typed, UNAFFECTED, &key(pressed)?, now);
                assert_eq!(clock, start, "at {ms}, pressed {pressed}");
            }
            for later in [0, 100, 200, 300] {
                let now = now + Duration::from_millis(later);
                let quiet = Typed::default();
                assert_eq!(
                    blink.opacity_at(start, typed, now).to_bits(),
                    blink.opacity_at(start, quiet, now).to_bits(),
                    "{later} after the key at {ms}"
                );
            }
        }
        assert!(!Typed::restarts_at_press(UNAFFECTED));
        Ok(())
    }

    /// A key puts off the end of the blink it leaves alone: at 5 s, of a
    /// time-out of 10, it blinks on until 15 from where it was; and a key
    /// after that end starts it again, shown, a release not.
    #[test]
    fn keys_put_off_the_end_of_a_blink_they_leave_alone() -> Result<(), &'static str> {
        let blink = blink(Some(10_000));
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        let mut typed = Typed::default();
        // 11 500 falls 100 into a hidden half.
        assert!(blink.shown_at(start, typed, at(11_500)), "ended");
        let clock = blink.key(start, &mut typed, UNAFFECTED, &key(true)?, at(5_000));
        assert_eq!(clock, start);
        assert!(!blink.shown_at(start, typed, at(11_500)), "put off");
        assert!(blink.next_change_at(start, typed, at(11_500)).is_some());
        assert!(blink.shown_at(start, typed, at(16_300)), "ended at 15 s");
        assert_eq!(blink.next_change_at(start, typed, at(16_300)), None);

        let released = blink.key(start, &mut typed, UNAFFECTED, &key(false)?, at(16_300));
        assert_eq!(released, start);
        let again = blink.key(start, &mut typed, UNAFFECTED, &key(true)?, at(16_300));
        assert_eq!(again, at(16_300), "started again");
        assert!(blink.shown_at(again, typed, at(16_400)));
        assert!(!blink.shown_at(again, typed, at(17_000)), "it blinks");
        Ok(())
    }
}
