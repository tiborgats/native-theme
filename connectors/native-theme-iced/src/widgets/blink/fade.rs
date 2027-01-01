//! The fade of the caret at each edge of its blink, as the theme states it
//! (`caret.fade_ms`): out over the last of the time it shows, in over the
//! last of the time it hides, linearly.

use iced_core::Shell;
use iced_core::time::{Duration, Instant};

use super::{Blink, Typed};

impl Blink {
    /// The caret's opacity at `now`, its clock started at `started` and
    /// typed in since as `typed` holds: 1 shown and 0 hidden
    /// ([`Blink::shown_at`]), and while the blink fades towards its next
    /// edge how far it is from it.
    pub(crate) fn opacity_at(self, started: Instant, typed: Typed, now: Instant) -> f32 {
        let shown = self.shown_at(started, typed, now);
        let end = if shown { 1.0 } else { 0.0 };
        let since = now.saturating_duration_since(started);
        let Some((left, fade)) = self.to_edge(since, typed.quiet(started, now)) else {
            return end;
        };
        if left >= fade {
            return end;
        }
        let share = left as f32 / fade as f32;
        if shown { share } else { 1.0 - share }
    }

    /// How many ms of the blink's part are left where `since` falls in it,
    /// and over how many of its last ones it fades: the whole part where it
    /// is shorter than the fade. `None` as [`Blink::cycle`]'s.
    pub(super) fn to_edge(self, since: Duration, quiet: Duration) -> Option<(u128, u128)> {
        let (phase, cycle) = self.cycle(since, quiet)?;
        let on = u128::from(self.on);
        let (end, part) = if phase < on {
            (on, on)
        } else {
            (cycle, u128::from(self.off))
        };
        Some((end.saturating_sub(phase), u128::from(self.fade).min(part)))
    }

    /// Asks `shell` for the frame at which the caret next changes after
    /// `now` ([`Blink::next_change_at`]): the next one while it fades; none
    /// where it changes no more.
    pub(crate) fn ask_redraw<Message>(
        self,
        started: Instant,
        typed: Typed,
        now: Instant,
        shell: &mut Shell<'_, Message>,
    ) {
        match self.next_change_at(started, typed, now) {
            None => {}
            Some(next) if next.is_zero() => shell.request_redraw(),
            Some(next) => {
                if let Some(at) = now.checked_add(next) {
                    shell.request_redraw_at(at);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use iced_core::window::RedrawRequest;
    use native_theme::{CaretSpec, CaretTyping};

    use super::*;

    /// The blink of `on`, `off`, `fade` and `timeout` ms.
    fn blink(on: Option<u32>, off: Option<u32>, fade: Option<u32>, timeout: Option<u32>) -> Blink {
        let mut caret = CaretSpec::default();
        caret.blink_on_ms = on;
        caret.blink_off_ms = off;
        caret.fade_ms = fade;
        caret.blink_timeout_ms = timeout;
        Blink::of(&caret)
    }

    /// The opacity of `blink`'s caret `t` ms after its clock's start, with
    /// nothing typed.
    fn opacity(blink: Blink, t: u64) -> f32 {
        let start = Instant::now();
        blink.opacity_at(start, Typed::default(), start + Duration::from_millis(t))
    }

    fn assert_opacities(blink: Blink, wants: &[(u64, f32)]) {
        for &(t, want) in wants {
            let got = opacity(blink, t);
            assert!((got - want).abs() < 1e-5, "at {t}: {got}, expected {want}");
        }
    }

    /// GNOME's 600 on, 600 off and 300 of fade (GN-33, GN-74): whole until
    /// 300, half at 450, gone at 600; still gone at 900, half at 1050, whole
    /// at 1200. Without the fade it would be whole at 450 and gone at 1050.
    #[test]
    fn the_caret_fades_within_the_blinks_times() {
        let gnome = blink(Some(600), Some(600), Some(300), Some(10_000));
        assert_opacities(
            gnome,
            &[
                (0, 1.0),
                (300, 1.0),
                (375, 0.75),
                (450, 0.5),
                (600, 0.0),
                (899, 0.0),
                (900, 0.0),
                (975, 0.25),
                (1050, 0.5),
                (1200, 1.0),
                (1650, 0.5),
            ],
        );
    }

    /// Past the time-out the caret is whole for good, in the hidden part of
    /// a cycle too, and asks for no frame.
    #[test]
    fn a_fading_caret_is_whole_past_the_time_out() {
        let gnome = blink(Some(600), Some(600), Some(300), Some(10_000));
        assert_opacities(gnome, &[(10_001, 1.0), (10_300, 1.0), (60_650, 1.0)]);
        let past = Duration::from_millis(10_001);
        assert_eq!(gnome.next_change_quiet(past, past), None);
    }

    /// Between the fades the next frame is where the next one sets off,
    /// while the caret fades it is the next one at once, and the time-out
    /// counts as before.
    #[test]
    fn a_fade_asks_for_each_frame() {
        let gnome = blink(Some(600), Some(600), Some(300), Some(10_000));
        let start = Instant::now();
        let at = |t: u64| start + Duration::from_millis(t);
        for (t, want) in [
            (0, RedrawRequest::At(at(300))),
            (260, RedrawRequest::At(at(300))),
            (300, RedrawRequest::NextFrame),
            (450, RedrawRequest::NextFrame),
            (599, RedrawRequest::NextFrame),
            (600, RedrawRequest::At(at(900))),
            (900, RedrawRequest::NextFrame),
            (1200, RedrawRequest::At(at(1500))),
            (10_001, RedrawRequest::Wait),
        ] {
            let mut messages: Vec<()> = Vec::new();
            let mut shell = Shell::new(&mut messages);
            gnome.ask_redraw(start, Typed::default(), at(t), &mut shell);
            assert_eq!(shell.redraw_request(), want, "at {t}");
        }
    }

    /// A key under `CaretTyping::Unaffected` (GN-34, GN-74) leaves the clock
    /// and the fades as they were: pressed while the caret fades, hides or
    /// fades in, it is neither shown nor started again. Under `ShownAtPress`
    /// the press at 700 would show it.
    #[test]
    fn an_unaffected_caret_fades_on_through_the_keys() {
        use iced_core::keyboard;
        let gnome = blink(Some(600), Some(600), Some(300), Some(10_000));
        let typing = Some(CaretTyping::Unaffected);
        let start = Instant::now();
        let mut typed = Typed::default();
        for (t, want) in [(450, 0.5), (700, 0.0), (1050, 0.5), (1250, 1.0)] {
            let now = start + Duration::from_millis(t);
            let key = keyboard::Key::Character("d".into());
            let press = keyboard::Event::KeyPressed {
                key: key.clone(),
                modified_key: key,
                physical_key: keyboard::key::Physical::Code(keyboard::key::Code::KeyD),
                location: keyboard::Location::Standard,
                modifiers: keyboard::Modifiers::empty(),
                text: Some("d".into()),
                repeat: false,
            };
            assert!(!typed.key(typing, &press, now), "at {t}: no restart");
            let got = gnome.opacity_at(start, typed, now);
            assert!((got - want).abs() < 1e-5, "at {t}: {got}, expected {want}");
        }
        assert!(!Typed::restarts_at_press(typing));
    }

    /// A time shorter than the fade fades as a whole: 200 on with 300 of
    /// fade is half at 100.
    #[test]
    fn a_time_shorter_than_the_fade_fades_as_a_whole() {
        let short = blink(Some(200), Some(800), Some(300), None);
        assert_opacities(
            short,
            &[(0, 1.0), (100, 0.5), (200, 0.0), (700, 0.0), (850, 0.5)],
        );
    }

    /// No fade stated, one of 0, and one stated where a time of the blink is
    /// not: the caret goes and comes at once, and the next frame is the
    /// edge, as where the model had no fade.
    #[test]
    fn no_fade_goes_and_comes_at_once() {
        for blink in [
            blink(Some(500), Some(500), None, None),
            blink(Some(500), Some(500), Some(0), None),
            blink(None, Some(500), Some(300), None),
            blink(Some(500), None, Some(300), None),
        ] {
            assert_opacities(
                blink,
                &[(0, 1.0), (499, 1.0), (500, 0.0), (999, 0.0), (1000, 1.0)],
            );
            let since = Duration::from_millis(400);
            assert_eq!(
                blink.next_change_quiet(since, since),
                Some(Duration::from_millis(100))
            );
        }
        let steady = blink(Some(500), Some(0), Some(300), None);
        assert_opacities(steady, &[(0, 1.0), (450, 1.0), (700, 1.0)]);
    }
}
