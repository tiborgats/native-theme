//! The keys and the presses of an open menu under `menu.interaction`
//! `GtkPopoverMenu`: GTK's `PopoverMenu` and the `PopoverMenuBar` it opens
//! from (gnome-rows.md GN-89.15 to GN-89.24). Its current item outlives the
//! pointer's leaving it, the highlight going alone.

use iced_core::keyboard::Modifiers;
use iced_core::keyboard::key::Named;
use native_theme::MenuInteraction;

use super::keys::{Act, Deepest, by_letter};
use super::winui::{Focused, OnTitle, beside, refocused};
use super::*;

/// Whether `look` is of a theme that states GTK's menus.
pub(super) fn is_rule(look: &MenuLook) -> bool {
    look.rule == Some(MenuInteraction::GtkPopoverMenu)
}

/// What the press `event` does in `menu`, `in_bar` whether it is a bar's.
/// Right to left Left and Right keep their meaning, and the title Right goes
/// to is the next in the bar's order, which stands on the left (GN-89.18).
/// Left in a submenu closes it alone: GTK's closes every menu and leaves the
/// focus on no widget shown (GN-89.17), which is not copied. Return or Space
/// held on does nothing further: a repeat was not measured.
pub(super) fn act(
    event: &Event,
    menu: &Deepest<'_>,
    in_bar: bool,
    letter: Option<MnemonicKey>,
    mnemonics: impl FnOnce(MnemonicKey) -> Option<MnemonicAction>,
) -> Act {
    let Event::Keyboard(keyboard::Event::KeyPressed {
        key,
        modifiers,
        repeat,
        ..
    }) = event
    else {
        return Act::PassOn;
    };
    if crate::widgets::typed::is_shortcut(event) {
        return Act::PassOn;
    }
    match letter {
        // With Alt a marked letter does nothing (GN-89.16).
        Some(MnemonicKey::Char { alt: true, .. }) => return Act::Nothing,
        Some(letter @ MnemonicKey::Char { .. }) => return by_letter(letter, mnemonics),
        _ => {}
    }
    let keyboard::Key::Named(named) = *key else {
        return Act::Nothing;
    };
    let plain = modifiers.is_empty();
    let control = *modifiers == Modifiers::CTRL;
    let down = match named {
        Named::ArrowDown if plain || control => Some(true),
        Named::ArrowUp if plain || control => Some(false),
        Named::Tab if plain => Some(true),
        Named::Tab if *modifiers == Modifiers::SHIFT => Some(false),
        _ => None,
    };
    if let Some(down) = down {
        return next_current(menu.entries, menu.current, down).map_or(Act::Nothing, Act::Current);
    }
    if !plain {
        return Act::Nothing;
    }
    let opener = menu.current.filter(|row| menu.opens(*row));
    match named {
        Named::Enter | Named::Space if *repeat => Act::Nothing,
        Named::Enter | Named::Space => match (opener, menu.current) {
            (Some(row), _) => Act::Open(row),
            (None, Some(row)) => Act::Run(row),
            (None, None) => Act::Nothing,
        },
        Named::ArrowRight => match opener {
            Some(row) => Act::Open(row),
            None if in_bar => Act::Title(!menu.rtl),
            None => Act::Nothing,
        },
        Named::ArrowLeft if menu.submenu => Act::CloseSubmenu,
        Named::ArrowLeft if in_bar => Act::Title(menu.rtl),
        Named::Escape => Act::CloseAll,
        Named::Home | Named::End | Named::PageUp | Named::PageDown => Act::Scroll(named),
        _ => Act::Nothing,
    }
}

/// What `event` does on the focused title `at` of `count`, as it stands from
/// the bar's left edge: Down, Up, Return and Space open its menu, Right and
/// Left go to the next title and the one before in the bar's order, round at
/// the ends (GN-89.18, GN-89.23). Return or Space held on, as from the row it
/// ran, leaves the title as it is. `None` for every other key, which goes on.
pub(super) fn on_title(event: &Event, at: usize, count: usize, rtl: bool) -> Option<OnTitle> {
    let Event::Keyboard(keyboard::Event::KeyPressed {
        key: keyboard::Key::Named(named),
        modifiers,
        repeat,
        ..
    }) = event
    else {
        return None;
    };
    if !modifiers.is_empty() {
        return None;
    }
    match *named {
        Named::Enter | Named::Space if *repeat => Some(OnTitle::To(at)),
        Named::ArrowDown | Named::ArrowUp | Named::Enter | Named::Space => Some(OnTitle::Open),
        Named::ArrowRight => beside(at, count, !rtl).map(OnTitle::To),
        Named::ArrowLeft => beside(at, count, rtl).map(OnTitle::To),
        _ => None,
    }
}

/// Whether `event` is the press of F10, which gives a bar's first title the
/// focus (GN-89.22).
pub(super) fn asks_for_the_bar(event: &Event) -> bool {
    matches!(
        event,
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: keyboard::Key::Named(Named::F10),
            modifiers,
            ..
        }) if modifiers.is_empty()
    )
}

/// Whether the press `event` closes the menus where it falls outside them: a
/// finger's and those of the left and the right button, the middle one's not
/// measured (GN-89.20).
pub(super) fn closes_outside(event: &Event) -> bool {
    matches!(
        event,
        Event::Mouse(mouse::Event::ButtonPressed(
            mouse::Button::Left | mouse::Button::Right
        )) | Event::Touch(touch::Event::FingerPressed { .. })
    )
}

/// Whether `event` is a press of a button or of a finger.
pub(super) fn is_press(event: &Event) -> bool {
    matches!(
        event,
        Event::Mouse(mouse::Event::ButtonPressed(_))
            | Event::Touch(touch::Event::FingerPressed { .. })
    )
}

/// The row current in the menu of `entries`, which the submenus opened from
/// the rows `chain` lead to, where the pointer is on no enabled row of it:
/// the one it last was on or the keys made current, `under`, and where a
/// submenu opened or closed since as the focus goes ([`refocused`]).
pub(super) fn kept(under: Option<&Keyed>, chain: &[usize], entries: &[KeyEntry]) -> Option<usize> {
    let under = under?;
    let was = (under.chain.as_slice(), under.current);
    refocused(was, chain, entries, &mut Focused::default())
}

impl Record {
    /// The enabled row drawn under `cursor`: its menu's depth and its index.
    fn lit(&self, cursor: mouse::Cursor) -> Option<(usize, usize)> {
        (self.rows.iter().rev())
            .find(|spot| cursor.is_over(spot.shown))
            .filter(|spot| spot.enabled)
            .map(|spot| (spot.depth, spot.index))
    }

    /// Takes the press of any button or of a finger, and its release: the
    /// release's row to run, `Some(None)` where it runs none. A release runs
    /// the row under it where the press went down on that row, wherever the
    /// pointer was since, or on the bar's title whose menu that press opened
    /// (GN-89.20, GN-89.22). Before a draw has recorded the rows it takes
    /// none.
    pub(super) fn run_at_release(
        &self,
        event: &Event,
        cursor: mouse::Cursor,
    ) -> Option<Option<(usize, usize)>> {
        if self.rows.is_empty() {
            return None;
        }
        let under = (self.rows.iter().rev()).find(|spot| cursor.is_over(spot.shown));
        if is_press(event) {
            self.press
                .set_on(under.map(|spot| (spot.depth, spot.index)));
            return None;
        }
        let lost = matches!(event, Event::Touch(touch::Event::FingerLost { .. }));
        let lifted = matches!(
            event,
            Event::Mouse(mouse::Event::ButtonReleased(_))
                | Event::Touch(touch::Event::FingerLifted { .. })
        );
        if !lost && !lifted {
            return None;
        }
        let (on, on_title) = (self.press.on(), self.press.on_title());
        self.press.end();
        let row = under
            .filter(|spot| spot.acts && lifted)
            .map(|spot| (spot.depth, spot.index))
            .filter(|row| on_title || on == Some(*row));
        Some(row)
    }
}

impl<Message, Renderer: iced_core::Renderer> Delayed<'_, Message, Renderer> {
    /// Keeps the enabled row under the pointer, which leads, as the current
    /// one for the time the pointer is off it ([`Wait::under`]).
    pub(super) fn keep_lit(
        &mut self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
    ) {
        let lit = self.spots.borrow().lit(cursor);
        let Some((depth, index)) = lit else {
            return;
        };
        let kept = (self.wait.under.as_ref())
            .is_some_and(|under| under.chain.len() == depth && under.current == Some(index));
        if kept {
            return;
        }
        if let Some(chain) = self.chain(depth, layout, renderer, clipboard) {
            self.wait.under = Some(Keyed {
                chain,
                current: Some(index),
            });
        }
    }

    /// Takes a press that closes the menus, one outside them or the left
    /// button's on the open title (GN-89.20, GN-89.22), and every release
    /// ([`Record::run_at_release`]); `iced_aw`, which counts its button as
    /// down until the release, is handed it without the pointer. Whether it
    /// used `event` up.
    pub(super) fn pressed_gtk(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        let left = *event == Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
        let on_open =
            self.title.is_some() && title_among(layout.children().nth(1), cursor) == self.title;
        let outside = closes_outside(event)
            && cursor.position().is_some()
            && open_menus(layout).iter().any(Option::is_some)
            && self.off_menus(layout, cursor);
        if (left && on_open) || outside {
            self.close_all(layout, cursor, renderer, clipboard, shell);
            return true;
        }
        let released = self.spots.borrow().run_at_release(event, cursor);
        let Some(row) = released else {
            return false;
        };
        self.inner.as_overlay_mut().update(
            event,
            layout,
            mouse::Cursor::Unavailable,
            renderer,
            clipboard,
            shell,
        );
        if let Some(row) = row {
            let _ran = self.trigger(row, layout, cursor, renderer, clipboard, shell);
        }
        shell.request_redraw();
        shell.capture_event();
        true
    }
}

impl<Message, Renderer: iced_core::Renderer> ContextLed<'_, '_, Message, Renderer> {
    /// Takes every release ([`Record::run_at_release`]), which `iced_aw`,
    /// closing its menu at each, is not handed. Whether it used `event` up.
    pub(super) fn released_gtk(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        let released = self.spots.borrow().run_at_release(event, cursor);
        let Some(row) = released else {
            return false;
        };
        if let Some(row) = row {
            let _ran = self.trigger(row, layout, cursor, renderer, clipboard, shell);
        }
        shell.request_redraw();
        shell.capture_event();
        true
    }

    /// [`Delayed::keep_lit`].
    pub(super) fn keep_lit(&mut self, cursor: mouse::Cursor) {
        let lit = self.spots.borrow().lit(cursor);
        if let Some((depth, index)) = lit {
            let rows = self.wait.branches.iter().take(depth);
            self.wait.under = Some(Keyed {
                chain: rows.map(|branch| branch.row).collect(),
                current: Some(index),
            });
        }
    }
}

impl Wait {
    /// Gives the title at `title` the keyboard focus. The other widgets lost
    /// it as the bar was given it ([`Self::take_focus`]): one the application
    /// gave it since has it, and the title none from the next key on
    /// ([`crate::scale::focus_held`]).
    pub(super) fn take_title(&mut self, title: usize) {
        self.at = Some(title);
        self.lent = false;
    }

    /// Gives the title at `title` the focus as its menu closes, as GTK does
    /// (`gtk`, [`Self::take_title`]) or as WinUI ([`Self::focus_title`]).
    pub(super) fn return_to(&mut self, title: usize, gtk: bool) {
        if gtk {
            self.take_title(title);
        } else {
            self.focus_title(title);
        }
    }

    /// Takes the focus from the widget that holds it, as GTK's bar does where
    /// a title is given it (GN-89.22) or a menu opens; to be called while the
    /// bar takes an event ([`crate::scale::take_focus`]).
    pub(super) fn take_focus(&mut self) {
        crate::scale::take_focus();
        self.others = false;
    }
}
