//! Which toolkit's widget a control answers the keyboard and the pointer as,
//! by the `interaction` the theme states for it ([`Toolkit`]).

use gpui::App;
use native_theme::{
    ButtonInteraction, ComboBoxInteraction, InputInteraction, ListInteraction, MenuInteraction,
    ResolvedTheme, SidebarInteraction, SliderInteraction,
};

use super::ThemeSource;

/// Whether Tab reaches a button and what answers as one, a slider and a
/// drop-down that is no text field (`button.takes_tab`); it does where the
/// theme states none.
pub(super) fn takes_tab(cx: &App) -> bool {
    !ThemeSource::of(cx).is_some_and(|ThemeSource::Next(r)| r.button.takes_tab == Some(false))
}

/// The toolkit whose widget a control answers as. A control whose theme
/// states no `interaction`, or one this crate has no rules for, answers as
/// gpui-component's own, which `None` says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Toolkit {
    /// Qt's widgets as KDE runs them.
    Qt,
    /// GTK's.
    Gtk,
    /// AppKit's.
    AppKit,
    /// WinUI 3's.
    WinUi,
}

impl Toolkit {
    /// What `of` reads in the installed theme; `None` without one.
    pub(super) fn installed(
        cx: &App,
        of: impl FnOnce(&ResolvedTheme) -> Option<Self>,
    ) -> Option<Self> {
        ThemeSource::of(cx).and_then(|ThemeSource::Next(r)| of(r))
    }

    /// A button's and what answers as one: a check box, a radio, a switch, a
    /// segment (`button.interaction`).
    pub(super) fn button(r: &ResolvedTheme) -> Option<Self> {
        match r.button.interaction? {
            ButtonInteraction::QAbstractButton => Some(Self::Qt),
            ButtonInteraction::GtkButton => Some(Self::Gtk),
            ButtonInteraction::WinUiButton => Some(Self::WinUi),
            ButtonInteraction::NsButton => Some(Self::AppKit),
            _ => None,
        }
    }

    /// A slider's (`slider.interaction`).
    pub(super) fn slider(r: &ResolvedTheme) -> Option<Self> {
        match r.slider.interaction? {
            SliderInteraction::QSlider => Some(Self::Qt),
            SliderInteraction::GtkScale => Some(Self::Gtk),
            SliderInteraction::WinUiSlider => Some(Self::WinUi),
            SliderInteraction::NsSlider => Some(Self::AppKit),
            _ => None,
        }
    }

    /// A list's, a tree's and a table's (`list.interaction`).
    pub(super) fn list(r: &ResolvedTheme) -> Option<Self> {
        match r.list.interaction? {
            ListInteraction::QtItemView => Some(Self::Qt),
            ListInteraction::GtkListBox => Some(Self::Gtk),
            ListInteraction::NsTableView => Some(Self::AppKit),
            ListInteraction::WinUiListView => Some(Self::WinUi),
            _ => None,
        }
    }

    /// A side bar's (`sidebar.interaction`).
    pub(super) fn sidebar(r: &ResolvedTheme) -> Option<Self> {
        match r.sidebar.interaction? {
            SidebarInteraction::KPageView => Some(Self::Qt),
            SidebarInteraction::GtkListBox => Some(Self::Gtk),
            SidebarInteraction::NsOutlineView => Some(Self::AppKit),
            SidebarInteraction::WinUiNavigationView => Some(Self::WinUi),
            _ => None,
        }
    }

    /// A menu's and a menu bar's (`menu.interaction`).
    pub(super) fn menu(r: &ResolvedTheme) -> Option<Self> {
        match r.menu.interaction? {
            MenuInteraction::QMenu => Some(Self::Qt),
            MenuInteraction::GtkPopoverMenu => Some(Self::Gtk),
            MenuInteraction::NsMenu => Some(Self::AppKit),
            MenuInteraction::WinUiMenuFlyout => Some(Self::WinUi),
            _ => None,
        }
    }

    /// A drop-down's (`combo_box.interaction`).
    pub(super) fn combo_box(r: &ResolvedTheme) -> Option<Self> {
        match r.combo_box.interaction? {
            ComboBoxInteraction::QComboBox => Some(Self::Qt),
            ComboBoxInteraction::GtkDropDown => Some(Self::Gtk),
            ComboBoxInteraction::NsPopUpButton => Some(Self::AppKit),
            ComboBoxInteraction::WinUiComboBox => Some(Self::WinUi),
            _ => None,
        }
    }

    /// A text field's and a number field's (`input.interaction`).
    pub(super) fn input(r: &ResolvedTheme) -> Option<Self> {
        match r.input.interaction? {
            InputInteraction::QLineEdit => Some(Self::Qt),
            InputInteraction::GtkEntry => Some(Self::Gtk),
            InputInteraction::NsTextField => Some(Self::AppKit),
            InputInteraction::WinUiTextBox => Some(Self::WinUi),
            _ => None,
        }
    }
}
