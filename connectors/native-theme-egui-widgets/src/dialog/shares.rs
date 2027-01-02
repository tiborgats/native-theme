//! A dialog's button row whose buttons have their width from the row, not from their labels:
//! equal shares (`dialog.button_row_shares` `Equal`) and a column (`dialog.button_row_max`).

use native_theme_egui::convert::clamp_length;
use native_theme_egui::native_theme::{DialogButtonRole, DialogButtonShares, ResolvedTheme};

use crate::scope;

/// How many equal widths the row is divided into, and the gap between two of them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Shares {
    count: u16,
    gap: f32,
}

impl Shares {
    /// Those of a row of `buttons` under `r`, `gap` apart; `None` where the theme states no equal
    /// ones.
    pub(super) fn of(r: Option<&ResolvedTheme>, buttons: usize, gap: f32) -> Option<Self> {
        let Some(DialogButtonShares::Equal { min_shares }) = r?.dialog.button_row_shares else {
            return None;
        };
        let least = usize::try_from(min_shares).unwrap_or(usize::MAX);
        let count = u16::try_from(buttons.max(least).max(1)).unwrap_or(u16::MAX);
        Some(Self { count, gap })
    }

    /// The widths of a row's buttons, `owns` what each needs, the first read first, in a row
    /// `width` wide: each an equal share of what those before it leave, or what it needs where
    /// that is more (windows-rows.md W-39: 84.67, 89 and 80.33 in a row of 270), and no more than
    /// leaves those after it what they need. The shares no button has are the first ones. Where
    /// the row has no room for what they all need (not `fits`), its equal shares.
    pub(super) fn widths(self, owns: &[f32], width: f32, fits: bool) -> Vec<f32> {
        let gaps = self.gap * f32::from(self.count.saturating_sub(1));
        let mut left = clamp_length(width - gaps);
        if !fits {
            return vec![left / f32::from(self.count.max(1)); owns.len()];
        }
        let buttons = u16::try_from(owns.len()).unwrap_or(u16::MAX);
        let mut needed: f32 = owns.iter().sum();
        let mut slots = self.count;
        let mut given = |own: f32| {
            needed -= own;
            let share = left / f32::from(slots.max(1));
            let wide = share.min(left - needed).max(own);
            left -= wide;
            slots = slots.saturating_sub(1);
            wide
        };
        for _ in buttons..self.count {
            given(0.0);
        }
        owns.iter().map(|own| given(*own)).collect()
    }
}

/// Whether `buttons` are more than the theme lets stand side by side.
pub(super) fn is_column(r: Option<&ResolvedTheme>, buttons: usize) -> bool {
    let most = r.and_then(|r| r.dialog.button_row_max);
    most.is_some_and(|most| usize::try_from(most).is_ok_and(|most| buttons > most))
}

/// The fewest buttons of a column whose rejecting one has a space of its own before it
/// (`DialogWidget::button_stack_cancel_gap`).
const CANCEL_GAP_FROM: usize = 3;

/// The space before the rejecting button of a column of `buttons`; `None` where it is the one
/// between any two, as the theme states none or the column has too few.
pub(super) fn cancel_gap(r: Option<&ResolvedTheme>, buttons: usize) -> Option<f32> {
    r.and_then(|r| r.dialog.button_stack_cancel_gap)
        .and_then(scope::length)
        .filter(|_| buttons >= CANCEL_GAP_FROM)
}

/// Where a button of `role` stands in a column: the accepting ones on top, the rejecting ones
/// last, every other one between them.
pub(super) fn rank(role: DialogButtonRole) -> i8 {
    match role {
        DialogButtonRole::Accept => -1,
        DialogButtonRole::Reject => 1,
        _ => 0,
    }
}
