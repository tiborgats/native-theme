//! The keys of a view of rows as WinUI's `ListView` and `NavigationView`
//! have them (windows.md E36 to E39, E43, E45 to E47, E109, E117, E118). A key
//! those rows do not name goes on.

use iced_core::keyboard::key::Named;
use iced_core::keyboard::{self, Modifiers};
use iced_core::{Event, Rectangle};

use super::{Act, Laid, Rule};
use crate::scale::WHOLE;
use crate::widgets::rows::{Keys, Move, enabled_target, is_disabled, key_move};
use crate::widgets::selection::{Change, is_select_all};

/// What `event` does in a view under `rule` whose rows lie as `laid` says,
/// the row at `from` current.
pub(super) fn act(
    rule: Rule,
    event: &Event,
    from: Option<usize>,
    laid: &Laid<'_>,
    disabled: &[bool],
) -> Act {
    let Event::Keyboard(keyboard::Event::KeyPressed {
        key,
        modifiers,
        repeat,
        ..
    }) = event
    else {
        return Act::PassOn;
    };
    let side_bar = rule == Rule::WinSideBar;
    if !side_bar && laid.several && is_select_all(event) {
        return Act::Every(Change::AllOrNone);
    }
    let keyboard::Key::Named(named) = *key else {
        return Act::PassOn;
    };
    // Shift does nothing of its own where one row is selected (E109).
    let modifiers = if side_bar || laid.several {
        *modifiers
    } else {
        modifiers.difference(Modifiers::SHIFT)
    };
    let plain = modifiers.is_empty();
    let (control, shift) = (modifiers.control(), modifiers.shift());
    let focused = from.filter(|row| !is_disabled(disabled, *row));
    match named {
        Named::Enter | Named::Space if plain && side_bar && *repeat => Act::Stay,
        Named::Enter | Named::Space if plain => focused.map_or(Act::PassOn, Act::To),
        // Shift selects the range, as with a click (E118); it is held here
        // over several rows alone.
        Named::Enter | Named::Space
            if !side_bar
                && shift
                && modifiers
                    .difference(Modifiers::CTRL | Modifiers::SHIFT)
                    .is_empty() =>
        {
            focused.map_or(Act::PassOn, |row| Act::Range(row, control))
        }
        Named::Space if !side_bar && modifiers == Modifiers::CTRL => {
            focused.map_or(Act::PassOn, Act::Toggle)
        }
        Named::ArrowDown | Named::ArrowUp | Named::Home | Named::End if side_bar => {
            (reached(named, from, laid, disabled))
                .filter(|_| plain)
                .map_or(Act::PassOn, Act::Focus)
        }
        Named::ArrowDown
        | Named::ArrowUp
        | Named::Home
        | Named::End
        | Named::PageDown
        | Named::PageUp
            if !side_bar
                && (modifiers.difference(Modifiers::CTRL | Modifiers::SHIFT)).is_empty() =>
        {
            match reached(named, from, laid, disabled) {
                Some(row) if shift => Act::Range(row, control),
                Some(row) if control => Act::Focus(row),
                Some(row) => Act::To(row),
                None => Act::Rest(matches!(
                    named,
                    Named::ArrowDown | Named::End | Named::PageDown
                )),
            }
        }
        _ => Act::PassOn,
    }
}

/// The row `named` goes to from the row at `from`, disabled rows passed
/// over and nothing wrapping; none at an end.
fn reached(named: Named, from: Option<usize>, laid: &Laid<'_>, disabled: &[bool]) -> Option<usize> {
    if let (Named::PageDown | Named::PageUp, Some(from), Some(view)) = (named, from, laid.view) {
        return paged(named, from, (laid.rows, view), disabled);
    }
    let page = laid.view.map(|view| view.height);
    let key = (named, false);
    match key_move(
        key,
        Keys::List,
        from,
        (laid.rows, page, 0.0),
        disabled,
        false,
    ) {
        Move::To(row) => Some(row),
        Move::Pass | Move::Stay => None,
    }
}

/// The row a page key goes to (E37): the last row wholly shown in `view`,
/// or the first for Page Up; where the focus is there or past it, the one
/// wholly shown a page on; at least the next row.
fn paged(
    named: Named,
    from: usize,
    (rows, view): (&[Rectangle], Rectangle),
    disabled: &[bool],
) -> Option<usize> {
    let down = named == Named::PageDown;
    let last = rows.len().checked_sub(1)?;
    let past = |row: &usize| if down { *row > from } else { *row < from };
    let shown = |on: f32| {
        if down {
            let foot = view.y + view.height + on + WHOLE;
            rows.iter().rposition(|row| row.y + row.height <= foot)
        } else {
            let top = view.y - on - WHOLE;
            rows.iter().position(|row| row.y >= top)
        }
    };
    let next = if down {
        from.saturating_add(1).min(last)
    } else {
        from.saturating_sub(1)
    };
    let target = (shown(0.0).filter(past))
        .or_else(|| shown(view.height).filter(past))
        .unwrap_or(next);
    let enabled = |row: &usize| !is_disabled(disabled, *row);
    enabled_target(named, target, Some(from), rows.len(), disabled)
        .filter(past)
        .or_else(|| {
            if down {
                (target..=last).find(enabled)
            } else {
                (0..=target).rev().find(enabled)
            }
        })
        .filter(past)
}

/// The span from the content's top a page key shows with the row it went
/// to, at `row`: none where the view shows the row already; the page below
/// the view, or above it, where the row lies in that (E37: "the view
/// scrolls one page"); else none, the row then shown by itself.
pub(super) fn page_span(event: &Event, row: Rectangle, laid: &Laid<'_>) -> Option<(f32, f32)> {
    let Event::Keyboard(keyboard::Event::KeyPressed {
        key: keyboard::Key::Named(named @ (Named::PageDown | Named::PageUp)),
        ..
    }) = event
    else {
        return None;
    };
    let view = laid.view?;
    let holds = |top: f32| row.y >= top - WHOLE && row.y + row.height <= top + view.height + WHOLE;
    let content = laid.content;
    let top = if *named == Named::PageDown {
        (view.y + view.height).min(content.y + content.height - view.height)
    } else {
        view.y - view.height
    };
    let top = top.max(content.y);
    (!holds(view.y) && holds(top)).then_some((top - content.y, top + view.height - content.y))
}
