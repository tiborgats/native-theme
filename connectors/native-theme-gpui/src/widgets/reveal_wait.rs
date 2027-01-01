//! [`RevealWait`]: the wait a press on a row of a list, a tree or a table
//! starts, at whose end the row then current is scrolled into view, and the
//! keys that end it ([`ended_by_keys`]).

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    App, InteractiveElement, KeyDownEvent, Modifiers, ModifiersChangedEvent, MouseDownEvent,
    Pixels, Point, Window,
};

use super::interaction::Toolkit;
use super::{ScrollSeen, ThemeSource};

/// The theme's wait after a press on a row, its double-click interval and
/// its `timings.row_reveal_extra_ms` more (`timings.row_reveal_wait_ms()`;
/// kde-more.md K503, kde-breeze's 100); none, and no time of the connector's
/// own, where the theme states either not.
pub(super) fn reveal_wait(cx: &App) -> Option<Duration> {
    ThemeSource::of(cx)
        .and_then(|ThemeSource::Next(r)| r.timings.row_reveal_wait_ms())
        .map(|ms| Duration::from_millis(u64::from(ms)))
}

/// The wait a press on a row of a view started, where one runs: its view
/// starts it anew at each such press ([`RevealWait::begin`]), times it, and
/// scrolls the row then current the least that shows it where it is not
/// over before its time ([`RevealWait::over`]). As KDE's item views wait
/// (kde-more.md K348, K303), a key the view receives ends it
/// ([`ended_by_keys`]) and so does a scroll ([`RevealWait::drawn`]; K362,
/// K363), rows inserted, removed or reordered do not
/// ([`RevealWait::rows_changed`]). What they do during macOS' wait is not
/// measured (macos-rows.md MAC-48.1 is of a plain click): they end it, so
/// that no row but the one pressed is scrolled.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct RevealWait {
    /// The view's scroll offsets the wait that runs saw drawn.
    running: Option<ScrollSeen>,
    /// Whether that wait goes on past a change of the rows.
    past_rows: bool,
    /// How many waits have begun in the view.
    begun: u64,
}

impl RevealWait {
    /// A press starts the wait anew under `toolkit`'s rules, its view
    /// scrolled to `at`, none where that cannot be read: which wait it is.
    pub(super) fn begin(&mut self, toolkit: Toolkit, at: Option<Point<Pixels>>) -> u64 {
        self.running = Some(ScrollSeen::at(at));
        self.past_rows = toolkit == Toolkit::Qt;
        self.begun = self.begun.wrapping_add(1);
        self.begun
    }

    /// The wait ends with nothing scrolled at its end.
    pub(super) fn end(&mut self) {
        self.running = None;
    }

    /// The view's rows changed: Qt's wait goes on, and the scroll the change
    /// makes is taken as where the next frame stands; another's ends.
    pub(super) fn rows_changed(&mut self) {
        if !self.past_rows {
            self.end();
        }
        if let Some(seen) = self.running.as_mut() {
            seen.forget();
        }
    }

    /// The view drawn at `scale`, scrolled to `now`: a scroll since the wait
    /// last saw it drawn ends it ([`ScrollSeen::drawn`]).
    pub(super) fn drawn(&mut self, now: Option<Point<Pixels>>, scale: f32) {
        if self
            .running
            .as_mut()
            .is_some_and(|seen| seen.drawn(now, scale))
        {
            self.end();
        }
    }

    /// The time of the wait `which` is over, and with it the wait: whether
    /// the current row is to be shown, not where another wait began or
    /// something ended this one.
    pub(super) fn over(&mut self, which: u64) -> bool {
        let shows = self.running.is_some() && self.begun == which;
        if shows {
            self.end();
        }
        shows
    }
}

/// Hears a key that ends the wait.
pub(super) type Heard = Rc<dyn Fn(&Window, &mut App)>;

/// `view`, told by `typed` of each key it receives while `focused` says it
/// has the focus, a lone modifier pressed too (kde-more.md K363); a modifier
/// let go of, as after a press with Control, tells nothing (probe G4, K444: 5
/// of 5 releases left the wait running), `held` the ones held as the view is
/// drawn. A Tab that takes the focus away is the window's, not the view's:
/// one the view keeps, it tells itself.
pub(super) fn ended_by_keys<E: InteractiveElement>(
    view: E,
    held: Modifiers,
    focused: impl Fn(&Window, &App) -> bool + 'static,
    typed: impl Fn(&mut App) + 'static,
) -> E {
    let heard: Heard = Rc::new(move |window, cx| {
        if focused(window, cx) {
            typed(cx);
        }
    });
    let alone = heard.clone();
    let held = Rc::new(Cell::new(held));
    let pressed = held.clone();
    view.capture_key_down(move |event: &KeyDownEvent, window, cx| {
        let tab = event.keystroke.key == "tab" && !event.keystroke.modifiers.alt;
        if !tab {
            heard(window, cx);
        }
    })
    .on_modifiers_changed(move |event: &ModifiersChangedEvent, window, cx| {
        let before = held.replace(event.modifiers);
        if modifier_added(before, event.modifiers) {
            alone(window, cx);
        }
    })
    .capture_any_mouse_down(move |event: &MouseDownEvent, _, _| pressed.set(event.modifiers))
}

/// Whether `now` holds a modifier `before` did not: a modifier pressed, not
/// only let go of.
fn modifier_added(before: Modifiers, now: Modifiers) -> bool {
    (now.control && !before.control)
        || (now.alt && !before.alt)
        || (now.shift && !before.shift)
        || (now.platform && !before.platform)
        || (now.function && !before.function)
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{point, px};

    fn down(y: f32) -> Option<Point<Pixels>> {
        Some(point(px(0.), px(-y)))
    }

    /// K348, K362, K363: the wait that runs shows the row at its time, once;
    /// one a newer press took the place of does not, nor one a key or a
    /// scroll ended; the scroll of a change of the rows ends none of Qt's,
    /// and the change itself ends macOS'.
    #[test]
    fn a_wait_shows_unless_something_ended_it() {
        let mut wait = RevealWait::default();
        assert!(!wait.over(0), "none began");
        let first = wait.begin(Toolkit::Qt, down(0.));
        let second = wait.begin(Toolkit::Qt, down(0.));
        assert!(!wait.over(first), "a second press starts it anew");
        assert!(wait.over(second));
        assert!(!wait.over(second), "once");

        let third = wait.begin(Toolkit::Qt, down(0.));
        wait.end();
        assert!(!wait.over(third), "a key");

        let fourth = wait.begin(Toolkit::Qt, down(10.));
        wait.drawn(down(10.), 1.);
        wait.rows_changed();
        wait.drawn(down(40.), 1.);
        wait.drawn(down(40.), 1.);
        assert!(wait.over(fourth), "the rows' own scroll");

        let fifth = wait.begin(Toolkit::Qt, down(10.));
        wait.drawn(down(11.), 1.);
        assert!(!wait.over(fifth), "a scroll");

        let sixth = wait.begin(Toolkit::AppKit, down(10.));
        wait.drawn(down(10.), 1.);
        wait.rows_changed();
        assert!(!wait.over(sixth), "macOS' rows changed");
        let seventh = wait.begin(Toolkit::AppKit, down(10.));
        assert!(wait.over(seventh), "nothing changed");
    }
}
