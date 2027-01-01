//! What a key, an arrow and a notch of the wheel do to a number field, by the theme's
//! `input.interaction`.

use native_theme_egui::egui;
use native_theme_egui::native_theme::{InputInteraction, ResolvedTheme};

use crate::field;

/// The steps Page Up and Page Down go (kde-more.md K243, gnome-rows.md GN-83.21), and one step
/// with Ctrl in Qt's field (K243: Ctrl with Up or Down 10).
const PAGE: f64 = 10.0;

/// Whose number field it is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Steps {
    /// egui's `DragValue`'s: where the theme states no interaction, or one whose number field's
    /// keys no source reads (`NsTextField`).
    #[default]
    Stock,
    /// `QSpinBox`'s, `QLineEdit` (K243).
    Qt,
    /// `GtkSpinButton`'s, `GtkEntry` (GN-23, GN-83.21).
    Gtk,
}

impl Steps {
    pub(super) fn of(r: &ResolvedTheme) -> Self {
        match r.input.interaction {
            Some(InputInteraction::QLineEdit) => Self::Qt,
            Some(InputInteraction::GtkEntry) => Self::Gtk,
            _ => Self::Stock,
        }
    }

    /// The steps `key` pressed with `modifiers` goes, up above zero; `None` where the key is not
    /// the field's and goes on.
    pub(super) fn of_key(self, key: egui::Key, modifiers: egui::Modifiers) -> Option<f64> {
        let (answers, pages) = match self {
            // as `count_and_consume_key(Modifiers::NONE, ...)` in egui's `DragValue`
            Self::Stock => (modifiers.matches_logically(egui::Modifiers::NONE), false),
            Self::Qt => (true, true),
            Self::Gtk => (!(modifiers.ctrl || modifiers.shift), true),
        };
        let one = self.one(modifiers.ctrl);
        match key {
            _ if !answers => None,
            egui::Key::ArrowUp => Some(one),
            egui::Key::ArrowDown => Some(-one),
            egui::Key::PageUp if pages => Some(PAGE),
            egui::Key::PageDown if pages => Some(-PAGE),
            _ => None,
        }
    }

    /// The steps one press on an arrow or one notch of the wheel goes, with Ctrl held or not.
    pub(super) fn one(self, ctrl: bool) -> f64 {
        if self == Self::Qt && ctrl { PAGE } else { 1.0 }
    }

    /// Whether a press on an arrow gives the field the focus (K243, GN-23).
    pub(super) fn arrow_focuses(self) -> bool {
        self != Self::Stock
    }

    /// Whether every step selects the number (K243).
    pub(super) fn selects(self) -> bool {
        self == Self::Qt
    }

    /// Whether the field keeps the focus at Escape under `r`, the key passed on: a text field's
    /// rule, and GTK's spin button's (GN-23).
    pub(super) fn keeps_escape(self, r: &ResolvedTheme) -> bool {
        self == Self::Gtk || field::keeps_escape(r)
    }
}
