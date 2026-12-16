//! The keyboard focus of a disabled view: it takes none, and hands on one it
//! has, as Qt gives the next widget the focus of one that is disabled
//! (`QWidgetPrivate::setEnabled_helper`, `focusNextPrevChild`).

use gpui::{App, BorrowAppContext as _, FocusHandle, Global, WeakFocusHandle, Window};

/// The handles of the views drawn disabled. gpui-component's `List`, `Tree`
/// and `DataTable` keep their handles Tab stops, so a disabled one still
/// gets the focus, which goes on past every other disabled one.
#[derive(Default)]
struct Inert(Vec<WeakFocusHandle>);

impl Global for Inert {}

impl Inert {
    /// Whether the focus lies in a view drawn disabled.
    fn holds_focus(window: &Window, cx: &App) -> bool {
        cx.try_global::<Self>().is_some_and(|Self(views)| {
            views
                .iter()
                .filter_map(WeakFocusHandle::upgrade)
                .any(|view| view.contains_focused(window, cx))
        })
    }
}

/// Keeps the keyboard focus out of the view that takes it by `view` while
/// that is `disabled`: one it has, or gets by Tab, goes to the next Tab stop
/// outside every disabled view, with Shift held to the one before, and to
/// none where there is no such stop.
pub(super) fn keep_focus_out(view: &FocusHandle, disabled: bool, window: &Window, cx: &mut App) {
    let weak = view.downgrade();
    let known = cx
        .try_global::<Inert>()
        .is_some_and(|Inert(views)| views.contains(&weak));
    if known != disabled {
        cx.update_default_global(|Inert(views), _| {
            views.retain(|view| view.upgrade().is_some() && *view != weak);
            if disabled {
                views.push(weak);
            }
        });
    }
    if !disabled || !view.contains_focused(window, cx) {
        return;
    }
    window.defer(cx, |window, cx| {
        let back = window.modifiers().shift;
        let mut passed: Vec<FocusHandle> = Vec::new();
        while Inert::holds_focus(window, cx) {
            let at = window.focused(cx);
            match at {
                Some(at) if !passed.contains(&at) => passed.push(at),
                _ => {
                    window.blur(cx);
                    return;
                }
            }
            if back {
                window.focus_prev(cx);
            } else {
                window.focus_next(cx);
            }
        }
    });
}
