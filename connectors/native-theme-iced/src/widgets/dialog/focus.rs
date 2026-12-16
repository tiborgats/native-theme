//! The keyboard focus of a dialog and of what it covers, by iced's own
//! operations: each control says by `Operation::focusable` whether it holds
//! the focus, and a push button of this crate what it is
//! ([`PushButton`]).

use std::any::Any;

use iced_core::widget::Id;
use iced_core::widget::operation::{Focusable, Operation, Scrollable, TextInput};
use iced_core::{Rectangle, Vector};

use crate::widgets::button::PushButton;

/// A control that takes the focus, in the order Tab meets them.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Stop {
    id: Option<Id>,
    focused: bool,
}

/// The controls `run` takes an operation to.
pub(super) fn stops(run: impl FnOnce(&mut dyn Operation)) -> Vec<Stop> {
    let mut find = Stops(Vec::new());
    run(&mut find);
    find.0
}

/// Whether one of `stops` holds the focus.
pub(super) fn is_held(stops: &[Stop]) -> bool {
    stops.iter().any(|stop| stop.focused)
}

/// Gives the focus to the control at `to` of those `run` takes an operation
/// to, none where `None`, and takes it from the others.
pub(super) fn focus(to: Option<usize>, run: impl FnOnce(&mut dyn Operation)) {
    run(&mut FocusAt { to, at: 0 });
}

/// Clicks the push button that accepts: whether there is one.
pub(super) fn accept(run: impl FnOnce(&mut dyn Operation)) -> bool {
    let mut accept = Accept(false);
    run(&mut accept);
    accept.0
}

/// The control that had the focus when a dialog covered it.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Owed {
    id: Option<Id>,
    /// Its place among the controls the dialog covers.
    at: usize,
}

impl Owed {
    /// The one of `stops` that holds the focus.
    pub(super) fn of(stops: &[Stop]) -> Option<Self> {
        stops
            .iter()
            .enumerate()
            .find(|(_, stop)| stop.focused)
            .map(|(at, stop)| Self {
                id: stop.id.clone(),
                at,
            })
    }

    /// Where it is among `stops` now: the one of its id, else the one in
    /// its place, or the last where there are fewer.
    pub(super) fn place(&self, stops: &[Stop]) -> Option<usize> {
        let named = self
            .id
            .as_ref()
            .and_then(|id| stops.iter().position(|stop| stop.id.as_ref() == Some(id)));
        named.or_else(|| Some(self.at.min(stops.len().checked_sub(1)?)))
    }

    fn is(&self, id: Option<&Id>, at: usize) -> bool {
        match &self.id {
            Some(own) => id == Some(own),
            None => self.at == at,
        }
    }
}

/// Collects the [`Stop`]s.
struct Stops(Vec<Stop>);

impl Operation for Stops {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn focusable(&mut self, id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Focusable) {
        self.0.push(Stop {
            id: id.cloned(),
            focused: state.is_focused(),
        });
    }
}

/// See [`focus`].
struct FocusAt {
    to: Option<usize>,
    at: usize,
}

impl Operation for FocusAt {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn focusable(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Focusable) {
        if self.to == Some(self.at) {
            state.focus();
        } else if state.is_focused() {
            state.unfocus();
        }
        self.at = self.at.saturating_add(1);
    }
}

/// See [`accept`].
struct Accept(bool);

impl Operation for Accept {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn custom(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Any) {
        if let Some(button) = state.downcast_mut::<PushButton>()
            && button.accepts
            && !self.0
        {
            button.click = true;
            self.0 = true;
        }
    }
}

/// An operation on controls that take no focus now: it reaches everything
/// but their focus. Where `owed` is given, it meets in each control's place
/// whether the focus will be that control's once it is uncovered, so that an
/// application's `focus(id)` changes that.
pub(super) struct Covered<'o> {
    operation: &'o mut dyn Operation,
    owed: Option<&'o mut Option<Owed>>,
    /// How many controls it met.
    met: &'o mut usize,
}

impl Covered<'_> {
    /// `run` with `operation` on controls that take no focus.
    pub(super) fn run(operation: &mut dyn Operation, run: impl FnOnce(&mut dyn Operation)) {
        run(&mut Covered {
            operation,
            owed: None,
            met: &mut 0,
        });
    }

    /// `run` with `operation` on controls one of which is `owed` the focus.
    pub(super) fn run_owed(
        operation: &mut dyn Operation,
        owed: &mut Option<Owed>,
        run: impl FnOnce(&mut dyn Operation),
    ) {
        run(&mut Covered {
            operation,
            owed: Some(owed),
            met: &mut 0,
        });
    }
}

/// Whether a covered control will have the focus.
struct Promise(bool);

impl Focusable for Promise {
    fn is_focused(&self) -> bool {
        self.0
    }

    fn focus(&mut self) {
        self.0 = true;
    }

    fn unfocus(&mut self) {
        self.0 = false;
    }
}

impl Operation for Covered<'_> {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        let (owed, met) = (&mut self.owed, &mut *self.met);
        self.operation.traverse(&mut |operation| {
            operate(&mut Covered {
                operation,
                owed: owed.as_deref_mut(),
                met,
            });
        });
    }

    fn container(&mut self, id: Option<&Id>, bounds: Rectangle) {
        self.operation.container(id, bounds);
    }

    fn scrollable(
        &mut self,
        id: Option<&Id>,
        bounds: Rectangle,
        content_bounds: Rectangle,
        translation: Vector,
        state: &mut dyn Scrollable,
    ) {
        self.operation
            .scrollable(id, bounds, content_bounds, translation, state);
    }

    fn focusable(&mut self, id: Option<&Id>, bounds: Rectangle, _state: &mut dyn Focusable) {
        let at = *self.met;
        *self.met = at.saturating_add(1);
        let Some(owed) = self.owed.as_deref_mut() else {
            return;
        };
        let was = owed.as_ref().is_some_and(|owed| owed.is(id, at));
        let mut promise = Promise(was);
        self.operation.focusable(id, bounds, &mut promise);
        if promise.0 && !was {
            *owed = Some(Owed {
                id: id.cloned(),
                at,
            });
        } else if was && !promise.0 {
            *owed = None;
        }
    }

    fn text_input(&mut self, id: Option<&Id>, bounds: Rectangle, state: &mut dyn TextInput) {
        self.operation.text_input(id, bounds, state);
    }

    fn text(&mut self, id: Option<&Id>, bounds: Rectangle, text: &str) {
        self.operation.text(id, bounds, text);
    }

    fn custom(&mut self, id: Option<&Id>, bounds: Rectangle, state: &mut dyn Any) {
        // A push button's word is about the focus that would follow.
        if !state.is::<PushButton>() {
            self.operation.custom(id, bounds, state);
        }
    }
}
