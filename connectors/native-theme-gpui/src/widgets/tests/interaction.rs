//! Each `interaction` the theme may state gives a control its own toolkit's
//! rules ([`super::super::interaction::Toolkit`]), never another's.

use native_theme::{
    ButtonInteraction, ComboBoxInteraction, InputInteraction, ListInteraction, ListQuery,
    MenuInteraction, ResolvedTheme, SidebarInteraction, SliderInteraction,
};

use super::super::interaction::Toolkit;
use super::super::list_row::ListRowLook;
use super::*;

/// kde-breeze light with `edit` made to it.
fn edited(edit: impl FnOnce(&mut ResolvedTheme)) -> ResolvedTheme {
    let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    edit(&mut r);
    r
}

/// Every control's rules by what the theme states for it, and none where it
/// states nothing. Read as "anything stated is KDE's", GNOME's and macOS's
/// variants would give Qt's.
#[test]
fn a_controls_rules_are_its_stated_toolkits() {
    use Toolkit::{AppKit, Gtk, Qt, WinUi};
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let button = |v| Toolkit::button(&edited(|r| r.button.interaction = v));
    assert_eq!(Toolkit::button(&r), Some(Qt));
    assert_eq!(button(Some(ButtonInteraction::GtkButton)), Some(Gtk));
    assert_eq!(button(Some(ButtonInteraction::WinUiButton)), Some(WinUi));
    assert_eq!(button(Some(ButtonInteraction::NsButton)), Some(AppKit));
    assert_eq!(button(None), None);
    let slider = |v| Toolkit::slider(&edited(|r| r.slider.interaction = v));
    assert_eq!(Toolkit::slider(&r), Some(Qt));
    assert_eq!(slider(Some(SliderInteraction::GtkScale)), Some(Gtk));
    assert_eq!(slider(Some(SliderInteraction::WinUiSlider)), Some(WinUi));
    assert_eq!(slider(Some(SliderInteraction::NsSlider)), Some(AppKit));
    assert_eq!(slider(None), None);
    let list = |v| Toolkit::list(&edited(|r| r.list.interaction = v));
    assert_eq!(Toolkit::list(&r), Some(Qt));
    assert_eq!(list(Some(ListInteraction::GtkListBox)), Some(Gtk));
    assert_eq!(list(Some(ListInteraction::NsTableView)), Some(AppKit));
    assert_eq!(list(None), None);
    let bar = |v| Toolkit::sidebar(&edited(|r| r.sidebar.interaction = v));
    assert_eq!(Toolkit::sidebar(&r), Some(Qt));
    assert_eq!(bar(Some(SidebarInteraction::GtkListBox)), Some(Gtk));
    assert_eq!(bar(Some(SidebarInteraction::NsOutlineView)), Some(AppKit));
    assert_eq!(bar(None), None);
    let menu = |v| Toolkit::menu(&edited(|r| r.menu.interaction = v));
    assert_eq!(Toolkit::menu(&r), Some(Qt));
    assert_eq!(menu(Some(MenuInteraction::GtkPopoverMenu)), Some(Gtk));
    assert_eq!(menu(Some(MenuInteraction::NsMenu)), Some(AppKit));
    assert_eq!(menu(None), None);
    let combo = |v| Toolkit::combo_box(&edited(|r| r.combo_box.interaction = v));
    assert_eq!(Toolkit::combo_box(&r), Some(Qt));
    assert_eq!(combo(Some(ComboBoxInteraction::GtkDropDown)), Some(Gtk));
    assert_eq!(
        combo(Some(ComboBoxInteraction::NsPopUpButton)),
        Some(AppKit)
    );
    assert_eq!(combo(None), None);
    let input = |v| Toolkit::input(&edited(|r| r.input.interaction = v));
    assert_eq!(Toolkit::input(&r), Some(Qt));
    assert_eq!(input(Some(InputInteraction::GtkEntry)), Some(Gtk));
    assert_eq!(input(Some(InputInteraction::NsTextField)), Some(AppKit));
    assert_eq!(input(None), None);
}

/// A disabled row answers the pointer under Qt's item view alone
/// (kde-more.md K275 (1)); under GNOME's and macOS's it looks as where the
/// theme states no interaction. Read as KDE's, both would light it.
#[test]
fn a_disabled_row_answers_the_pointer_under_qt_alone() {
    let look = |interaction| {
        let r = edited(|r| r.list.interaction = interaction);
        mapped(
            ListRowLook::of(&r, ListQuery::new(WidgetState::DISABLED)),
            "kde-breeze's disabled row",
        )
    };
    let silent = look(None);
    assert_ne!(
        look(Some(ListInteraction::QtItemView)),
        silent,
        "kde-breeze lights a disabled row, so the rest proves something"
    );
    assert_eq!(look(Some(ListInteraction::GtkListBox)), silent, "GNOME");
    assert_eq!(look(Some(ListInteraction::NsTableView)), silent, "macOS");
}
