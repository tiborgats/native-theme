//! How a dialog's buttons stand along its footer, and where they have no
//! room beside one another (`dialog.button_row_stacks`,
//! `dialog.button_row_shares`, `dialog.button_row_most`).

use gpui::{
    AnyElement, App, Div, ParentElement as _, Pixels, Styled as _, Window, div,
    prelude::FluentBuilder as _, px, relative,
};
use gpui_base::{LayoutDirection, LogicalStyledExt as _};
use native_theme::{DialogButtonAlign, DialogButtonRole, DialogButtonShares, DialogWidget};

use super::button_shares::{Shares, Stand};

/// How the buttons stand where one row has no room for them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Narrow {
    /// In as many rows as they need, each whole.
    Rows,
    /// Each in a row of its own (`dialog.button_row_stacks` `true`).
    Stacked,
    /// In the one row, each at most an equal share of it
    /// (`dialog.button_row_shares` `EqualUpToNatural`, kde-more.md K1070):
    /// what a narrower one leaves goes to no other, and none has a least
    /// width.
    Shares,
    /// Each as wide as its part of the row at every width
    /// ([`super::button_shares`]).
    Even(Stand),
}

impl Narrow {
    /// What the theme states of a row with an action of the application's
    /// own among its buttons (`acts`) or without one. Such an action never
    /// narrows (K1070), so its row takes as many rows as it needs, but for
    /// one in equal shares, where every button has the width of its share.
    pub(super) fn of(d: &DialogWidget, acts: bool) -> Self {
        match (d.button_row_stacks, d.button_row_shares) {
            (stacks, Some(DialogButtonShares::Equal { least })) => Self::Even(Stand::Row {
                least,
                stacks: stacks == Some(true),
            }),
            (Some(true), _) => Self::Stacked,
            (_, Some(DialogButtonShares::EqualUpToNatural)) if !acts => Self::Shares,
            _ => Self::Rows,
        }
    }
}

/// The places of a row's buttons, by their `(number, role)`s in the
/// application's order, in a column from its top down: the first accepting
/// one, the others in the application's order, the first rejecting one
/// (`dialog.button_row_most`).
pub(super) fn column(buttons: &[(usize, DialogButtonRole)]) -> Vec<usize> {
    let first = |wanted: DialogButtonRole| {
        let of_role = buttons.iter().filter(|(_, role)| *role == wanted);
        of_role.map(|(number, _)| *number).min()
    };
    let (accept, reject) = (
        first(DialogButtonRole::Accept),
        first(DialogButtonRole::Reject),
    );
    let rank = |number: usize| match Some(number) {
        number if number == accept => 0,
        number if number == reject => 2,
        _ => 1,
    };
    let mut places: Vec<(u8, usize, usize)> = (buttons.iter().enumerate())
        .map(|(at, (number, _))| (rank(*number), *number, at))
        .collect();
    places.sort_unstable();
    places.into_iter().map(|(_, _, at)| at).collect()
}

/// `buttons`, apart by the first of `gaps` at the end of the footer `align`
/// names in the reading direction: the trailing end where unstated, and for
/// an end this crate does not know; as `narrow` says where they have no
/// room, one above another by the second of `gaps`, in the order `column`
/// where each is as wide as the row ([`column()`]).
pub(super) fn laid(
    buttons: Vec<AnyElement>,
    (narrow, align): (Narrow, Option<DialogButtonAlign>),
    gaps @ [gap, _]: [Pixels; 2],
    column: Vec<usize>,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let row = div()
        .flex_row_dir(cx)
        .flex_grow(1.)
        .min_w_0()
        .items_center();
    let row = match align {
        Some(DialogButtonAlign::Start) => row.justify_flex_start(),
        Some(DialogButtonAlign::Center) => row.justify_center(),
        _ => row.justify_flex_end(),
    };
    match narrow {
        Narrow::Rows => row.flex_wrap().gap(gap).children(buttons),
        Narrow::Shares => {
            let rtl = LayoutDirection::global(cx).is_rtl();
            // Each holder ends in the gap, the last one's past the row's
            // end: an equal part of the row with it is then the share and
            // the gap, `(W + gap) / n = (W − gap × (n − 1)) / n + gap`.
            let count = buttons.iter().fold(0.0, |n: f32, _| n + 1.0);
            let past = px(0.0) - gap;
            row.map(|row| if rtl { row.ml(past) } else { row.mr(past) })
                .children(buttons.into_iter().map(|button| {
                    div()
                        .flex_none()
                        .min_w_0()
                        .max_w(relative(1.0 / count))
                        .map(|held| if rtl { held.pl(gap) } else { held.pr(gap) })
                        .child(button)
                }))
        }
        Narrow::Stacked => stacked(buttons, (align, gaps), row, window, cx),
        Narrow::Even(stand) => row.child(Shares::new(buttons, column, stand, gaps.map(f32::from))),
    }
}

/// `buttons` in `row` and, where the frame before had no room for them
/// there, one under another.
fn stacked(
    buttons: Vec<AnyElement>,
    (align, [gap, above]): (Option<DialogButtonAlign>, [Pixels; 2]),
    row: Div,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    // How wide the one row would be, while it has no room.
    let over = window.use_keyed_state("native-dialog-button-rows", cx, |_, _| None::<Pixels>);
    let wide = *over.read(cx);
    let count = buttons.len();
    let rtl = LayoutDirection::global(cx).is_rtl();
    let whole = match wide {
        None => row.gap(gap).children(buttons),
        Some(wide) => div()
            .flex()
            .flex_col()
            .flex_grow(1.)
            .min_w_0()
            .gap(above)
            .map(|column| match align {
                Some(DialogButtonAlign::Center) => column.items_center(),
                Some(DialogButtonAlign::Start) if !rtl => column.items_start(),
                Some(DialogButtonAlign::Start) => column.items_end(),
                _ if rtl => column.items_start(),
                _ => column.items_end(),
            })
            .children(buttons)
            // The dialog stays as wide as the one row makes it.
            .child(div().flex_none().h_0().w(wide).mt(px(0.0) - above)),
    };
    whole
        .relative()
        // The row's own box, the last of the bounds told.
        .child(div().absolute().inset_0())
        .on_children_prepainted(move |bounds, window, cx| {
            let Some((room, buttons)) = bounds.split_last() else {
                return;
            };
            let gaps = (1..count).fold(0.0, |sum: f32, _| sum + f32::from(gap));
            let widths = (buttons.iter().take(count)).map(|button| f32::from(button.size.width));
            let wide = widths.fold(gaps, |sum, width| sum + width);
            // Half a logical pixel for the boxes' own device pixels.
            let next = (wide > f32::from(room.size.width) + 0.5).then_some(px(wide));
            if *over.read(cx) != next {
                let over = over.clone();
                window.defer(cx, move |_, cx| {
                    over.update(cx, |over, cx| {
                        *over = next;
                        cx.notify();
                    });
                });
            }
        })
}
