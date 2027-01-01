//! A dialog's button row whose buttons have their width from the row, not from their labels:
//! equal shares (`dialog.button_row_shares` `Equal`) and a column (`dialog.button_row_most`).

use native_theme_egui::convert::clamp_length;
use native_theme_egui::native_theme::{DialogButtonRole, DialogButtonShares, ResolvedTheme};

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
        let Some(DialogButtonShares::Equal { least }) = r?.dialog.button_row_shares else {
            return None;
        };
        let least = usize::try_from(least).unwrap_or(usize::MAX);
        let count = u16::try_from(buttons.max(least).max(1)).unwrap_or(u16::MAX);
        Some(Self { count, gap })
    }

    /// A column's: each of its buttons is as wide as the row.
    pub(super) const COLUMN: Self = Self { count: 1, gap: 0.0 };

    fn gaps(self) -> f32 {
        self.gap * f32::from(self.count.saturating_sub(1))
    }

    /// One share of a row `width` wide.
    pub(super) fn each(self, width: f32) -> f32 {
        clamp_length((width - self.gaps()) / f32::from(self.count))
    }

    /// The width of a row whose widest button is `widest` by its label.
    pub(super) fn natural(self, widest: f32) -> f32 {
        widest * f32::from(self.count) + self.gaps()
    }
}

/// Whether `buttons` are more than the theme lets stand side by side.
pub(super) fn is_column(r: Option<&ResolvedTheme>, buttons: usize) -> bool {
    let most = r.and_then(|r| r.dialog.button_row_most);
    most.is_some_and(|most| usize::try_from(most).is_ok_and(|most| buttons > most))
}

/// Where a button of `role` stands in a column: the accepting ones on top, the rejecting ones
/// last, every other one between them.
pub(super) fn rank(role: DialogButtonRole) -> u8 {
    match role {
        DialogButtonRole::Accept => 0,
        DialogButtonRole::Reject => 2,
        _ => 1,
    }
}
