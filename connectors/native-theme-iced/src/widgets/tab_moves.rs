//! Tab's and Shift+Tab's moves of the keyboard focus: iced has no Tab
//! navigation of its own, the application runs an operation for the key,
//! and these are the ones that tell the field they reach that Tab brought
//! the focus, which a focus by code never does.

use std::any::Any;

use iced_core::Rectangle;
use iced_core::widget::Id;
use iced_core::widget::operation::focusable::{self, Count};
use iced_core::widget::operation::{self, Focusable, Operation};

/// Which way a Tab move goes: Tab's forward, Shift+Tab's back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TabMove {
    Forward,
    Backward,
}

/// What a field hands an operation after its focusable state
/// (`Operation::custom`): set to the move of [`focus_next_by_tab`] or
/// [`focus_previous_by_tab`] that has just focused it, left `None` by any
/// other operation.
pub(crate) struct TabFocus(pub(crate) Option<TabMove>);

/// Tab's move of the keyboard focus: iced's `focus_next` (iced_core 0.14.0
/// `src/widget/operation/focusable.rs`), the next focusable widget after
/// the focused one, the first where none is focused, but from the last
/// straight round to the first, where iced's leaves none focused. The field
/// it focuses learns that Tab brought the focus: a
/// [`super::TextField`] of a theme stating `input.interaction` `QLineEdit`
/// (kde-breeze) selects all its text then, as Qt's line edit (K957).
///
/// Run it as iced runs its own, for example
/// `iced::advanced::widget::operate(focus_next_by_tab())` for a Tab the
/// application's key subscription sees. Requires the `widgets` feature (on
/// by default).
pub fn focus_next_by_tab<T>() -> impl Operation<T>
where
    T: Send + 'static,
{
    operation::then(focusable::count(), |count| {
        ByTab::new(count, TabMove::Forward)
    })
}

/// Shift+Tab's move of the keyboard focus: iced's `focus_previous`, the
/// focusable widget before the focused one, the last where none is
/// focused, but from the first straight round to the last, where iced's
/// leaves none focused. A field it focuses learns that Shift+Tab brought
/// the focus; no theme states a rule for that yet (K957 read Tab alone), so
/// a [`super::TextField`] keeps iced's caret at the end of its text.
///
/// Run it as [`focus_next_by_tab`]. Requires the `widgets` feature (on by
/// default).
pub fn focus_previous_by_tab<T>() -> impl Operation<T>
where
    T: Send + 'static,
{
    operation::then(focusable::count(), |count| {
        ByTab::new(count, TabMove::Backward)
    })
}

/// The move of [`focus_next_by_tab`] and [`focus_previous_by_tab`], after
/// the count of the focusable widgets.
struct ByTab {
    way: TabMove,
    /// The index of the widget the move focuses; `None` where none can
    /// take the focus.
    target: Option<usize>,
    /// The index of the focused widget before the move.
    focused: Option<usize>,
    /// The index of the next focusable widget the walk meets.
    current: usize,
    /// Whether the last focusable widget the walk met is the one it has
    /// just focused.
    reached: bool,
}

impl ByTab {
    fn new(count: Count, way: TabMove) -> Self {
        let last = count.total.checked_sub(1);
        let target = match (way, count.focused) {
            (TabMove::Forward, Some(focused)) if Some(focused) != last => focused.checked_add(1),
            (TabMove::Forward, _) => last.map(|_| 0),
            (TabMove::Backward, Some(focused)) if focused > 0 => focused.checked_sub(1),
            (TabMove::Backward, _) => last,
        };
        Self {
            way,
            target,
            focused: count.focused,
            current: 0,
            reached: false,
        }
    }
}

impl<T> Operation<T> for ByTab {
    fn focusable(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Focusable) {
        self.reached = Some(self.current) == self.target;
        if self.reached {
            state.focus();
        } else if Some(self.current) == self.focused {
            state.unfocus();
        }
        self.current = self.current.saturating_add(1);
    }

    fn custom(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Any) {
        if let Some(tab) = state.downcast_mut::<TabFocus>() {
            tab.0 = self.reached.then_some(self.way);
        }
    }

    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation<T>)) {
        operate(self);
    }
}
