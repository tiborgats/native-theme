//! The keys of an open menu where the theme states a `menu.interaction`
//! other than `QMenu`, whose keys are [`Delayed::key`]'s and
//! [`ContextLed::key`]'s own: GTK's `GtkPopoverMenu` ([`gtk::act`]),
//! AppKit's `NsMenu` ([`act`]) and WinUI's `WinUiMenuFlyout`
//! ([`winui::act`]), in a bar's menus and in a context menu alike. An open
//! menu has the keyboard (gnome-rows.md GN-27, GN-84.8): a key no source
//! reads does nothing in it, and only an application's shortcut goes on.

use iced_core::keyboard::key::Named;
use native_theme::MenuInteraction;
use native_theme::fonts;

use super::*;
use crate::widgets::typed::begins_with;

/// What a key does in the deepest open menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Act {
    /// The key goes on to the window.
    PassOn,
    /// The key is used up, nothing changing.
    Nothing,
    /// The row at this index is made current.
    Current(usize),
    /// The row at this index is triggered, and the menus close.
    Run(usize),
    /// The submenu of the row at this index opens.
    Open(usize),
    /// The deepest submenu closes, the row it opened from then current.
    CloseSubmenu,
    /// Every menu closes.
    CloseAll,
    /// The row at this index is held pressed by this key, whose release runs
    /// it.
    Hold(usize, Named),
    /// The next title on the screen's right (`true`) or left opens its menu.
    Title(bool),
    /// A menu cut to its window scrolls as this key has it, its current row
    /// kept.
    Scroll(Named),
}

/// The deepest open menu as a key finds it.
pub(super) struct Deepest<'a> {
    pub(super) entries: &'a [KeyEntry],
    pub(super) current: Option<usize>,
    /// Whether it is a submenu.
    pub(super) submenu: bool,
    /// Whether submenus open to the left.
    pub(super) rtl: bool,
}

impl Deepest<'_> {
    pub(super) fn opens(&self, index: usize) -> bool {
        (self.entries.get(index)).is_some_and(|entry| entry.enabled && !entry.submenu.is_empty())
    }

    /// The row current after one step down, or up, disabled rows passed
    /// over and none past the ends; from none the first, or the last.
    fn stepped(&self, down: bool) -> Option<usize> {
        match (self.current, down) {
            (None, true) => first_current(self.entries),
            (None, false) => self.entries.iter().rposition(|entry| entry.enabled),
            (Some(from), true) => (self.entries.iter().enumerate())
                .skip(from.saturating_add(1))
                .find(|(_, entry)| entry.enabled)
                .map(|(index, _)| index),
            (Some(from), false) => {
                (self.entries.iter().take(from)).rposition(|entry| entry.enabled)
            }
        }
    }
}

/// The row that becomes current as a menu opens under `rule`: GTK's first
/// (gnome-rows.md GN-27) and WinUI's (windows.md E53), none of AppKit's
/// (macos-rows.md F2I-11.1, F2I-11.3).
pub(super) fn current_at_opening(
    rule: Option<MenuInteraction>,
    entries: &[KeyEntry],
) -> Option<usize> {
    match rule {
        Some(MenuInteraction::GtkPopoverMenu | MenuInteraction::WinUiMenuFlyout) => {
            first_current(entries)
        }
        _ => None,
    }
}

/// Whether `event` is the pointer's that takes the lead from the keys
/// under `rule`, `on_row` whether it is over a row of an open menu: GTK's
/// menu, whose first row is current as it opens, keeps it until the pointer
/// is over a row or presses, and over the release of the press that opened
/// it; the row then last current stays so off the rows ([`gtk::kept`]).
pub(super) fn pointer_leads(rule: Option<MenuInteraction>, event: &Event, on_row: bool) -> bool {
    let gtk = rule == Some(MenuInteraction::GtkPopoverMenu);
    match event {
        Event::Mouse(mouse::Event::ButtonReleased(_)) => !gtk,
        Event::Mouse(mouse::Event::ButtonPressed(_))
        | Event::Touch(touch::Event::FingerPressed { .. }) => true,
        Event::Mouse(_) | Event::Touch(_) => !gtk || on_row,
        _ => false,
    }
}

/// What `letter`, which an entry marks or not, does in an open menu, as
/// `mnemonics` has it.
pub(super) fn by_letter(
    letter: MnemonicKey,
    mnemonics: impl FnOnce(MnemonicKey) -> Option<MnemonicAction>,
) -> Act {
    match mnemonics(letter) {
        Some(MnemonicAction::Trigger(index)) => Act::Run(index),
        Some(MnemonicAction::OpenSubmenu(index)) => Act::Open(index),
        Some(MnemonicAction::Activate(index)) => Act::Current(index),
        _ => Act::Nothing,
    }
}

/// What `event` does in `menu` of AppKit's; its mnemonic `letter`, where the
/// theme's mnemonics take keys, as `mnemonics` has it.
pub(super) fn act(
    event: &Event,
    menu: &Deepest<'_>,
    letter: Option<MnemonicKey>,
    mnemonics: impl FnOnce(MnemonicKey) -> Option<MnemonicAction>,
) -> Act {
    let Event::Keyboard(keyboard::Event::KeyPressed {
        key,
        modified_key,
        modifiers,
        ..
    }) = event
    else {
        return Act::PassOn;
    };
    if crate::widgets::typed::is_shortcut(event) {
        return Act::PassOn;
    }
    if let Some(letter @ MnemonicKey::Char { .. }) = letter {
        return by_letter(letter, mnemonics);
    }
    if let (keyboard::Key::Character(_), keyboard::Key::Character(typed)) = (key, modified_key) {
        let plain = modifiers.difference(keyboard::Modifiers::SHIFT).is_empty();
        let begins = |entry: &KeyEntry| entry.enabled && begins_with(&entry.label, typed);
        return (menu.entries.iter().position(begins))
            .filter(|_| plain)
            .map_or(Act::Nothing, Act::Current);
    }
    let keyboard::Key::Named(named) = key else {
        return Act::Nothing;
    };
    if !modifiers.is_empty() {
        return Act::Nothing;
    }
    let (into, out) = if menu.rtl {
        (Named::ArrowLeft, Named::ArrowRight)
    } else {
        (Named::ArrowRight, Named::ArrowLeft)
    };
    let step = |down| menu.stepped(down).map_or(Act::Nothing, Act::Current);
    let opener = menu.current.filter(|index| menu.opens(*index));
    match *named {
        Named::ArrowDown => step(true),
        Named::ArrowUp => step(false),
        Named::Enter => match (opener, menu.current) {
            (Some(index), _) => Act::Open(index),
            (None, Some(index)) => Act::Run(index),
            (None, None) => Act::Nothing,
        },
        Named::Escape => Act::CloseAll,
        key if key == into => opener.map_or(Act::Nothing, Act::Open),
        key if key == out && menu.submenu => Act::CloseSubmenu,
        _ => Act::Nothing,
    }
}

/// The mnemonic character `event` types, where `look`'s mnemonics take keys.
fn letter_of(event: &Event, look: &MenuLook) -> Option<MnemonicKey> {
    let Event::Keyboard(keyboard::Event::KeyPressed {
        key,
        modified_key,
        modifiers,
        ..
    }) = event
    else {
        return None;
    };
    mnemonic_key(key, modified_key, *modifiers)
        .filter(|key| matches!(key, MnemonicKey::Char { .. }))
        .filter(|_| fonts::mnemonic_keys_active(look.mnemonic))
}

impl<Message, Renderer: iced_core::Renderer> Delayed<'_, Message, Renderer> {
    /// Takes a key pressed while the bar is open, as `rule` has it
    /// ([`act`]): whether it took it. A bar lit with no menu open takes
    /// none.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn key_by(
        &mut self,
        rule: MenuInteraction,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        if !matches!(event, Event::Keyboard(keyboard::Event::KeyPressed { .. })) {
            return false;
        }
        let open = open_menus(layout).iter().flatten().count();
        let Some(deepest) = open.checked_sub(1) else {
            return false;
        };
        let Some(mut keyed) = self.keyed_now(open, layout, cursor, renderer, clipboard) else {
            return false;
        };
        let Some(entries) = self.entries(&keyed.chain).map(<[KeyEntry]>::to_vec) else {
            return false;
        };
        let menu = Deepest {
            entries: &entries,
            current: keyed.current,
            submenu: deepest > 0,
            rtl: self.look.rtl,
        };
        let mnemonics = |letter| {
            let items: Vec<MnemonicItem> = entries.iter().map(KeyEntry::item).collect();
            let titles = title_items(&self.marks, &self.keys, self.look.rtl);
            fonts::mnemonic_in_open_menu(&items, &titles, menu.current, letter)
        };
        let letter = letter_of(event, &self.look);
        let was = self.wait.focused;
        let act = match rule {
            MenuInteraction::GtkPopoverMenu => gtk::act(event, &menu, true, letter, mnemonics),
            MenuInteraction::NsMenu => act(event, &menu, letter, mnemonics),
            MenuInteraction::WinUiMenuFlyout => {
                winui::act(event, &menu, was.held, true, letter, mnemonics)
            }
            _ => Act::PassOn,
        };
        let focused = was.keyed(&act);
        if winui::is_rule(&self.look) && focused != was {
            self.wait.focused = focused;
            shell.request_redraw();
        }
        match act {
            Act::PassOn => return false,
            // `iced_aw` keeps the scroll of a bar's menu to itself.
            Act::Nothing | Act::Scroll(_) => {
                shell.capture_event();
                return true;
            }
            Act::Hold(index, _) | Act::Current(index) => keyed.current = Some(index),
            Act::Title(right) => {
                self.next_title(right, layout, cursor, renderer, clipboard, shell);
                shell.capture_event();
                return true;
            }
            Act::Run(index) => {
                if self.trigger((deepest, index), layout, cursor, renderer, clipboard, shell) {
                    return true;
                }
            }
            Act::Open(index) => {
                keyed.current = Some(index);
                self.open_submenu(
                    &mut keyed,
                    (&entries, deepest, index),
                    layout,
                    renderer,
                    clipboard,
                    shell,
                );
                if keyed.chain.len() > deepest {
                    let submenu = entries.get(index).map(|entry| entry.submenu.as_slice());
                    keyed.current = submenu.and_then(|rows| current_at_opening(Some(rule), rows));
                }
            }
            Act::CloseSubmenu => {
                if self.close_deepest(deepest, layout, renderer, clipboard, shell) {
                    keyed.current = keyed.chain.pop();
                }
            }
            Act::CloseAll => {
                self.wait.returns |= winui::is_rule(&self.look) || gtk::is_rule(&self.look);
                self.close_all(layout, cursor, renderer, clipboard, shell);
                return true;
            }
        }
        if self.wait.keyed.as_ref() != Some(&keyed) {
            shell.request_redraw();
        }
        self.wait.keyed = Some(keyed);
        shell.capture_event();
        true
    }
}

impl<Message, Renderer: iced_core::Renderer> ContextLed<'_, '_, Message, Renderer> {
    /// Takes a key pressed while the menu is open, as `rule` has it
    /// ([`act`]): whether it took it.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn key_by(
        &mut self,
        rule: MenuInteraction,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        let entries = self.entries().map(<[KeyEntry]>::to_vec).unwrap_or_default();
        let deepest = self.wait.branches.len();
        let menu = Deepest {
            entries: &entries,
            current: self.current(cursor),
            submenu: deepest > 0,
            rtl: self.look.rtl,
        };
        let mnemonics = |letter| {
            let items: Vec<MnemonicItem> = entries.iter().map(KeyEntry::item).collect();
            fonts::mnemonic_in_context_menu(&items, &self.titles, menu.current, letter)
        };
        let letter = letter_of(event, &self.look);
        let was = self.wait.focused;
        let act = match rule {
            MenuInteraction::GtkPopoverMenu => gtk::act(event, &menu, false, letter, mnemonics),
            MenuInteraction::NsMenu => act(event, &menu, letter, mnemonics),
            MenuInteraction::WinUiMenuFlyout => {
                winui::act(event, &menu, was.held, false, letter, mnemonics)
            }
            _ => Act::PassOn,
        };
        let focused = was.keyed(&act);
        if winui::is_rule(&self.look) && focused != was {
            self.wait.focused = focused;
            shell.request_redraw();
        }
        let mut keyed = menu.current;
        match act {
            Act::PassOn => return false,
            // A context menu has no titles ([`winui::act`]).
            Act::Nothing | Act::Title(_) => {
                shell.capture_event();
                return true;
            }
            Act::Scroll(key) => {
                let moved = (self.scroll_at(deepest))
                    .and_then(|scroll| scroll.try_borrow_mut().ok())
                    .is_some_and(|mut scroll| match key {
                        Named::Home => scroll.go_start(),
                        Named::End => scroll.go_end(),
                        key => scroll.turn(key == Named::PageDown),
                    });
                if moved {
                    shell.invalidate_layout();
                    shell.request_redraw();
                }
                shell.capture_event();
                return true;
            }
            Act::Hold(index, _) | Act::Current(index) => {
                keyed = Some(index);
                let moved = (self.scroll_at(deepest))
                    .and_then(|scroll| scroll.try_borrow_mut().ok())
                    .is_some_and(|mut scroll| scroll.reveal(index));
                if moved {
                    shell.invalidate_layout();
                }
            }
            Act::Run(index) => {
                if self.trigger((deepest, index), layout, cursor, renderer, clipboard, shell) {
                    return true;
                }
            }
            Act::Open(index) => {
                keyed = Some(index);
                if self.open_branch((deepest, index), shell) {
                    let submenu = entries.get(index).map(|entry| entry.submenu.as_slice());
                    keyed = submenu.and_then(|rows| current_at_opening(Some(rule), rows));
                }
            }
            Act::CloseSubmenu => {
                self.close_deepest(shell);
                shell.capture_event();
                return true;
            }
            Act::CloseAll => {
                self.close_all(layout, cursor, renderer, clipboard, shell);
                return true;
            }
        }
        self.wait.keyed = Some(keyed);
        shell.request_redraw();
        shell.capture_event();
        true
    }
}
