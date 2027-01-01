//! Alt held, as the line under a label's mnemonic shows it
//! (`typography.mnemonic_underline` `WhileAltHeld`): from
//! `typography.mnemonic_delay_ms` after Alt went down, at once where the
//! theme states none, until it goes up. The keys do not wait for it.

use iced_core::time::{Duration, Instant};
use iced_core::{Event, Shell, keyboard, window};
use native_theme::{MnemonicUnderline, ResolvedTheme};

/// How long Alt is held under `r` before the lines show; `None` where they
/// show at once or Alt shows none.
pub(crate) fn alt_delay(r: &ResolvedTheme) -> Option<Duration> {
    let typography = &r.typography;
    typography
        .mnemonic_delay_ms
        .filter(|_| typography.mnemonic_underline == Some(MnemonicUnderline::WhileAltHeld))
        .map(|ms| Duration::from_millis(u64::from(ms)))
}

/// Whether Alt is held, as a label or a menu last heard it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct AltHeld {
    /// When Alt went down; `None` while it is up.
    since: Option<Instant>,
    counts: bool,
}

impl AltHeld {
    /// Whether Alt counts as held: down, and for the theme's delay.
    pub(crate) fn counts(self) -> bool {
        self.counts
    }

    /// Takes in `event`, which a widget hands each event it sees, the line
    /// showing `delay` after Alt went down ([`alt_delay`]): a frame is asked
    /// for at the moment it does.
    pub(crate) fn see<Message>(
        &mut self,
        event: &Event,
        delay: Option<Duration>,
        shell: &mut Shell<'_, Message>,
    ) {
        let now = match event {
            Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) => {
                if !modifiers.alt() {
                    *self = Self::default();
                    return;
                }
                Instant::now()
            }
            Event::Window(window::Event::RedrawRequested(now)) if self.since.is_some() => *now,
            _ => return,
        };
        let since = *self.since.get_or_insert(now);
        if self.counts {
            return;
        }
        match delay.and_then(|delay| since.checked_add(delay)) {
            Some(due) if now < due => shell.request_redraw_at(due),
            _ => self.counts = true,
        }
    }
}

#[cfg(test)]
mod tests {
    use iced_core::keyboard::Modifiers;
    use iced_core::window::RedrawRequest;

    use super::*;

    fn modifiers(modifiers: Modifiers) -> Event {
        Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers))
    }

    fn frame(now: Instant) -> Event {
        Event::Window(window::Event::RedrawRequested(now))
    }

    /// The frame `alt` asks for at `event`, the delay `ms`.
    fn asked(alt: &mut AltHeld, event: &Event, ms: Option<u64>) -> RedrawRequest {
        let mut messages: Vec<()> = Vec::new();
        let mut shell = Shell::new(&mut messages);
        alt.see(event, ms.map(Duration::from_millis), &mut shell);
        shell.redraw_request()
    }

    /// Alt counts `delay` after it went down, the frame asked for then, a
    /// second modifier and the frames between not starting the time again;
    /// without the time kept it would count at once or never.
    #[test]
    fn alt_counts_as_held_after_the_delay() -> Result<(), String> {
        let mut alt = AltHeld::default();
        let before = Instant::now();
        let asked_at = asked(&mut alt, &modifiers(Modifiers::ALT), Some(300));
        let after = Instant::now();
        let RedrawRequest::At(at) = asked_at else {
            return Err(format!("{asked_at:?}"));
        };
        let delay = Duration::from_millis(300);
        assert!(before + delay <= at && at <= after + delay);
        assert!(!alt.counts());
        let shifted = modifiers(Modifiers::ALT | Modifiers::SHIFT);
        assert_eq!(asked(&mut alt, &shifted, Some(300)), RedrawRequest::At(at));
        let early = frame(at - Duration::from_millis(1));
        assert_eq!(asked(&mut alt, &early, Some(300)), RedrawRequest::At(at));
        assert!(!alt.counts(), "before its time");
        assert_eq!(asked(&mut alt, &frame(at), Some(300)), RedrawRequest::Wait);
        assert!(alt.counts(), "at its time");
        let _ = asked(&mut alt, &modifiers(Modifiers::empty()), Some(300));
        assert!(!alt.counts(), "gone at the release");
        Ok(())
    }

    /// A tap shows nothing, at any frame after it (GN-35); with the time
    /// left running after the release it would.
    #[test]
    fn a_tap_never_counts() {
        let mut alt = AltHeld::default();
        let _ = asked(&mut alt, &modifiers(Modifiers::ALT), Some(300));
        let _ = asked(&mut alt, &modifiers(Modifiers::empty()), Some(300));
        let late = frame(Instant::now() + Duration::from_secs(60));
        assert_eq!(asked(&mut alt, &late, Some(300)), RedrawRequest::Wait);
        assert!(!alt.counts());
    }

    /// With no delay Alt counts at its press and no frame is asked for at a
    /// time, as kde-breeze's (K593).
    #[test]
    fn without_a_delay_alt_counts_at_once() {
        let mut alt = AltHeld::default();
        let held = modifiers(Modifiers::ALT);
        assert_eq!(asked(&mut alt, &held, None), RedrawRequest::Wait);
        assert!(alt.counts());
    }
}
