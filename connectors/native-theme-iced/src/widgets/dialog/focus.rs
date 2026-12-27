//! The keyboard focus of a dialog and of what it covers, by iced's own
//! operations: each control says by `Operation::focusable` whether it holds
//! the focus, a push button of this crate what it is ([`PushButton`]) and a
//! field of it where its caret is ([`CaretPlace`]).

use std::any::Any;

use iced_core::widget::Id;
use iced_core::widget::operation::{Focusable, Operation, Scrollable, TextInput};
use iced_core::{Rectangle, Vector};
use iced_widget::text_input::cursor;

use super::footer::FooterFocus;
use crate::widgets::button::PushButton;
use crate::widgets::text_field::CaretPlace;

/// A control that takes the focus, in the order Tab meets them.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Stop {
    id: Option<Id>,
    focused: bool,
    /// A field's caret or selection.
    caret: Option<cursor::State>,
    /// Whether it accepts, where it is a push button.
    button: Option<bool>,
    /// Whether it accepts the dialog: the default button or one of the
    /// accepting role.
    accepting: bool,
}

/// Where a Kirigami dialog opened again puts the focus (kde-more.md K939).
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Reopen {
    /// On the control that had it as the dialog closed.
    Control(Owed),
    /// On the footer itself.
    Footer,
}

impl Reopen {
    /// Where the focus of `stops`, the dialog's controls in Tab order as it
    /// closes, the first `footer` of them the footer's, goes as it opens
    /// again: back to the control that has it, but where that is the
    /// footer's, a button or the footer itself, to its default button, else
    /// its first button of the accepting role, or where it has none (one
    /// Close button, K939), to the footer itself. None where no control has
    /// it. K939 measured an OK and Cancel footer and a lone Close one,
    /// K1011 Cancel alone, Cancel with Apply, OK with Save and Cancel and
    /// an accepting button of the application's before OK; a footer with a
    /// default button is not measured.
    pub(super) fn of(stops: &[Stop], footer: usize) -> Option<Self> {
        let at = stops.iter().position(|stop| stop.focused)?;
        let at = if at < footer {
            let buttons = || stops.iter().take(footer);
            let accepting = buttons()
                .position(|stop| stop.button == Some(true))
                .or_else(|| buttons().position(|stop| stop.accepting));
            match accepting {
                Some(at) => at,
                None => return Some(Self::Footer),
            }
        } else {
            at
        };
        let stop = stops.get(at)?;
        Some(Self::Control(Owed {
            id: stop.id.clone(),
            at,
            is_named: false,
        }))
    }
}

/// The controls `run` takes an operation to.
pub(super) fn stops(run: impl FnOnce(&mut dyn Operation)) -> Vec<Stop> {
    let mut find = Stops::default();
    run(&mut find);
    find.met
}

/// Where a dialog of `stops` opens: on the first, or, where that one is a
/// push button, on the one that accepts if there is one. None where it has
/// no control.
pub(super) fn first(stops: &[Stop]) -> Option<Place> {
    let mut all = stops.iter().enumerate();
    let (at, _) = (stops.first()?.button)
        .and_then(|_| all.clone().find(|(_, stop)| stop.button == Some(true)))
        .or_else(|| all.next())?;
    Some(Place { at, caret: None })
}

/// Gives the focus to the footer itself of the controls `run` takes an
/// operation to, and takes it from the others.
pub(super) fn focus_footer(run: impl FnOnce(&mut dyn Operation)) {
    run(&mut FocusFooter { given: false });
}

/// Whether the one of `stops` that holds the focus is a push button.
pub(super) fn is_button_held(stops: &[Stop]) -> bool {
    held_button(stops).is_some()
}

/// Where among `stops` the push button that holds the focus is, where one
/// does.
pub(super) fn held_button(stops: &[Stop]) -> Option<usize> {
    stops
        .iter()
        .position(|stop| stop.focused && stop.button.is_some())
}

/// The place of the control at `at`, a field's caret where iced's focus
/// puts it.
pub(super) fn at(at: usize) -> Place {
    Place { at, caret: None }
}

/// The control of an open dialog that had the focus at its last layout.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Held {
    id: Option<Id>,
    /// How many controls the dialog had then.
    of: usize,
}

impl Held {
    /// The one of `stops` that holds the focus.
    pub(super) fn of(stops: &[Stop]) -> Option<Self> {
        let held = stops.iter().find(|stop| stop.focused)?;
        Some(Self {
            id: held.id.clone(),
            of: stops.len(),
        })
    }

    /// Whether it is none of `stops`, the dialog's now, where none of them
    /// holds the focus: no control has its id or, where it had none, there
    /// are fewer than there were.
    pub(super) fn is_gone(&self, stops: &[Stop]) -> bool {
        match &self.id {
            Some(id) => stops.iter().all(|stop| stop.id.as_ref() != Some(id)),
            None => stops.len() < self.of,
        }
    }
}

/// Whether one of `stops` holds the focus.
pub(super) fn is_held(stops: &[Stop]) -> bool {
    stops.iter().any(|stop| stop.focused)
}

/// Where the focus goes: a control's place, and a field's caret.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Place {
    at: usize,
    caret: Option<cursor::State>,
}

/// Gives the focus to the control at `to` of those `run` takes an operation
/// to, none where `None`, and takes it from the others.
pub(super) fn focus(to: Option<Place>, run: impl FnOnce(&mut dyn Operation)) {
    run(&mut FocusAt { to, met: 0 });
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
    /// Whether the application put the focus there while the dialog left: a
    /// field then has its caret at the end, as where iced focuses it.
    is_named: bool,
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
                is_named: false,
            })
    }

    /// Where it is among `stops` now, a field with the caret it still has:
    /// the one of its id, else the one in its place, or the last where there
    /// are fewer.
    pub(super) fn place(&self, stops: &[Stop]) -> Option<Place> {
        let named = self
            .id
            .as_ref()
            .and_then(|id| stops.iter().position(|stop| stop.id.as_ref() == Some(id)));
        let at = named.or_else(|| Some(self.at.min(stops.len().checked_sub(1)?)))?;
        let caret = (stops.get(at))
            .filter(|stop| !self.is_named && self.is(stop.id.as_ref(), at))
            .and_then(|stop| stop.caret);
        Some(Place { at, caret })
    }

    fn is(&self, id: Option<&Id>, at: usize) -> bool {
        match &self.id {
            Some(own) => id == Some(own),
            None => self.at == at,
        }
    }
}

/// The two ends of a dialog's controls, which an operation meets as a control
/// of their own beside the first or the last one while that has the focus:
/// iced's `focus_next` gives the focus of the last to what follows it and
/// `focus_previous` that of the first to what goes before it, none where
/// nothing does, and no operation says which it is. An end that is given the
/// focus hands it to the control at the other.
pub(super) struct Ends {
    /// Where the end before the first control is shown: the last one's place.
    before: Option<usize>,
    /// Whether the end after the last control is shown.
    after: bool,
    to: Option<usize>,
}

/// What an end asks an operation first: whether it meets the ends, which the
/// operations here do not, as they count the controls, nor do the Tab
/// operations of this crate ([`crate::widgets::focus_next_by_tab`]), as they
/// go round by themselves.
struct MeetsEnds(bool);

/// Answers where `state` is an end's question: whether it is.
pub(crate) fn meet_no_ends(state: &mut dyn Any) -> bool {
    match state.downcast_mut::<MeetsEnds>() {
        Some(meets) => {
            meets.0 = false;
            true
        }
        None => false,
    }
}

impl Ends {
    pub(super) fn of(stops: &[Stop]) -> Self {
        let held = |stop: Option<&Stop>| stop.is_some_and(|stop| stop.focused);
        Self {
            before: (stops.len().checked_sub(1)).filter(|_| held(stops.first())),
            after: held(stops.last()),
            to: None,
        }
    }

    /// `operation` on the controls `run` takes it to and on the ends shown,
    /// in a dialog at `bounds`.
    pub(super) fn run(
        &mut self,
        operation: &mut dyn Operation,
        bounds: Rectangle,
        run: impl FnOnce(&mut dyn Operation),
    ) {
        let mut meets = MeetsEnds(true);
        operation.custom(None, bounds, &mut meets);
        let is_given = |operation: &mut dyn Operation, shown: bool| {
            let mut end = Promise(false);
            if shown && meets.0 {
                operation.focusable(None, bounds, &mut end);
            }
            end.0
        };
        if is_given(operation, self.before.is_some()) {
            self.to = self.before;
        }
        run(operation);
        if is_given(operation, self.after) {
            self.to = Some(0);
        }
    }

    /// The control an end was given the focus for.
    pub(super) fn given(self) -> Option<Place> {
        self.to.map(|at| Place { at, caret: None })
    }
}

/// Collects the [`Stop`]s.
#[derive(Default)]
struct Stops {
    met: Vec<Stop>,
    /// What the push button said that comes next ([`PushButton`]): whether
    /// it is the default one and whether it accepts.
    button: Option<(bool, bool)>,
}

impl Operation for Stops {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn focusable(&mut self, id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Focusable) {
        let button = self.button.take();
        self.met.push(Stop {
            id: id.cloned(),
            focused: state.is_focused(),
            caret: None,
            button: button.map(|(accepts, _)| accepts),
            accepting: button.is_some_and(|(_, accepting)| accepting),
        });
    }

    fn custom(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Any) {
        if let Some(button) = state.downcast_ref::<PushButton>() {
            self.button = (button.focusable).then_some((button.accepts, button.accepting));
        }
        if let Some(place) = state.downcast_ref::<CaretPlace>()
            && let Some(stop) = self.met.last_mut()
        {
            stop.caret = Some(place.now);
        }
        meet_no_ends(state);
    }
}

/// See [`focus`].
struct FocusAt {
    to: Option<Place>,
    /// How many controls it met.
    met: usize,
}

impl Operation for FocusAt {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn focusable(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Focusable) {
        if self.to.is_some_and(|to| to.at == self.met) {
            state.focus();
        } else if state.is_focused() {
            state.unfocus();
        }
        self.met = self.met.saturating_add(1);
    }

    fn custom(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Any) {
        if let Some(place) = state.downcast_mut::<CaretPlace>()
            && let Some(to) = self.to
            && self.met.checked_sub(1) == Some(to.at)
        {
            place.set = to.caret;
        }
        meet_no_ends(state);
    }
}

/// See [`focus_footer`].
struct FocusFooter {
    /// Whether the footer was just given the focus, its own focus next.
    given: bool,
}

impl Operation for FocusFooter {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn focusable(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Focusable) {
        if !std::mem::take(&mut self.given) && state.is_focused() {
            state.unfocus();
        }
    }

    fn custom(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Any) {
        if let Some(footer) = state.downcast_mut::<FooterFocus>() {
            footer.focused = true;
            self.given = true;
        }
        meet_no_ends(state);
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

/// Whether a covered control will have the focus, or an [`Ends`]' end was
/// given it.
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
                is_named: true,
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
        // A push button's word is about the focus that would follow, a
        // field's of its caret about the one before it; a covered control
        // or bar takes no Alt and letter, so joins no letter's owners
        // (review 42, M1).
        let is_kept = state.is::<PushButton>()
            || self.owed.is_none() && state.is::<CaretPlace>()
            || state.is::<crate::widgets::mnemonic::Spot>()
            || state.is::<crate::widgets::mnemonic::BarSpot>();
        if !is_kept && !meet_no_ends(state) {
            self.operation.custom(id, bounds, state);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A push button of `id`, whether it is the default one and whether it
    /// accepts, holding the focus where `focused`.
    fn button(id: &'static str, default: bool, accepting: bool, focused: bool) -> Stop {
        Stop {
            id: Some(Id::new(id)),
            focused,
            caret: None,
            button: Some(default),
            accepting: default || accepting,
        }
    }

    /// Where the focus of `stops` goes back to, by its control's id.
    fn reopened(stops: &[Stop], footer: usize) -> Option<Option<Id>> {
        match Reopen::of(stops, footer)? {
            Reopen::Control(owed) => Some(owed.id),
            Reopen::Footer => Some(None),
        }
    }

    #[test]
    fn a_footer_gives_the_focus_back_to_its_default_button_before_an_accepting_one() {
        let field = Stop {
            id: Some(Id::new("field")),
            focused: false,
            caret: None,
            button: None,
            accepting: false,
        };
        let stops = [
            button("apply", false, true, false),
            button("ok", true, true, false),
            button("cancel", false, false, true),
            field,
        ];
        assert_eq!(
            reopened(&stops, 3),
            Some(Some(Id::new("ok"))),
            "the default button after an accepting one"
        );
        let stops = [
            button("apply", false, true, false),
            button("cancel", false, false, true),
        ];
        assert_eq!(
            reopened(&stops, 2),
            Some(Some(Id::new("apply"))),
            "no default button: the accepting one"
        );
        let stops = [button("close", false, false, true)];
        assert_eq!(reopened(&stops, 1), Some(None), "neither: the footer");

        // K1011's footers under kde-breeze, which states no default
        // button: Cancel alone and Cancel with Apply give the footer, OK
        // with Save and Cancel gives OK from Save, and an accepting button
        // of the application's before OK that one; the title's close button
        // keeps it.
        let cancel = || button("cancel", false, false, true);
        assert_eq!(reopened(&[cancel()], 1), Some(None), "Cancel alone");
        let stops = [button("apply", false, false, false), cancel()];
        assert_eq!(reopened(&stops, 2), Some(None), "Cancel with Apply");
        let stops = [
            button("ok", false, true, false),
            button("save", false, true, true),
            button("cancel", false, false, false),
        ];
        assert_eq!(reopened(&stops, 3), Some(Some(Id::new("ok"))), "from Save");
        let stops = [
            button("custom", false, true, false),
            button("ok", false, true, false),
            cancel(),
        ];
        assert_eq!(reopened(&stops, 3), Some(Some(Id::new("custom"))), "Custom");
        let stops = [
            button("ok", false, true, false),
            button("cancel", false, false, false),
            button("close", false, false, true),
        ];
        assert_eq!(reopened(&stops, 2), Some(Some(Id::new("close"))), "Close");
    }
}
