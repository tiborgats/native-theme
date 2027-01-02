//! Tab's and Shift+Tab's moves of the keyboard focus: iced has no Tab
//! navigation of its own, the application runs an operation for the key,
//! and these are the ones that tell the field they reach that Tab brought
//! the focus, which a focus by code never does.

use std::any::Any;

use iced_core::Rectangle;
use iced_core::widget::Id;
use iced_core::widget::operation::focusable::Count;
use iced_core::widget::operation::{self, Focusable, Operation, Outcome};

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
/// straight round to the first, where iced's leaves none focused, as Qt
/// does (K933, K1157); where that is the focused widget itself, the only
/// one, the move changes nothing. The field it focuses learns that Tab
/// brought the focus: a [`super::TextField`] of a theme stating
/// `input.interaction` `QLineEdit` (kde-breeze) selects all its text then,
/// as Qt's line edit (K957).
///
/// Run it as iced runs its own, for example
/// `iced::advanced::widget::operate(focus_next_by_tab())` for a Tab the
/// application's key subscription sees. In a [`super::Dialog`] whose theme
/// keeps the focus in it (`dialog.interaction`), the move goes round inside
/// the dialog. Requires the `widgets` feature (on by default).
pub fn focus_next_by_tab<T>() -> impl Operation<T>
where
    T: Send + 'static,
{
    operation::then(CountByTab::default(), |count| {
        ByTab::new(count, TabMove::Forward)
    })
}

/// Shift+Tab's move of the keyboard focus: iced's `focus_previous`, the
/// focusable widget before the focused one, the last where none is
/// focused, but from the first straight round to the last, where iced's
/// leaves none focused, and nothing changed where that is the focused
/// widget itself, as [`focus_next_by_tab`]. A field it focuses learns that
/// Shift+Tab brought the focus: a [`super::TextField`] of a theme stating
/// `input.interaction` `QLineEdit` selects all its text then, as Qt's line
/// edit does for Shift+Tab too (K957, K1157).
///
/// Run it as [`focus_next_by_tab`]. Requires the `widgets` feature (on by
/// default).
pub fn focus_previous_by_tab<T>() -> impl Operation<T>
where
    T: Send + 'static,
{
    operation::then(CountByTab::default(), |count| {
        ByTab::new(count, TabMove::Backward)
    })
}

/// Runs [`focus_next_by_tab`] where `next`, else [`focus_previous_by_tab`],
/// through the widgets `operate` goes through, for a key other than Tab that
/// moves the focus as it does.
pub(crate) fn tab_from(next: bool, mut operate: impl FnMut(&mut dyn Operation)) {
    let mut run: Option<Box<dyn Operation>> = Some(if next {
        Box::new(focus_next_by_tab::<()>())
    } else {
        Box::new(focus_previous_by_tab::<()>())
    });
    while let Some(mut operation) = run.take() {
        operate(operation.as_mut());
        if let Outcome::Chain(then) = operation.finish() {
            run = Some(then);
        }
    }
}

/// iced's count of the focusable widgets (`focusable::count`), which also
/// tells a [`super::Dialog`] that it meets no ends of the dialog's own: the
/// move after it goes round by itself.
#[derive(Default)]
struct CountByTab(Count);

impl Operation<Count> for CountByTab {
    fn focusable(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Focusable) {
        if state.is_focused() {
            self.0.focused = Some(self.0.total);
        }
        self.0.total = self.0.total.saturating_add(1);
    }

    fn custom(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Any) {
        super::dialog::meet_no_ends(state);
    }

    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation<Count>)) {
        operate(self);
    }

    fn finish(&self) -> Outcome<Count> {
        Outcome::Some(self.0)
    }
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
        // A move that lands on the widget already focused, the only one
        // there is, changes nothing: Qt's line edit keeps its caret and
        // selection (K1163), where focusing it again would put iced's
        // caret at the end.
        let (target, focused) = if target == count.focused {
            (None, None)
        } else {
            (target, count.focused)
        };
        Self {
            way,
            target,
            focused,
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
        super::dialog::meet_no_ends(state);
    }

    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation<T>)) {
        operate(self);
    }
}
