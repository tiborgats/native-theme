//! The press of the left button or of a finger held in a bar's or a context
//! menu's open menus.

use std::cell::Cell;
use std::rc::Rc;

use iced_core::{Event, mouse, touch};

/// Whether `event` ends the press held.
pub(super) fn ends(event: &Event) -> bool {
    matches!(
        event,
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerLifted { .. } | touch::Event::FingerLost { .. })
    )
}

/// The press held, kept in the menu's own state and read by its rows
/// through the menu's record, which is made anew at every view: a view made
/// while the button is down leaves the press as it is.
#[derive(Clone, Debug, Default)]
pub(super) struct Press(Rc<Cell<Held>>);

#[derive(Clone, Copy, Debug, Default)]
struct Held {
    count: u64,
    down: bool,
    on: Option<(usize, usize)>,
    on_title: bool,
}

impl Press {
    /// Whether the button is down.
    pub(super) fn is_down(&self) -> bool {
        self.0.get().down
    }

    /// Which press is the last, which tells a row its own press from a
    /// later one.
    pub(super) fn count(&self) -> u64 {
        self.0.get().count
    }

    /// The row the button went down on, its menu's depth and its index,
    /// under WinUI's rule and GTK's ([`super::winui`], [`super::gtk`]).
    pub(super) fn on(&self) -> Option<(usize, usize)> {
        self.0.get().on
    }

    /// Sets [`Self::on`], the press not on a title.
    pub(super) fn set_on(&self, on: Option<(usize, usize)>) {
        let held = self.0.get();
        self.0.set(Held {
            on,
            on_title: false,
            ..held
        });
    }

    /// Whether the button went down on the bar's title whose menu it opened,
    /// under GTK's rule.
    pub(super) fn on_title(&self) -> bool {
        self.0.get().on_title
    }

    /// The button goes down on a title.
    pub(super) fn begin_on_title(&self) {
        self.begin();
        let held = self.0.get();
        self.0.set(Held {
            on: None,
            on_title: true,
            ..held
        });
    }

    /// The button goes down.
    pub(super) fn begin(&self) {
        let held = self.0.get();
        self.0.set(Held {
            count: held.count.wrapping_add(1),
            down: true,
            ..held
        });
    }

    /// The button is up.
    pub(super) fn end(&self) {
        self.0.set(Held {
            count: self.count(),
            ..Held::default()
        });
    }

    /// The press counts no more, whether the button is down or not.
    pub(super) fn drop_held(&self) {
        self.0.set(Held {
            count: self.count().wrapping_add(1),
            ..Held::default()
        });
    }
}
