//! The keys and the presses of an open menu under `menu.interaction`
//! `WinUiMenuFlyout`: WinUI's `MenuFlyout` and the `MenuBar` it opens from
//! (windows.md E50 to E55, windows-rows.md W-76). Its focused row and the
//! row under the pointer are two: a key starts from the focused one, which
//! the pointer does not move.

use iced_core::keyboard::key::Named;

use super::keys::{Act, Deepest};
use super::*;
use crate::{RingHomes, RingLook};

/// What a menu keeps of its focused row beside which one it is
/// ([`Wait::keyed`], [`ContextWait`]'s).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Focused {
    /// The pointer opens and closes the submenus again; the focus stays
    /// (E54).
    pub(super) apart: bool,
    /// A key gave the row the focus, by opening its menu or moving there:
    /// its ring shows (E53).
    pub(super) shown: bool,
    /// The row of the deepest menu Enter or Space went down on, and the
    /// key, which runs it at its release (E51).
    pub(super) held: Option<(usize, Named)>,
}

impl Focused {
    /// The focus a key gave.
    pub(super) fn by_key() -> Self {
        Self {
            shown: true,
            ..Self::default()
        }
    }

    /// The focus of a menu the pointer opened.
    pub(super) fn by_pointer() -> Self {
        Self {
            apart: true,
            ..Self::default()
        }
    }

    /// The focus as a key that does `act` leaves it: any key but the one
    /// held down drops the press that one holds (E51).
    pub(super) fn keyed(self, act: &Act) -> Self {
        match *act {
            Act::Hold(row, key) => Self {
                held: Some((row, key)),
                ..self
            },
            Act::Current(_) | Act::Open(_) | Act::CloseSubmenu => Self::by_key(),
            _ => Self { held: None, ..self },
        }
    }

    /// The row at `current` of the menu at `depth` as it is drawn.
    pub(super) fn row(self, depth: usize, current: Option<usize>) -> Option<FocusedRow> {
        current.map(|index| FocusedRow {
            at: (depth, index),
            ring: self.shown,
            held: self.held.is_some_and(|(row, _)| row == index),
        })
    }
}

/// The focused row of the frame being drawn: its menu's depth and its
/// index, whether its ring shows and whether a key holds it pressed.
#[derive(Clone, Copy, Debug)]
pub(super) struct FocusedRow {
    pub(super) at: (usize, usize),
    pub(super) ring: bool,
    pub(super) held: bool,
}

/// The rings of a focused row and of a focused title, by the corners each
/// is drawn with.
///
/// # Errors
///
/// As [`crate::ring_look`], at the picked indicator's homes.
pub(super) fn rings(r: &ResolvedTheme) -> Mapped<[Option<RingLook>; 2]> {
    let focused = WidgetState::FOCUSED | WidgetState::FOCUS_VISIBLE;
    let (m, b) = (&r.menu, &r.menu_bar);
    let ring = |part: &PartStyle, homes, corners: &PartStyle| {
        let radius = radius_of(corners).unwrap_or_default();
        crate::part_ring_look(r, part, homes, radius)
    };
    let row = m.item(WidgetState::NONE);
    let title = if states_titles(r) {
        b.item(WidgetState::NONE)
    } else {
        row.clone()
    };
    Ok([
        ring(&m.item(focused), RingHomes::MENU_ITEM, &row)?,
        ring(&b.item(focused), RingHomes::MENU_BAR_ITEM, &title)?,
    ])
}

/// Whether `look` is of a theme that states WinUI's menus.
pub(super) fn is_rule(look: &MenuLook) -> bool {
    look.rule == Some(native_theme::MenuInteraction::WinUiMenuFlyout)
}

/// The row the release `event` of Enter or Space runs, the key `held` down
/// on it.
pub(super) fn released(event: &Event, held: Option<(usize, Named)>) -> Option<usize> {
    let Event::Keyboard(keyboard::Event::KeyReleased {
        key: keyboard::Key::Named(named),
        ..
    }) = event
    else {
        return None;
    };
    held.filter(|(_, key)| key == named).map(|(row, _)| row)
}

/// What the press `event` does in `menu`, Enter or Space `held` on a row,
/// `in_bar` whether it is a bar's: Left and Right do not trade places right
/// to left (E52), but the titles they go to are those on the screen's left
/// and right, which do (E55). In a submenu Right on a row that opens none
/// does nothing, which no row reads; nor does a key with a modifier. A
/// letter acts as an access key alone, one its row marks (E51).
pub(super) fn act(
    event: &Event,
    menu: &Deepest<'_>,
    held: Option<(usize, Named)>,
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
    if let Some(letter @ MnemonicKey::Char { .. }) = letter {
        return match mnemonics(letter) {
            Some(MnemonicAction::Trigger(index)) => Act::Run(index),
            Some(MnemonicAction::OpenSubmenu(index)) => Act::Open(index),
            Some(MnemonicAction::Activate(index)) => Act::Current(index),
            _ => Act::Nothing,
        };
    }
    let keyboard::Key::Named(named) = *key else {
        return Act::Nothing;
    };
    if !modifiers.is_empty() {
        return Act::Nothing;
    }
    let opener = menu.current.filter(|row| menu.opens(*row));
    let step = |down| match next_current(menu.entries, menu.current, down) {
        Some(row) => Act::Current(row),
        None => Act::Nothing,
    };
    let title = |right| {
        if in_bar && !menu.submenu {
            Act::Title(right)
        } else {
            Act::Nothing
        }
    };
    match (named, opener) {
        (Named::ArrowDown, _) => step(true),
        (Named::ArrowUp, _) => step(false),
        (Named::Enter | Named::Space, _) if *repeat => {
            match held.filter(|(_, key)| *key == named) {
                Some((row, _)) => Act::Hold(row, named),
                None => Act::Nothing,
            }
        }
        (Named::Enter | Named::Space | Named::ArrowRight, Some(row)) => Act::Open(row),
        (Named::Enter | Named::Space, None) => match menu.current {
            Some(row) => Act::Hold(row, named),
            None => Act::Nothing,
        },
        (Named::ArrowLeft | Named::Escape, _) if menu.submenu => Act::CloseSubmenu,
        (Named::ArrowRight, None) => title(true),
        (Named::ArrowLeft, None) => title(false),
        (Named::Escape, _) => Act::CloseAll,
        _ => Act::Nothing,
    }
}

/// The focused row where the submenus opened from the rows `was` are now
/// those opened from `now`, the focus in the deepest at `current`: a submenu
/// the pointer opened has its first row focused, one it closed gives the
/// focus back to the row it opened from, and neither shows it, the pointer
/// being the last input (E126). `entries` are the deepest menu's now.
pub(super) fn refocused(
    (was, current): (&[usize], Option<usize>),
    now: &[usize],
    entries: &[KeyEntry],
    focused: &mut Focused,
) -> Option<usize> {
    if was == now {
        return current;
    }
    focused.held = None;
    focused.shown = false;
    match was.get(now.len()).filter(|_| was.starts_with(now)) {
        Some(opener) => Some(*opener),
        None => first_current(entries),
    }
}

impl Record {
    /// The press of the left button or its release as WinUI's rows take
    /// them: the press goes down on the row under `cursor`, whose release
    /// over it alone runs it (E54); the pointer leaving it drops the press,
    /// and a release beside the menus leaves them open (W-76).
    pub(super) fn press_on_row(&self, event: &Event, cursor: mouse::Cursor) -> Release {
        let on = (self.press.on()).and_then(|(depth, index)| {
            (self.rows.iter()).find(|spot| (spot.depth, spot.index) == (depth, index))
        });
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                let under = (self.rows.iter().rev()).find(|spot| cursor.is_over(spot.shown));
                self.press
                    .set_on(under.map(|spot| (spot.depth, spot.index)));
                Release::Keep
            }
            // Before a view made anew is drawn there is no row to leave.
            Event::Mouse(mouse::Event::CursorMoved { .. }) if !self.rows.is_empty() => {
                if self.press.is_down() && !on.is_some_and(|spot| cursor.is_over(spot.shown)) {
                    self.press.drop_held();
                }
                Release::Keep
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => match on {
                Some(spot) if spot.acts && cursor.is_over(spot.shown) => Release::Act(spot.depth),
                _ => Release::Keep,
            },
            _ => Release::Keep,
        }
    }
}

impl<Message, Renderer: iced_core::Renderer> Delayed<'_, Message, Renderer> {
    /// Follows the focus into a submenu the pointer opened and out of one it
    /// closed ([`refocused`]).
    pub(super) fn refocus(
        &mut self,
        layout: Layout<'_>,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
    ) {
        let open = open_menus(layout).iter().flatten().count();
        let Some(deepest) = open.checked_sub(1) else {
            return;
        };
        let Some(now) = self.chain(deepest, layout, renderer, clipboard) else {
            return;
        };
        let was = self.wait.keyed.clone().unwrap_or_default();
        let mut focused = self.wait.focused;
        let Some(entries) = self.entries(&now) else {
            return;
        };
        let current = refocused((&was.chain, was.current), &now, entries, &mut focused);
        self.wait.focused = focused;
        self.wait.keyed = Some(Keyed {
            chain: now,
            current,
        });
    }

    /// Runs the row Enter or Space is let go of on ([`released`]); whether
    /// `event` was that release.
    pub(super) fn let_go(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        let (Some(row), Some(keyed)) = (released(event, self.wait.focused.held), &self.wait.keyed)
        else {
            return false;
        };
        let at = (keyed.chain.len(), row);
        self.wait.focused.held = None;
        if !self.trigger(at, layout, cursor, renderer, clipboard, shell) {
            shell.request_redraw();
        }
        shell.capture_event();
        true
    }

    /// Goes from the open title to the next on the screen's right, or its
    /// left, round at the ends, and opens its menu; one without entries
    /// opens nothing and has the focus (E55, E116), from which Left and Right
    /// go on also where another widget held it ([`Wait::lent`]), which under
    /// GTK's rule the title takes it from.
    pub(super) fn next_title(
        &mut self,
        right: bool,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        let next = (self.title).and_then(|title| beside(title, self.keys.len(), right));
        let Some(next) = next else {
            return;
        };
        if self.keys.get(next).is_some_and(Vec::is_empty) {
            self.close_all(layout, cursor, renderer, clipboard, shell);
            if gtk::is_rule(&self.look) {
                self.wait.take_title(next);
            } else {
                self.wait.at = Some(next);
                self.wait.lent = self.wait.others;
            }
        } else {
            self.wait.switch = Some(next);
            self.wait.keyed = None;
        }
        shell.request_redraw();
    }
}

impl Wait {
    /// Gives the title at `title` the bar's keyboard focus, no menu open,
    /// but where another widget holds the focus ([`Self::others`]), which
    /// has the keys again as the menu closes.
    pub(super) fn focus_title(&mut self, title: usize) {
        self.at = Some(title).filter(|_| !self.others);
        self.lent = false;
    }

    /// Hands `operation` the title that has the focused widget's keys
    /// ([`Self::lent`]) in a bar laid out at `bounds`, its titles' entries
    /// `keys`, and acts on the press it is given as [`Titles::closed`] does:
    /// the title whose menu opens opens it at the next event.
    pub(super) fn take_lent(
        &mut self,
        keys: &[Vec<KeyEntry>],
        bounds: Rectangle,
        operation: &mut dyn widget::Operation,
    ) {
        let Some(at) = self.at.filter(|_| self.lent) else {
            return;
        };
        let mut lent = crate::widgets::mnemonic::Lent {
            takes: |event| on_title(event, 0, 1).is_some(),
            pressed: None,
        };
        operation.custom(None, bounds, &mut lent);
        match (lent.pressed).and_then(|event| on_title(&event, at, keys.len())) {
            Some(OnTitle::To(title)) => self.at = Some(title),
            Some(OnTitle::Open) if keys.get(at).is_some_and(|rows| !rows.is_empty()) => {
                self.switch = Some(at);
            }
            Some(OnTitle::Open) | None => {}
        }
    }
}

/// The title beside `title` of `count`, on its right or its left, round at
/// the ends.
pub(super) fn beside(title: usize, count: usize, right: bool) -> Option<usize> {
    let ahead = if right { 1 } else { count.checked_sub(1)? };
    title.checked_add(ahead)?.checked_rem(count)
}

impl<Message, Renderer: iced_core::Renderer> ContextLed<'_, '_, Message, Renderer> {
    /// [`Delayed::refocus`] after the pointer, the submenus open before it
    /// from the rows `was`.
    pub(super) fn refocus(&mut self, was: &[usize]) {
        let now: Vec<usize> = self.wait.branches.iter().map(|branch| branch.row).collect();
        let mut focused = self.wait.focused;
        let current = self.wait.keyed.flatten();
        let Some(entries) = self.entries() else {
            return;
        };
        let current = refocused((was, current), &now, entries, &mut focused);
        self.wait.focused = focused;
        self.wait.keyed = Some(current);
    }

    /// [`Delayed::let_go`].
    pub(super) fn let_go(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        let Some(row) = released(event, self.wait.focused.held) else {
            return false;
        };
        self.wait.focused.held = None;
        let at = (self.wait.branches.len(), row);
        if !self.trigger(at, layout, cursor, renderer, clipboard, shell) {
            shell.request_redraw();
        }
        shell.capture_event();
        true
    }
}

/// What a key does on the title that holds the keyboard focus, no menu open
/// ([`Titles`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum OnTitle {
    /// Its menu opens.
    Open,
    /// The title at this index has the focus.
    To(usize),
}

/// What `event` does on the focused title `at` of `count`: Down, Enter and
/// Space open its menu, Left and Right go to the next title on the screen's
/// left and right, round at the ends (E55). `None` for every other key,
/// which goes on.
pub(super) fn on_title(event: &Event, at: usize, count: usize) -> Option<OnTitle> {
    let Event::Keyboard(keyboard::Event::KeyPressed {
        key: keyboard::Key::Named(named),
        modifiers,
        ..
    }) = event
    else {
        return None;
    };
    if !modifiers.is_empty() {
        return None;
    }
    match *named {
        Named::ArrowDown | Named::Enter | Named::Space => Some(OnTitle::Open),
        Named::ArrowRight => beside(at, count, true).map(OnTitle::To),
        Named::ArrowLeft => beside(at, count, false).map(OnTitle::To),
        _ => None,
    }
}

impl<Message, Renderer: iced_core::Renderer> Titles<'_, Message, Renderer> {
    /// Takes `event` while no menu is open: a press of the left button on a
    /// title opens its menu, and so does a key on the focused title
    /// ([`on_title`], [`gtk::on_title`]); a title without entries opens
    /// nothing (E55). Under GTK's rule F10 gives the first title the focus
    /// (GN-89.22). Whether it took it. Tab goes on and takes the focus off
    /// the title, which of WinUI's no row reads (GTK's: GN-89.23).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn closed(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) -> bool {
        let Some(wait) = state_mut::<Wait>(tree) else {
            return false;
        };
        let (gtk, rtl) =
            (self.look.as_deref()).map_or((false, false), |look| (gtk::is_rule(look), look.rtl));
        let count = self.keys.len();
        if gtk && gtk::asks_for_the_bar(event) && !shell.is_event_captured() {
            let Some(first) = bar_order(0, count, rtl).filter(|first| *first < count) else {
                return false;
            };
            if wait.at.is_none() {
                wait.take_title(first);
                let _took = wait.take_focus();
                shell.request_redraw();
            }
            shell.capture_event();
            return true;
        }
        let pressed = *event == Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
        let (title, focused) = if pressed {
            let Some(title) = title_at(layout, cursor) else {
                return false;
            };
            (title, Focused::by_pointer())
        } else {
            let Some(at) = wait.at.filter(|_| !wait.others || wait.lent) else {
                return false;
            };
            let does = if gtk {
                gtk::on_title(event, at, count, rtl)
            } else {
                on_title(event, at, count)
            };
            match does {
                Some(OnTitle::Open) => (at, Focused::by_key()),
                Some(OnTitle::To(title)) => {
                    wait.at = Some(title);
                    shell.request_redraw();
                    shell.capture_event();
                    return true;
                }
                None => {
                    let leaves = match event {
                        Event::Keyboard(keyboard::Event::KeyPressed { key, .. }) => {
                            wait.lent || *key == keyboard::Key::Named(Named::Tab)
                        }
                        _ => false,
                    };
                    if leaves {
                        wait.at = None;
                        wait.lent = false;
                        shell.request_redraw();
                    }
                    return false;
                }
            }
        };
        if self.keys.get(title).is_some_and(|rows| !rows.is_empty()) {
            self.switch(tree, title, layout, renderer, clipboard, shell, viewport);
            if let Some(wait) = state_mut::<Wait>(tree) {
                if !gtk {
                    wait.focused = focused;
                } else if pressed {
                    wait.press.begin_on_title();
                }
            }
        }
        shell.capture_event();
        true
    }
}

/// The ring `ring` round `bounds`, in a layer over `clip`.
pub(super) fn paint_focus<Renderer: iced_core::Renderer>(
    renderer: &mut Renderer,
    ring: Option<RingLook>,
    bounds: Rectangle,
    clip: Rectangle,
) {
    let Some(ring) = ring else {
        return;
    };
    renderer.with_layer(clip, |renderer| {
        for (quad, background) in [ring.quad(bounds), ring.inner_quad(bounds)]
            .into_iter()
            .flatten()
        {
            renderer.fill_quad(quad, background);
        }
    });
}
