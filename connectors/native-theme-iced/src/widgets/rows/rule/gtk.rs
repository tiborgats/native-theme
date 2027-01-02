//! The keys of a view of rows as GTK's `GtkListBox`, libadwaita's
//! `AdwSidebar` and GTK's `GtkListView` and `GtkColumnView` have them
//! (gnome-rows.md GN-29, GN-83.19, GN-89.1 to GN-89.7, GN-89.13). A key those
//! rows do not name goes on, and a disabled row is passed over.

use iced_core::Event;
use iced_core::keyboard::key::Named;
use iced_core::keyboard::{self, Modifiers};

use super::{Act, Laid, Rule};
use crate::widgets::rows::{Keys, Move, is_disabled, key_move};
use crate::widgets::selection::{Change, is_select_all, is_select_none};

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
    let view = rule == Rule::GtkView;
    let several = view && laid.several;
    if several && is_select_all(event) {
        return Act::Every(Change::All);
    }
    if several && is_select_none(event) {
        return Act::Every(Change::Nothing);
    }
    let keyboard::Key::Named(named) = *key else {
        return Act::PassOn;
    };
    let (control, shift) = (modifiers.control(), modifiers.shift());
    if !(modifiers.difference(Modifiers::CTRL | Modifiers::SHIFT)).is_empty() {
        return Act::PassOn;
    }
    let page = laid.view.map(|view| view.height);
    let to = |named: Named| {
        let key = (named, false);
        key_move(
            key,
            Keys::List,
            from,
            (laid.rows, page, 0.0),
            disabled,
            false,
        )
    };
    let enabled = |row: &usize| !is_disabled(disabled, *row);
    let focused = |act: fn(usize) -> Act| from.filter(enabled).map_or(Act::PassOn, act);
    // Held on, the key is no further press: the choice turned over stays so.
    let turned = || match focused(Act::Toggle) {
        Act::Toggle(_) if *repeat => Act::Stay,
        act => act,
    };
    // Whether no row not disabled follows the current one, or comes before.
    let ends = |down: bool| {
        let at = from.unwrap_or_default();
        let mut rows = if down {
            at.saturating_add(1)..laid.rows.len()
        } else {
            0..at
        };
        !rows.any(|row| enabled(&row))
    };
    match named {
        // GN-89.7, GN-89.13: from the last row, and the first, it leaves.
        Named::Tab if control || rule == Rule::GtkSideBar => Act::PassOn,
        Named::Tab => match to(if shift {
            Named::ArrowUp
        } else {
            Named::ArrowDown
        }) {
            Move::To(row) if view => Act::Focus(row),
            Move::To(row) => Act::To(row),
            Move::Pass | Move::Stay => Act::PassOn,
        },
        // Control with Shift is a list or column view's Shift and a list
        // box's Control (GN-89.3); a side bar's was not read.
        Named::ArrowDown
        | Named::ArrowUp
        | Named::Home
        | Named::End
        | Named::PageDown
        | Named::PageUp
            if rule != Rule::GtkSideBar || !(control && shift) =>
        {
            match to(named) {
                Move::Pass => Act::PassOn,
                // GN-89.1, GN-89.13.
                Move::Stay if rule == Rule::GtkSideBar => match named {
                    Named::ArrowDown | Named::PageDown if ends(true) => Act::Leave(true),
                    Named::ArrowUp | Named::PageUp if ends(false) => Act::Leave(false),
                    _ => Act::Stay,
                },
                Move::Stay => Act::Stay,
                Move::To(row) if several && shift => Act::Range(row, false),
                Move::To(row) if control && !(shift && view) => Act::Focus(row),
                Move::To(row) => Act::To(row),
            }
        }
        // GN-89.4, GN-89.5, GN-89.13: a list or column view's Return only
        // activates, which no message of the crate's tells.
        Named::Space if !shift => match rule {
            _ if several => turned(),
            Rule::GtkList if control => turned(),
            _ => focused(Act::Select),
        },
        // A list or column view's Shift+Space, with Control too, turns none
        // over (GN-89.4); a list box's goes on.
        Named::Space if view => focused(Act::Select),
        Named::Enter if !shift && !control && !view => focused(Act::Select),
        _ => Act::PassOn,
    }
}
