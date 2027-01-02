//! How a dialog's buttons stand along its footer, and where they have no
//! room beside one another (`dialog.button_row_stacks`,
//! `dialog.button_row_shares`, `dialog.button_row_max`); and the fill under
//! them, `dialog.button_row` (docs/platform-facts.md §2.9: WinUI's
//! `ContentDialog`'s command space).

use gpui::{
    AnyElement, App, Div, ElementId, IntoElement as _, ParentElement as _, Pixels, Styled as _,
    Window, div, prelude::FluentBuilder as _, px, relative,
};
use gpui_base::{LayoutDirection, LogicalStyledExt as _};
use native_theme::{
    CornerRadius, DialogButtonAlign, DialogButtonRole, DialogButtonShares, DialogWidget,
    PartStated, PartStyle,
};

use super::button_shares::{Shares, Stand};
use crate::Mapped;
use crate::widgets::frame::Ground;
use crate::widgets::lengths::minus;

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
            (stacks, Some(DialogButtonShares::Equal { min_shares })) => Self::Even(Stand::Row {
                least: min_shares,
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
/// (`dialog.button_row_max`).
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

/// The space between two of a dialog's buttons.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Gaps {
    /// Of two beside each other.
    pub(super) beside: Pixels,
    /// Of two above each other.
    pub(super) above: Pixels,
    /// The one before the rejecting button of a column, by its place in the
    /// row's order, where that is its own
    /// (`dialog.button_stack_cancel_gap`).
    pub(super) cancel: Option<(usize, Pixels)>,
}

impl Gaps {
    /// The place of the button of the cancel role in a row of `buttons`, by
    /// their `(number, role)`s in the row's order: the one [`column()`] puts
    /// lowest; `None` where there is none or the column has fewer than three
    /// buttons.
    pub(super) fn cancel_of(buttons: &[(usize, DialogButtonRole)]) -> Option<usize> {
        (buttons.iter().enumerate())
            .filter(|(_, (_, role))| *role == DialogButtonRole::Reject)
            .min_by_key(|(_, (number, _))| *number)
            .map(|(at, _)| at)
            .filter(|_| buttons.len() >= 3)
    }
}

/// `buttons`, apart by `gaps` at the end of the footer `align` names in the
/// reading direction: the trailing end where unstated, and for an end this
/// crate does not know; as `narrow` says where they have no room, one above
/// another in the order `column` where each is as wide as the row
/// ([`column()`]). `dialog` is the id of theirs, which two dialogs open at
/// once tell apart by.
pub(super) fn laid(
    dialog: &ElementId,
    buttons: Vec<AnyElement>,
    (narrow, align): (Narrow, Option<DialogButtonAlign>),
    gaps: Gaps,
    column: Vec<usize>,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let gap = gaps.beside;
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
            let past = minus(px(0.0), gap);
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
        Narrow::Stacked => stacked(dialog, buttons, (align, gaps), row, window, cx),
        Narrow::Even(stand) => {
            let apart = gaps.cancel.map(|(at, own)| (at, f32::from(own)));
            let gaps = [gaps.beside, gaps.above].map(f32::from);
            row.child(Shares::new(buttons, column, stand, (gaps, apart)))
        }
    }
}

/// `buttons` in `row` and, where the frame before had no room for them
/// there, one under another.
fn stacked(
    dialog: &ElementId,
    buttons: Vec<AnyElement>,
    (align, gaps): (Option<DialogButtonAlign>, Gaps),
    row: Div,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let Gaps {
        beside: gap,
        above,
        cancel,
    } = gaps;
    // How wide the one row would be, while it has no room. The dialog's own
    // element, whose id would set its state apart, is not made yet.
    let key = (dialog.clone(), "button-rows");
    let over = window.use_keyed_state(key, cx, |_, _| None::<Pixels>);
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
            .children(buttons.into_iter().enumerate().map(|(at, button)| {
                match cancel.filter(|(apart, _)| *apart == at && at > 0) {
                    Some((_, own)) => div()
                        .flex_none()
                        .mt(minus(own, above))
                        .child(button)
                        .into_any_element(),
                    None => button,
                }
            }))
            // The dialog stays as wide as the one row makes it.
            .child(div().flex_none().h_0().w(wide).mt(minus(px(0.0), above))),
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

/// What `row` draws over `panel`'s fill: its own, its lower corners the
/// panel's inside a line `bands` wide (top, right, bottom, left); `None`
/// where the theme states no fill for the row.
///
/// # Errors
///
/// [`Unmapped`](crate::Unmapped) where the theme states a fill or the panel
/// corners gpui cannot draw.
pub(super) fn ground(
    row: &PartStyle,
    panel: &PartStyle,
    bands: [f32; 4],
) -> Mapped<Option<Ground>> {
    if !row.stated.contains(PartStated::FILL) {
        return Ok(None);
    }
    let mut part = PartStyle::default();
    part.fill = row.fill.clone();
    part.opacity = row.opacity;
    part.stated |= PartStated::FILL;
    if panel.stated.contains(PartStated::CORNERS) {
        let [_, _, bottom_right, bottom_left] =
            crate::widgets::ring_corners(&panel.corners, "dialog.panel.corners")?;
        let [_, right, bottom, left] = bands;
        part.corners = panel.corners;
        part.corners.radius = CornerRadius::PerCorner {
            top_left: 0.0,
            top_right: 0.0,
            bottom_right: (bottom_right - bottom.max(right)).max(0.0),
            bottom_left: (bottom_left - bottom.max(left)).max(0.0),
        };
        part.stated |= PartStated::CORNERS;
    }
    Ground::of(&part, "dialog.button_row")
}
