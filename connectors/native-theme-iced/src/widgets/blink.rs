//! The caret's blink as the theme states it (`caret.blink_on_ms`,
//! `blink_off_ms`, `blink_timeout_ms`), on a clock of its own that starts
//! at the last change of text or cursor, its fade at each edge
//! (`caret.fade_ms`, [`fade`]), and what typing does to it
//! (`input.caret_typing`, `text_area.caret_typing`).

use iced_core::keyboard;
use iced_core::time::{Duration, Instant};
use native_theme::{CaretSpec, CaretTyping};

mod fade;
mod keys;

pub(crate) use keys::places_the_caret;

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
    /// How long each edge of the blink fades, in ms, within `on` and `off`;
    /// 0 where the caret goes and comes at once.
    fade: u32,
}

impl Blink {
    /// The blink `caret` states; a phase it leaves unstated is iced's own,
    /// 500 ms, and its fade is read only where it states both.
    pub(crate) fn of(caret: &CaretSpec) -> Self {
        let stated = caret.blink_on_ms.and(caret.blink_off_ms).is_some();
        Self {
            on: caret.blink_on_ms.unwrap_or(ICED_PHASE_MS),
            off: caret.blink_off_ms.unwrap_or(ICED_PHASE_MS),
            timeout: caret.blink_timeout_ms,
            fade: caret.fade_ms.filter(|_| stated).unwrap_or_default(),
        }
    }

    /// Whether the caret shows `since` the last change of text or cursor.
    #[cfg(test)]
    fn shown(self, since: Duration) -> bool {
        self.shown_quiet(since, since)
    }

    /// Whether the caret shows `since` its clock's start, the time-out
    /// counted over `quiet`.
    fn shown_quiet(self, since: Duration, quiet: Duration) -> bool {
        match self.cycle(since, quiet) {
            None => true,
            Some((phase, _)) => phase < u128::from(self.on),
        }
    }

    /// Whether the caret shows `since` its clock's start, where a key's
    /// press `pressed` ago showed it and left the clock running
    /// ([`CaretTyping::ShownAtPress`]): shown at the press, it turns at each
    /// edge of the blink after it, as Qt's `QTextEdit` turns its caret at
    /// each tick of its blink (kde-more.md K807: the first hide 63 to 440 ms
    /// after a press, the hides then every 1000 ms as before, at 500 ms on
    /// and off). At other phases than equal ones, where an odd count of
    /// edges since the press swaps the two, not measured.
    fn shown_after_press(self, since: Duration, pressed: Duration) -> bool {
        let Some((_, cycle)) = self.cycle(since, pressed) else {
            return true;
        };
        let on = u128::from(self.on);
        // The edges of the blink in its first `ms` ms: two a cycle, and the
        // hide's where `ms` ends past the shown part of one.
        let edges = |ms: u128| -> Option<u128> {
            let whole = ms.checked_div(cycle)?.saturating_mul(2);
            Some(whole.saturating_add(u128::from(ms.checked_rem(cycle)? >= on)))
        };
        let ms = since.as_millis();
        let at_press = ms.saturating_sub(pressed.as_millis());
        match (edges(ms), edges(at_press)) {
            (Some(now), Some(then)) => now.saturating_sub(then).is_multiple_of(2),
            _ => true,
        }
    }

    /// Whether the caret shows at `now`, its clock started at `started` and
    /// typed in since as `typed` holds.
    pub(crate) fn shown_at(self, started: Instant, typed: Typed, now: Instant) -> bool {
        let since = self.since(started, typed, now);
        match typed.pressed.filter(|at| *at >= started) {
            None => self.shown_quiet(since, typed.quiet(started, now)),
            Some(at) => self.shown_after_press(since, now.saturating_duration_since(at)),
        }
    }

    /// How long after `now` the caret next shows, hides or starts to fade,
    /// 0 while it fades, its clock started at `started` and typed in since
    /// as `typed` holds; `None` where it never changes again by itself (a
    /// steady caret, or one past its time-out).
    fn next_change_at(self, started: Instant, typed: Typed, now: Instant) -> Option<Duration> {
        let left = self
            .wait(typed)
            .saturating_sub(now.saturating_duration_since(started));
        let since = self.since(started, typed, now);
        self.next_change_quiet(since, typed.quiet(started, now), left)
    }

    /// How long its blink ran at `now`, its clock started at `started` and
    /// typed in since as `typed` holds ([`Blink::wait`]).
    fn since(self, started: Instant, typed: Typed, now: Instant) -> Duration {
        now.saturating_duration_since(started)
            .saturating_sub(self.wait(typed))
    }

    /// How long after `since` the caret next shows or hides; `None` where
    /// it never changes again (a steady caret, or one past its time-out).
    #[cfg(test)]
    fn next_change(self, since: Duration) -> Option<Duration> {
        self.next_change_quiet(since, since, Duration::ZERO)
    }

    /// How long after `since` the caret next shows, hides or starts to fade,
    /// 0 while it fades, the blink beginning only after `wait`, the time-out
    /// counted `quiet` back from `since`'s end; `None` where it never
    /// changes again.
    fn next_change_quiet(
        self,
        since: Duration,
        quiet: Duration,
        wait: Duration,
    ) -> Option<Duration> {
        let (left, fade) = self.to_edge(since, quiet)?;
        let to_edge = left.saturating_sub(fade).saturating_add(wait.as_millis());
        let to_timeout = self.timeout.map(|timeout| {
            u128::from(timeout)
                .saturating_sub(quiet.as_millis())
                .saturating_add(1)
        });
        let ms = to_timeout.map_or(to_edge, |t| t.min(to_edge));
        Some(Duration::from_millis(u64::try_from(ms).unwrap_or(u64::MAX)))
    }

    /// Where `since` falls in the blink: the phase, in ms from the start of
    /// its cycle, and the cycle's length; `None` where the caret is steady
    /// or past its time-out, `quiet` after the last change.
    fn cycle(self, since: Duration, quiet: Duration) -> Option<(u128, u128)> {
        let ms = since.as_millis();
        if self.off == 0
            || self
                .timeout
                .is_some_and(|t| quiet.as_millis() > u128::from(t))
        {
            return None;
        }
        let cycle = u128::from(self.on).saturating_add(u128::from(self.off));
        Some((ms.checked_rem(cycle)?, cycle))
    }
}

/// What typing did to a field's caret since its clock started, as the
/// theme's `caret_typing` states it; nothing where it is `None`, iced's own:
/// its field and its editor restart the blink at each change of text or
/// cursor alone (iced_widget 0.14.2 `src/text_input.rs` and
/// `src/text_editor.rs`, `Focus::updated_at`), which this clock already
/// does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Typed {
    /// The last key's press that showed the caret and left its clock
    /// running ([`CaretTyping::ShownAtPress`]).
    pressed: Option<Instant>,
    /// The last press of the pointer that left the blink as it was
    /// ([`Typed::keeps_at_a_click`]), for the time-out alone.
    kept: Option<Instant>,
    /// Whether the clock was started by a key that holds the caret shown a
    /// whole cycle less one fade ([`CaretTyping::RestartsAtPress`],
    /// [`Blink::wait`]).
    late: bool,
}

/// Whether `key` is a modifier: one of the modifier keys of iced's keys,
/// the W3C's (iced_core 0.14.0 `src/keyboard/key.rs`, `Named`, its first
/// group, from `Alt` to `Super`). K955 measured the left Shift alone; that
/// the others, Caps Lock, Num Lock, Scroll Lock and Fn among them, keep the
/// blink's phase as it does is not measured.
fn is_modifier(key: &keyboard::Key) -> bool {
    use keyboard::key::Named;
    matches!(
        key,
        keyboard::Key::Named(
            Named::Alt
                | Named::AltGraph
                | Named::CapsLock
                | Named::Control
                | Named::Fn
                | Named::FnLock
                | Named::NumLock
                | Named::ScrollLock
                | Named::Shift
                | Named::Symbol
                | Named::SymbolLock
                | Named::Meta
                | Named::Hyper
                | Named::Super
        )
    )
}

impl Typed {
    /// Takes in `event`, a key the focused field received at `now`, under
    /// `typing`; whether the clock starts again now. Under
    /// [`CaretTyping::SolidUntilRelease`], at each key's press, each repeat
    /// a press too, and at each release, so that a key held blinks from its
    /// press until it repeats and the caret stays shown while it repeats or
    /// keys come; a modifier's press leaves the clock alone, its release
    /// starting it again (kde-more.md K806: no hide between presses 150 ms
    /// apart, the first hide 479 to 652 ms after the release; K954: the
    /// first hide 490 to 623 ms after a held key's press, none after its
    /// first repeat; K955: Shift's press keeps the phase). Under
    /// [`CaretTyping::RestartsAtPress`] at each key's press, under
    /// [`CaretTyping::Unaffected`] at an arrow's, the blink beginning
    /// [late](Typed::late) after it (gnome-rows.md GN-86.7); a modifier's,
    /// which no row measured there, starts nothing. What a letter does to a
    /// blink that has ended, [`Blink::key`] adds.
    fn key(&mut self, typing: Option<CaretTyping>, event: &keyboard::Event, now: Instant) -> bool {
        match (typing, event) {
            (Some(CaretTyping::SolidUntilRelease), keyboard::Event::KeyPressed { key, .. }) => {
                !is_modifier(key)
            }
            (Some(CaretTyping::SolidUntilRelease), keyboard::Event::KeyReleased { .. }) => true,
            (Some(CaretTyping::ShownAtPress), keyboard::Event::KeyPressed { .. }) => {
                self.pressed = Some(now);
                false
            }
            (
                Some(CaretTyping::Unaffected | CaretTyping::RestartsAtPress),
                keyboard::Event::KeyPressed { key, .. },
            ) => {
                let all = typing == Some(CaretTyping::RestartsAtPress) && !is_modifier(key);
                let restarts = all || keys::is_arrow(key);
                if restarts {
                    *self = Self {
                        late: true,
                        ..Self::default()
                    };
                }
                restarts
            }
            _ => false,
        }
    }

    /// Whether the change a key's press made restarts the clock under
    /// `typing`: not under [`CaretTyping::ShownAtPress`], whose blink keeps
    /// its own phase while keys come (K807), nor under
    /// [`CaretTyping::Unaffected`] and [`CaretTyping::RestartsAtPress`],
    /// where the key itself does or does not ([`Typed::key`]).
    pub(crate) fn restarts_at_press(typing: Option<CaretTyping>) -> bool {
        !matches!(
            typing,
            Some(
                CaretTyping::ShownAtPress | CaretTyping::Unaffected | CaretTyping::RestartsAtPress
            )
        )
    }

    /// Whether the blink goes on in its phase through a press of the pointer
    /// that places the caret under `typing`, as GTK's does
    /// ([`Blink::click`]).
    pub(crate) fn keeps_at_a_click(typing: Option<CaretTyping>) -> bool {
        matches!(
            typing,
            Some(CaretTyping::Unaffected | CaretTyping::RestartsAtPress)
        )
    }

    /// How long at `now` nothing has changed the caret, for its time-out:
    /// from the later of its clock's start, `started`, and the last press
    /// that left it running and put its end off.
    fn quiet(self, started: Instant, now: Instant) -> Duration {
        let last = [self.pressed, self.kept]
            .into_iter()
            .flatten()
            .fold(started, Instant::max);
        now.saturating_duration_since(last)
    }

    /// Forgets the typing: the field lost the focus, or its clock starts
    /// again.
    pub(crate) fn clear(&mut self) {
        *self = Self::default();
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

    fn press() -> keyboard::Event {
        keyboard::Event::KeyPressed {
            key: keyboard::Key::Character("d".into()),
            modified_key: keyboard::Key::Character("d".into()),
            physical_key: keyboard::key::Physical::Code(keyboard::key::Code::KeyD),
            location: keyboard::Location::Standard,
            modifiers: keyboard::Modifiers::empty(),
            text: Some("d".into()),
            repeat: false,
        }
    }

    fn release() -> keyboard::Event {
        keyboard::Event::KeyReleased {
            key: keyboard::Key::Character("d".into()),
            modified_key: keyboard::Key::Character("d".into()),
            physical_key: keyboard::key::Physical::Code(keyboard::key::Code::KeyD),
            location: keyboard::Location::Standard,
            modifiers: keyboard::Modifiers::empty(),
        }
    }

    /// `ShownAtPress` at KDE's 500/500 (K807): a press at 600 ms, in the
    /// hidden half, shows the caret, the clock's edge at 1000 hides it and
    /// the one at 1500 shows it, the hides 1000 ms apart as before; the
    /// press restarts nothing, and the clock's next change stays its edge.
    #[test]
    fn a_press_shows_the_caret_and_the_blink_keeps_its_phase() {
        let kde = blink(Some(500), Some(500), None);
        let start = Instant::now();
        let at = |t: u64| start + ms(t);
        let mut typed = Typed::default();
        assert!(!kde.shown_at(start, typed, at(600)), "hidden before it");
        let restart = typed.key(Some(CaretTyping::ShownAtPress), &press(), at(600));
        assert!(!restart, "the press restarts nothing");
        for (t, shown) in [
            (600, true),
            (999, true),
            (1000, false),
            (1499, false),
            (1500, true),
            (2000, false),
        ] {
            assert_eq!(kde.shown_at(start, typed, at(t)), shown, "at {t}");
        }
        assert_eq!(kde.next_change_at(start, typed, at(600)), Some(ms(400)));
        assert!(!Typed::restarts_at_press(Some(CaretTyping::ShownAtPress)));

        let mut typed = Typed::default();
        let _ = typed.key(Some(CaretTyping::ShownAtPress), &press(), at(200));
        for (t, shown) in [(200, true), (499, true), (500, false), (1000, true)] {
            assert_eq!(
                kde.shown_at(start, typed, at(t)),
                shown,
                "a press in the shown half, at {t}"
            );
        }
        let _ = typed.key(Some(CaretTyping::ShownAtPress), &release(), at(300));
        assert!(
            !kde.shown_at(start, typed, at(700)),
            "a release does nothing"
        );
    }

    fn repeat() -> keyboard::Event {
        match press() {
            keyboard::Event::KeyPressed {
                key,
                modified_key,
                physical_key,
                location,
                modifiers,
                text,
                ..
            } => keyboard::Event::KeyPressed {
                key,
                modified_key,
                physical_key,
                location,
                modifiers,
                text,
                repeat: true,
            },
            other => other,
        }
    }

    fn shift(pressed: bool) -> keyboard::Event {
        let key = keyboard::Key::Named(keyboard::key::Named::Shift);
        let physical_key = keyboard::key::Physical::Code(keyboard::key::Code::ShiftLeft);
        if pressed {
            keyboard::Event::KeyPressed {
                modified_key: key.clone(),
                key,
                physical_key,
                location: keyboard::Location::Left,
                modifiers: keyboard::Modifiers::SHIFT,
                text: None,
                repeat: false,
            }
        } else {
            keyboard::Event::KeyReleased {
                modified_key: key.clone(),
                key,
                physical_key,
                location: keyboard::Location::Left,
                modifiers: keyboard::Modifiers::empty(),
            }
        }
    }

    /// `SolidUntilRelease` (K806, K954, K955): every key's press, a repeat
    /// too, and every release start the clock again, so that a key held
    /// blinks from its press until it repeats; a modifier's press does not,
    /// its release does.
    #[test]
    fn a_held_key_blinks_until_it_repeats() {
        let solid = Some(CaretTyping::SolidUntilRelease);
        let mut typed = Typed::default();
        let now = Instant::now();
        assert!(typed.key(solid, &press(), now), "a press restarts");
        assert!(typed.key(solid, &repeat(), now), "a repeat restarts");
        assert!(typed.key(solid, &release(), now), "a release restarts");
        assert!(typed.key(solid, &release(), now), "every release");
        assert!(
            !typed.key(solid, &shift(true), now),
            "Shift keeps the phase"
        );
        assert!(typed.key(solid, &shift(false), now), "its release restarts");
        assert_eq!(typed, Typed::default(), "no state of its own");
        assert!(Typed::restarts_at_press(solid));

        // A key held from 0 on KDE's 500/500, its first repeat at 660 ms
        // (K954's auto-repeat delay), then every 40: the caret hides at 500,
        // the clock started at the press, and shows from the first repeat on.
        let kde = blink(Some(500), Some(500), None);
        let start = Instant::now();
        let at = |t: u64| start + ms(t);
        assert!(kde.shown_at(start, typed, at(499)));
        assert!(!kde.shown_at(start, typed, at(500)), "the first hide");
        let mut started = start;
        for t in (660..1200).step_by(40) {
            if typed.key(solid, &repeat(), at(t)) {
                started = at(t);
            }
            assert!(
                kde.shown_at(started, typed, at(t + 39)),
                "repeating, at {t}"
            );
        }
    }

    /// Typing under no stated `caret_typing`, iced's own: no key holds or
    /// shows the caret, the clock alone does.
    #[test]
    fn no_typing_stated_leaves_the_clock_alone() {
        let kde = blink(Some(500), Some(500), None);
        let start = Instant::now();
        let mut typed = Typed::default();
        assert!(!typed.key(None, &press(), start + ms(600)));
        assert_eq!(typed, Typed::default());
        assert!(!kde.shown_at(start, typed, start + ms(700)));
        assert!(Typed::restarts_at_press(None));
    }

    /// A time-out under `ShownAtPress` counts from the last press: shown
    /// for good 1000 ms after it, still blinking 1000 ms after the clock's
    /// start.
    #[test]
    fn the_time_out_counts_from_the_last_press() {
        let timeout = blink(Some(500), Some(500), Some(1000));
        let start = Instant::now();
        let mut typed = Typed::default();
        let _ = typed.key(Some(CaretTyping::ShownAtPress), &press(), start + ms(800));
        assert!(
            !timeout.shown_at(start, typed, start + ms(1200)),
            "blinking at 1200"
        );
        assert!(
            timeout.shown_at(start, typed, start + ms(1801)),
            "past it at 1801"
        );
        assert_eq!(timeout.next_change_at(start, typed, start + ms(1801)), None);
    }
}
