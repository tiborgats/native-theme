//! The time an open menu, and the open list of a drop-down that is no text
//! field, stays after a click ran one of its items
//! (`timings.menu_linger_ms`), its open submenus gone at once: the item has
//! run, and until the time is over no key, no second click and no move of
//! the pointer reaches the panel or what lies under it.

use std::time::Duration;

use iced_core::time::Instant;
use iced_core::{Event, Shell, keyboard, mouse, window};

/// That wait, from the first redraw after the click on; none where nothing
/// was clicked.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Linger(Option<Option<Instant>>);

/// What a [`Linger`] makes of an event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Lingers {
    /// Nothing waits: the event is the panel's.
    Not,
    /// The panel stays and takes nothing of the event.
    Stays,
    /// The time is over: the panel goes.
    Ends,
}

impl Linger {
    /// Starts the wait at the next redraw.
    pub(crate) fn begin<Message>(&mut self, shell: &mut Shell<'_, Message>) {
        self.0 = Some(None);
        shell.request_redraw();
    }

    /// Takes `event`, the wait `long`: ended by the redraw `long` after the
    /// first, or at once as the window is resized or loses the focus.
    pub(crate) fn see<Message>(
        &mut self,
        event: &Event,
        long: Option<Duration>,
        shell: &mut Shell<'_, Message>,
    ) -> Lingers {
        let Some(since) = self.0 else {
            return Lingers::Not;
        };
        let ended = match (event, long) {
            (_, None) => true,
            (Event::Window(window::Event::RedrawRequested(now)), Some(long)) => {
                let start = since.unwrap_or(*now);
                self.0 = Some(Some(start));
                if let Some(at) = start.checked_add(long) {
                    shell.request_redraw_at(at);
                }
                now.saturating_duration_since(start) >= long
            }
            (Event::Window(window::Event::Resized(_) | window::Event::Unfocused), _) => true,
            (
                Event::Keyboard(keyboard::Event::KeyPressed { .. })
                | Event::Mouse(
                    mouse::Event::ButtonPressed(_)
                    | mouse::Event::ButtonReleased(_)
                    | mouse::Event::CursorMoved { .. }
                    | mouse::Event::WheelScrolled { .. },
                )
                | Event::Touch(_),
                _,
            ) => {
                shell.capture_event();
                false
            }
            _ => false,
        };
        if ended {
            self.0 = None;
            Lingers::Ends
        } else {
            Lingers::Stays
        }
    }
}
