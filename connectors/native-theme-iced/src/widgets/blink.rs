//! The caret's blink as the theme states it (`caret.blink_on_ms`,
//! `blink_off_ms`, `blink_timeout_ms`), on a clock of its own that starts
//! at the last change of text or cursor.

use iced_core::time::Duration;
use native_theme::CaretSpec;

/// How long iced shows its caret in a blink and hides it, 500 ms each
/// (iced_widget 0.14.2 `src/text_input.rs`, `CURSOR_BLINK_INTERVAL_MILLIS`;
/// `src/text_editor.rs`, `Focus::CURSOR_BLINK_INTERVAL_MILLIS`): the phase
/// a theme leaves unstated.
const ICED_PHASE_MS: u32 = 500;

/// The caret's blink: shown `on` ms, hidden `off` ms, from the last change
/// of text or cursor; steady where `off` is 0, and shown for good once
/// `timeout` ms have passed with no change, as GTK keeps its caret
/// (`gtk/gtktext.c`, `blink_cb`, at GTK 4.24.1: past the time-out the
/// cursor's alpha is set to 1 and the blink stops).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Blink {
    on: u32,
    off: u32,
    timeout: Option<u32>,
}

impl Blink {
    /// The blink `caret` states; a phase it leaves unstated is iced's own,
    /// 500 ms.
    pub(crate) fn of(caret: &CaretSpec) -> Self {
        Self {
            on: caret.blink_on_ms.unwrap_or(ICED_PHASE_MS),
            off: caret.blink_off_ms.unwrap_or(ICED_PHASE_MS),
            timeout: caret.blink_timeout_ms,
        }
    }

    /// Whether the caret shows `since` the last change of text or cursor.
    pub(crate) fn shown(self, since: Duration) -> bool {
        match self.cycle(since) {
            None => true,
            Some((phase, _)) => phase < u128::from(self.on),
        }
    }

    /// How long after `since` the caret next shows or hides; `None` where
    /// it never changes again (a steady caret, or one past its time-out).
    pub(crate) fn next_change(self, since: Duration) -> Option<Duration> {
        let (phase, cycle) = self.cycle(since)?;
        let on = u128::from(self.on);
        let to_edge = if phase < on {
            on.saturating_sub(phase)
        } else {
            cycle.saturating_sub(phase)
        };
        let to_timeout = self.timeout.map(|timeout| {
            u128::from(timeout)
                .saturating_sub(since.as_millis())
                .saturating_add(1)
        });
        let ms = to_timeout.map_or(to_edge, |t| t.min(to_edge));
        Some(Duration::from_millis(u64::try_from(ms).unwrap_or(u64::MAX)))
    }

    /// Where `since` falls in the blink: the phase, in ms from the start of
    /// its cycle, and the cycle's length; `None` where the caret is steady
    /// or past its time-out.
    fn cycle(self, since: Duration) -> Option<(u128, u128)> {
        let ms = since.as_millis();
        if self.off == 0 || self.timeout.is_some_and(|t| ms > u128::from(t)) {
            return None;
        }
        let cycle = u128::from(self.on).saturating_add(u128::from(self.off));
        Some((ms.checked_rem(cycle)?, cycle))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn blink(on: Option<u32>, off: Option<u32>, timeout: Option<u32>) -> Blink {
        let mut caret = CaretSpec::default();
        caret.blink_on_ms = on;
        caret.blink_off_ms = off;
        caret.blink_timeout_ms = timeout;
        Blink::of(&caret)
    }

    fn ms(ms: u64) -> Duration {
        Duration::from_millis(ms)
    }

    /// The clock at KDE's 500/500, at an uneven 300/700, steady (`off` 0),
    /// with a time-out, and with no phase stated (iced's 500/500).
    #[test]
    fn phases() {
        let kde = blink(Some(500), Some(500), None);
        for (t, shown) in [
            (0, true),
            (499, true),
            (500, false),
            (999, false),
            (1000, true),
        ] {
            assert_eq!(kde.shown(ms(t)), shown, "500/500 at {t}");
        }
        assert_eq!(kde.next_change(ms(0)), Some(ms(500)));
        assert_eq!(kde.next_change(ms(750)), Some(ms(250)));
        assert!(kde.shown(ms(3_600_250)), "no time-out: still blinking");
        assert!(!kde.shown(ms(3_600_750)));

        let uneven = blink(Some(300), Some(700), None);
        for (t, shown) in [
            (0, true),
            (299, true),
            (300, false),
            (999, false),
            (1000, true),
        ] {
            assert_eq!(uneven.shown(ms(t)), shown, "300/700 at {t}");
        }
        assert_eq!(uneven.next_change(ms(100)), Some(ms(200)));
        assert_eq!(uneven.next_change(ms(300)), Some(ms(700)));

        let steady = blink(Some(500), Some(0), None);
        for t in [0, 250, 500, 750, 10_000] {
            assert!(steady.shown(ms(t)), "steady at {t}");
        }
        assert_eq!(steady.next_change(ms(250)), None);

        let timeout = blink(Some(600), Some(600), Some(10_000));
        assert!(
            !timeout.shown(ms(9_000)),
            "still blinking before the time-out"
        );
        assert_eq!(timeout.next_change(ms(9_800)), Some(ms(201)));
        for t in [10_001, 10_500, 60_000] {
            assert!(
                timeout.shown(ms(t)),
                "shown for good past the time-out, at {t}"
            );
            assert_eq!(timeout.next_change(ms(t)), None);
        }

        assert_eq!(blink(None, None, None), kde);
    }
}
