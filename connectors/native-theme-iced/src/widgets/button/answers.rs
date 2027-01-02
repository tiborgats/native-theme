//! How the button-like widgets answer the keyboard and the pointer: what
//! `button.interaction` and `button.takes_tab` state, asked by the button,
//! the check box, the radio button, the switch and the segment alike.

use iced_core::keyboard::key::{Code, Named, Physical};
use iced_core::{Event, keyboard};
use native_theme::{ButtonInteraction, ResolvedTheme};

use crate::focus_ring::Focus;

/// The `button.interaction` a widget runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AnswerRule {
    /// None stated: iced's own, the left button alone, no key and no focus.
    Toolkit,
    /// `QAbstractButton`.
    Qt,
    /// `GtkButton`.
    Gtk,
    /// `WinUiButton`.
    WinUi,
    /// `NsButton`: the pointer as iced's own and never the focus by it; the
    /// keys, which no source gives, as a tool button's that the Tab key
    /// reaches under no rule.
    Ns,
}

/// What a key's press does to the focused control.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum KeyPress {
    /// The control acts at once, and the release does nothing.
    Acts,
    /// The control is held down and acts at the key's release.
    Holds,
}

/// How the button-like widgets of a theme answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ButtonAnswers {
    pub(crate) rule: AnswerRule,
    /// `button.takes_tab`: whether the Tab key reaches them, as it does
    /// where the theme states nothing.
    tab: bool,
}

impl ButtonAnswers {
    /// What iced's own button answers.
    pub(crate) const TOOLKIT: Self = Self {
        rule: AnswerRule::Toolkit,
        tab: true,
    };

    pub(crate) fn of(r: &ResolvedTheme) -> Self {
        Self {
            rule: match r.button.interaction {
                Some(ButtonInteraction::QAbstractButton) => AnswerRule::Qt,
                Some(ButtonInteraction::GtkButton) => AnswerRule::Gtk,
                Some(ButtonInteraction::WinUiButton) => AnswerRule::WinUi,
                Some(ButtonInteraction::NsButton) => AnswerRule::Ns,
                _ => AnswerRule::Toolkit,
            },
            tab: takes_tab(r),
        }
    }

    /// An expander header's: Qt's where the theme states them (kde-more.md
    /// K928); no other rule was measured on one.
    pub(crate) fn of_header(r: &ResolvedTheme) -> Self {
        let own = Self::of(r);
        if own.rule == AnswerRule::Qt {
            own
        } else {
            Self::TOOLKIT
        }
    }

    /// Whether an enabled control can hold the focus.
    pub(crate) fn holds_focus(self) -> bool {
        self.rule != AnswerRule::Toolkit
    }

    /// Whether the Tab key reaches an enabled control.
    pub(crate) fn is_tab_stop(self) -> bool {
        self.holds_focus() && self.tab
    }

    /// Whether an enabled control hands `focus` to iced's focus operations:
    /// where the Tab key reaches it, and while it holds the focus a press
    /// gave it, so that Tab goes on from it and another control's focus
    /// takes its own away.
    pub(crate) fn reports(self, focus: Focus) -> bool {
        self.is_tab_stop() || (self.holds_focus() && focus.field)
    }

    /// Whether a left press gives a control but a switch the focus, and the
    /// control waits for the release over it; else the press gives none.
    pub(crate) fn press_focuses(self) -> bool {
        matches!(
            self.rule,
            AnswerRule::Qt | AnswerRule::Gtk | AnswerRule::WinUi
        )
    }

    /// Whether a left press gives a switch the focus: GTK's takes none
    /// (gnome-rows.md GN-89.25).
    pub(crate) fn press_focuses_a_switch(self) -> bool {
        matches!(self.rule, AnswerRule::Qt | AnswerRule::WinUi)
    }

    /// Whether a switch waits for the release; else, Qt's too, it changes at
    /// the press, as iced's own.
    pub(crate) fn switch_waits(self) -> bool {
        matches!(self.rule, AnswerRule::Gtk | AnswerRule::WinUi)
    }

    /// Whether a switch a key holds is drawn pressed: not WinUI's
    /// (`ButtonInteraction::WinUiButton`).
    pub(crate) fn key_presses_a_switch(self) -> bool {
        self.rule != AnswerRule::WinUi
    }

    /// What the press of `named` does to the focused control, `pushed` where
    /// it is a push button, a toggle button or a segment: Space and Select
    /// hold it under Qt's rule (Qt's `ButtonPressKeys`, as KDE's platform
    /// theme gives them, K177), Enter going on to the dialog's default
    /// button; Space and Return act under GTK's (gnome-rows.md GN-89.26);
    /// Space holds it under WinUI's, and Enter a `pushed` one. The keypad's
    /// Enter is `Enter` to iced. `None` for a key that is not the control's.
    pub(crate) fn key(self, named: Named, pushed: bool) -> Option<KeyPress> {
        match (self.rule, named) {
            (AnswerRule::Qt | AnswerRule::Ns, Named::Space | Named::Select)
            | (AnswerRule::WinUi, Named::Space) => Some(KeyPress::Holds),
            (AnswerRule::WinUi, Named::Enter) if pushed => Some(KeyPress::Holds),
            (AnswerRule::Gtk, Named::Space | Named::Enter) => Some(KeyPress::Acts),
            _ => None,
        }
    }

    /// Whether another key pressed while one holds the control lets it go,
    /// and goes on.
    pub(crate) fn another_key_drops(self) -> bool {
        self.rule == AnswerRule::WinUi
    }

    /// What the press `event` of the keypad's `+` or `-` makes of a focused
    /// check box of two states under WinUI's rule: checked or not.
    pub(crate) fn keypad_checks(self, event: &Event) -> Option<bool> {
        let Event::Keyboard(keyboard::Event::KeyPressed { physical_key, .. }) = event else {
            return None;
        };
        match physical_key {
            Physical::Code(Code::NumpadAdd) if self.rule == AnswerRule::WinUi => Some(true),
            Physical::Code(Code::NumpadSubtract) if self.rule == AnswerRule::WinUi => Some(false),
            _ => None,
        }
    }
}

/// Whether the Tab key reaches what `button.takes_tab` speaks of, the
/// button-like widgets, the slider and the drop-down that is no text field,
/// where each takes the focus.
pub(crate) fn takes_tab(r: &ResolvedTheme) -> bool {
    r.button.takes_tab != Some(false)
}
