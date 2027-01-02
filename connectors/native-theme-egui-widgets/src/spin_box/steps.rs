//! What a key, an arrow and a notch of the wheel do to a number field, by the theme's
//! `input.interaction`.

use native_theme_egui::egui::{self, Key};
use native_theme_egui::native_theme::{InputInteraction, ResolvedTheme};

use crate::field;

/// The steps Page Up and Page Down go (kde-more.md K243, gnome-rows.md GN-83.21), and one step
/// with Ctrl in Qt's field (K243: Ctrl with Up or Down 10).
const PAGE: f64 = 10.0;

/// How often GTK's spin button goes by one step first: a held arrow (gnome-rows.md GN-84.11)
/// and a held key (GN-84.12).
const ONES_OF_AN_ARROW: u32 = 8;
const ONES_OF_A_KEY: u32 = 6;

/// The size it goes by next, how often by each from there on, and the size it grows to (GN-84.11,
/// GN-84.12: six times each of 2 to 9, then 10).
const SECOND: f64 = 2.0;
const TIMES_EACH: u32 = 6;
const LARGEST: f64 = 10.0;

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
    /// `NumberBox`'s, `WinUiTextBox` (windows.md E62 to E66).
    WinUi,
}

/// How far a field is asked to go, up above zero.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Amount {
    /// In steps.
    pub(super) steps: f64,
    /// In large steps, which WinUI's pages are ([`super::SpinBox::large_step`]).
    pub(super) large: f64,
    /// To the range's end on its side of zero, before the steps.
    pub(super) end: f64,
}

impl Amount {
    pub(super) fn steps(steps: f64) -> Self {
        Self {
            steps,
            ..Self::default()
        }
    }

    /// As far to the side `sign` is on.
    pub(super) fn towards(self, sign: f64) -> Self {
        Self {
            steps: sign * self.steps,
            large: sign * self.large,
            end: sign * self.end,
        }
    }

    /// To the range's greatest number where `up` is above zero, to its smallest below it.
    fn to_end(up: f64) -> Self {
        Self {
            end: up,
            ..Self::default()
        }
    }

    /// This one and `other` after it.
    pub(super) fn then(self, other: Self) -> Self {
        // what goes to an end goes there from anywhere
        if other.end != 0.0 {
            return other;
        }
        Self {
            steps: self.steps + other.steps,
            large: self.large + other.large,
            end: self.end,
        }
    }
}

/// What a step leaves selected in the field's text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum After {
    /// What was, no source reading more.
    Kept,
    /// The number (K243).
    All,
    /// Nothing, the caret at the text's end (E63).
    CaretAtEnd,
    /// Nothing, the caret before the text (gnome-rows.md GN-89.27).
    CaretAtStart,
}

impl Steps {
    pub(super) fn of(r: &ResolvedTheme) -> Self {
        match r.input.interaction {
            Some(InputInteraction::QLineEdit) => Self::Qt,
            Some(InputInteraction::GtkEntry) => Self::Gtk,
            Some(InputInteraction::WinUiTextBox) => Self::WinUi,
            _ => Self::Stock,
        }
    }

    /// How far `key` pressed with `modifiers` goes, `logo` the Windows key held too, held for
    /// `repeats` of it; `None` where the key is not the field's and goes on.
    pub(super) fn of_key(
        self,
        key: Key,
        modifiers: egui::Modifiers,
        logo: bool,
        repeats: u32,
    ) -> Option<Amount> {
        let (answers, page) = match self {
            // as `count_and_consume_key(Modifiers::NONE, ...)` in egui's `DragValue`
            Self::Stock => (modifiers.matches_logically(egui::Modifiers::NONE), None),
            Self::Qt => (true, Some([PAGE, 0.0])),
            // GN-89.28: no step with Alt, Shift, the Windows key or Ctrl, and with Ctrl alone the
            // page keys go to the range's ends
            Self::Gtk => {
                if modifiers.ctrl && !(modifiers.alt || modifiers.shift || logo) {
                    return match key {
                        Key::PageUp => Some(Amount::to_end(1.0)),
                        Key::PageDown => Some(Amount::to_end(-1.0)),
                        _ => None,
                    };
                }
                (!(modifiers.any() || logo), Some([PAGE, 0.0]))
            }
            Self::WinUi => (true, Some([0.0, 1.0])),
        };
        let one = match self {
            Self::Gtk => grown(repeats, ONES_OF_A_KEY),
            _ => self.one(modifiers.ctrl),
        };
        let ([steps, large], sign) = match key {
            _ if !answers => return None,
            Key::ArrowUp => ([one, 0.0], 1.0),
            Key::ArrowDown => ([one, 0.0], -1.0),
            Key::PageUp => (page?, 1.0),
            Key::PageDown => (page?, -1.0),
            _ => return None,
        };
        Some(Amount {
            steps: sign * steps,
            large: sign * large,
            ..Amount::default()
        })
    }

    /// How far a press of the middle button on the arrow up goes, and how far a release of the
    /// secondary one: a page and to the range's end under GTK's model (GN-89.28).
    pub(super) fn of_other_buttons(self) -> Option<[Amount; 2]> {
        (self == Self::Gtk).then(|| [Amount::steps(PAGE), Amount::to_end(1.0)])
    }

    /// The steps one press on an arrow or one notch of the wheel goes, with Ctrl held or not.
    pub(super) fn one(self, ctrl: bool) -> f64 {
        if self == Self::Qt && ctrl { PAGE } else { 1.0 }
    }

    /// The steps a held arrow goes that has gone `made` times.
    pub(super) fn of_held_arrow(self, made: u32) -> f64 {
        if self == Self::Gtk {
            grown(made, ONES_OF_AN_ARROW)
        } else {
            1.0
        }
    }

    /// Whether a held arrow rests while the pointer is off it and goes on as it comes back
    /// (E65), where else it stops there, and steps the other way over the other arrow (K1076).
    pub(super) fn rests_off_the_arrow(self) -> bool {
        self == Self::WinUi
    }

    /// Whether the wheel steps once an event, whatever its size, and with the focus alone (E66).
    pub(super) fn one_a_wheel_event(self) -> bool {
        self == Self::WinUi
    }

    /// Whether typed text is left alone until a step, Enter or the focus leaving reads it (E62,
    /// E64; GN-89.29).
    pub(super) fn reads_when_done(self) -> bool {
        matches!(self, Self::WinUi | Self::Gtk)
    }

    /// Whether the whole text is selected however the focus comes, and Enter and Escape are the
    /// field's at their release (E64).
    pub(super) fn is_number_box(self) -> bool {
        self == Self::WinUi
    }

    /// Whether the whole text is selected as Tab or Shift+Tab gives the focus, and Enter leaves
    /// it (GN-89.29).
    pub(super) fn is_spin_button(self) -> bool {
        self == Self::Gtk
    }

    /// Whether a press on an arrow gives the field the focus (K243, GN-23).
    pub(super) fn arrow_focuses(self) -> bool {
        matches!(self, Self::Qt | Self::Gtk)
    }

    /// Whether a press on an arrow, with any button, leaves the focus in the field that has it
    /// (E148), from which egui takes it as by a click outside.
    pub(super) fn arrow_keeps_focus(self) -> bool {
        self == Self::WinUi
    }

    pub(super) fn after(self) -> After {
        match self {
            Self::Qt => After::All,
            Self::WinUi => After::CaretAtEnd,
            Self::Gtk => After::CaretAtStart,
            Self::Stock => After::Kept,
        }
    }

    /// Whether the field keeps the focus at Escape under `r`: a text field's rule, and the number
    /// box's, which takes the key (E64).
    pub(super) fn keeps_escape(self, r: &ResolvedTheme) -> bool {
        self == Self::WinUi || field::keeps_escape(r)
    }
}

/// The steps GTK's held spin button goes that has gone `made` times, the first `ones` by one.
fn grown(made: u32, ones: u32) -> f64 {
    match made.checked_sub(ones) {
        None => 1.0,
        Some(past) => (SECOND + (f64::from(past) / f64::from(TIMES_EACH)).floor()).min(LARGEST),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The steps of a hold add up to what was read: 622 after 91 of them by the arrow (GN-84.11),
    /// 580 after 85 by the key (GN-84.12); under the other models each is one.
    #[test]
    fn a_held_step_grows_as_gtks() {
        let arrow = |made| Steps::Gtk.of_held_arrow(made);
        assert_eq!((0..91).map(arrow).sum::<f64>(), 622.0);
        let key = |repeats| {
            let up = Steps::Gtk.of_key(Key::ArrowUp, egui::Modifiers::NONE, false, repeats);
            up.map_or(f64::NAN, |amount| amount.steps)
        };
        assert_eq!((0..85).map(key).sum::<f64>(), 580.0);
        for rule in [Steps::Stock, Steps::Qt, Steps::WinUi] {
            assert_eq!(rule.of_held_arrow(90), 1.0, "{rule:?}");
            let up = rule.of_key(Key::ArrowUp, egui::Modifiers::NONE, false, 90);
            assert_eq!(up, Some(Amount::steps(1.0)), "{rule:?}");
        }
    }
}
