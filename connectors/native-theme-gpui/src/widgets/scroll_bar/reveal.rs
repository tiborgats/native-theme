//! What shows a bar that hides while its view rests (`scrollbar.reveal`).

use std::time::{Duration, Instant};

use gpui::{Hitbox, Window};
use gpui_base::ScrollbarMode;
use native_theme::{ResolvedTheme, ScrollbarReveal};

use super::Memory;
use crate::widgets::frame::Motion;

/// Where a move of the pointer shows the bar, as a scroll always does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Place {
    /// Nowhere.
    None,
    /// On the bar's own strip.
    Bar,
    /// Anywhere in the view.
    View,
}

/// What the theme states of a bar that hides: where the pointer shows it
/// and how long after the last of what shows it it hides
/// (`timings.scrollbar_auto_hide_ms`), gpui-base's own wait where unstated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Reveal {
    pub(super) place: Place,
    pub(super) wait: Option<Duration>,
    /// gpui-base's mode the connector installs for it; another one is the
    /// application's, which then holds.
    pub(super) mode: ScrollbarMode,
}

impl Reveal {
    /// What `r` states, `None` where it states none, one this crate does not
    /// know, or a bar that does not hide.
    pub(super) fn of(r: &ResolvedTheme) -> Option<Self> {
        let reveal = r.scrollbar.reveal.filter(|_| r.scrollbar.overlay_mode)?;
        let place = match reveal {
            ScrollbarReveal::Scroll => Place::None,
            ScrollbarReveal::ScrollOrBar => Place::Bar,
            ScrollbarReveal::ScrollOrPointer => Place::View,
            _ => return None,
        };
        let wait = r.timings.scrollbar_auto_hide_ms;
        Some(Self {
            place,
            wait: wait.map(|ms| Duration::from_millis(u64::from(ms))),
            mode: crate::mapping::scrollbar_mode(r),
        })
    }
}

/// How a bar that hides comes and goes under `r`
/// (`scrollbar.reveal_transition`, `scrollbar.hide_transition`), one that is
/// unstated at once, both at once where the theme's motion does not run
/// (`stated_motion_runs`); `None`, over gpui-base's own motion, where the theme
/// states neither nor what shows the bar, or a bar that does not hide.
pub(super) fn comes_and_goes(r: &ResolvedTheme) -> Option<[Option<Motion>; 2]> {
    let bar = &r.scrollbar;
    let ways = [bar.reveal_transition, bar.hide_transition];
    let stated = bar.reveal.is_some() || ways.iter().any(Option::is_some);
    (bar.overlay_mode && stated).then(|| ways.map(Motion::drawn))
}

/// The place whose pointer shows a laid out bar, and its wait.
#[derive(Clone)]
pub(super) struct Watched {
    pub(super) place: Hitbox,
    pub(super) idle: Duration,
}

impl Watched {
    /// The pointer moved: in the place it starts the wait again, and leaving
    /// it does not. Whether the bar, its wait over, is to be drawn again.
    pub(super) fn moved(&self, memory: &mut Memory, window: &Window) -> bool {
        if !self.place.is_hovered(window) {
            return false;
        }
        let now = Instant::now();
        let waiting = memory.waits(now, self.idle);
        memory.revealed_at = Some(now);
        !waiting
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use native_theme::{Preset, Theme, ThemeContext, Timing, Transition};

    use super::super::Shown;
    use super::*;

    fn even(ms: u32) -> Option<Transition> {
        Some(Transition {
            duration_ms: ms,
            delay_ms: 0,
            timing: Timing::Linear,
        })
    }

    /// A bar that hides is half there half way in and half way out, and one
    /// shown again as it goes comes back from where it stands
    /// (`scrollbar.reveal_transition`, `scrollbar.hide_transition`). Without
    /// them read it goes over gpui-base's time.
    #[test]
    fn a_bar_comes_and_goes_over_its_transitions() {
        let mut r = Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
        r.scrollbar.reveal_transition = even(200);
        r.scrollbar.hide_transition = even(400);
        let ways = comes_and_goes(&r).expect("adwaita's bar hides");
        let start = Instant::now();
        let after = |ms| start + Duration::from_millis(ms);
        let shown = Shown::default().set(true, start, ways);
        assert_eq!(shown.opacity(after(100), ways), (0.5, true));
        assert_eq!(shown.opacity(after(200), ways), (1., false));
        let gone = shown.set(false, after(1000), ways);
        assert_eq!(gone.opacity(after(1200), ways), (0.5, true));
        let back = gone.set(true, after(1200), ways);
        assert_eq!(back.opacity(after(1200), ways), (0.5, true));
        assert_eq!(back.opacity(after(1300), ways), (0.75, true));
        assert_eq!(gone.opacity(after(1400), ways), (0., false));
    }

    /// One the theme leaves unstated is no way, but a theme that states none
    /// of it, and one whose bar does not hide, keep gpui-base's.
    #[test]
    fn an_unstated_way_is_at_once() {
        let mut r = Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
        r.scrollbar.reveal_transition = None;
        r.scrollbar.hide_transition = even(123);
        let ways = comes_and_goes(&r).expect("adwaita's bar hides");
        let now = Instant::now();
        let shown = Shown::default().set(true, now, ways);
        assert_eq!(shown.opacity(now, ways), (1., false));
        assert!(ways[1].is_some());
        let mut bare = r.clone();
        bare.scrollbar.reveal = None;
        bare.scrollbar.hide_transition = None;
        assert!(comes_and_goes(&bare).is_none(), "nothing stated");
        r.scrollbar.overlay_mode = false;
        assert!(comes_and_goes(&r).is_none(), "a bar that stays");
    }
}
