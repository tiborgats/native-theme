//! A window's mnemonics (design ruling on mnemonics, §4 "Each lane", slices
//! 1 and 2): the controls read with mnemonics ([`super::Button::mnemonics`],
//! [`super::Checkbox::mnemonics`], [`super::Radio::mnemonics`],
//! [`super::TabBar::mnemonics`]) and the menu bar read with them
//! ([`super::MenuBar::mnemonics`]) offer their marks here while they are
//! drawn, and one keystroke interceptor asks core's
//! `native_theme::fonts::mnemonic_in_window` what an Alt+letter does with
//! the window's menus closed, as KDE's Qt Widgets do (kde-more.md K171,
//! K590, K605, K616 to K626, K644, K647 to K658).
//!
//! A control's offer lives as long as gpui keeps its element state, that
//! is while it is drawn: a control on a tab not shown, which gpui does not
//! draw, neither reacts nor counts in a tie, as Qt's hidden control (K624).
//! The controls take their turns in the order their offers were first made,
//! Qt's creation order; one drawn again after it was gone is made anew, and
//! comes last.

use std::borrow::Cow;
use std::collections::HashMap;
use std::rc::Rc;

use gpui::{
    AnyWindowHandle, App, ElementId, Entity, FocusHandle, Global, Keystroke, SharedString,
    Subscription, WeakEntity, Window,
};
use native_theme::fonts::{
    MnemonicAction, MnemonicControl, MnemonicEffect, MnemonicItem, MnemonicKey, MnemonicTarget,
    mnemonic_in_window, mnemonic_keys_active, qt_mnemonic, qt_strip_mnemonics,
};

use super::{MenuBar, ThemeSource, keys};

/// What a control does with the effect its mnemonic has on it.
pub(super) type Act = Rc<dyn Fn(MnemonicEffect, &mut Window, &mut App)>;

/// A control's mark as the keys see it, kept while the control is drawn.
pub(super) struct Offer {
    window: AnyWindowHandle,
    /// Its place in the order the offers were made.
    made: u64,
    control: MnemonicControl,
    /// Its focus, by which a dialog's controls are told from those under it.
    focus: Option<FocusHandle>,
    act: Act,
}

/// What a letter's previous press went to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Last {
    /// The control whose offer was made at this place.
    Control(u64),
    /// The bar's title at this index.
    Title(usize),
}

/// The application's mnemonics: every window's offers and bars, and each
/// letter's previous press, kept for the whole process, as K605 measured
/// the titles' turns going on in a new window.
#[derive(Default)]
struct Mnemonics {
    made: u64,
    offers: Vec<WeakEntity<Offer>>,
    bars: Vec<(AnyWindowHandle, WeakEntity<MenuBar>)>,
    last: HashMap<char, Last>,
    keys: Option<Subscription>,
}

impl Global for Mnemonics {}

/// `keystroke` as the mnemonics see it: a key that types one character, not
/// a control character (Enter's, Tab's), with Alt and Shift held or not;
/// `None` for any other key and with Control, the platform key or Fn held,
/// which were not measured as mnemonic keys. The character read is the one
/// the key types (`key_char`), so AltGr's, which holds no Alt under X11 and
/// Wayland, is its own.
pub(super) fn mnemonic_key(keystroke: &Keystroke) -> Option<MnemonicKey> {
    let held = keystroke.modifiers;
    if held.control || held.platform || held.function {
        return None;
    }
    let one = |text: &str| {
        let mut chars = text.chars();
        chars.next().filter(|_| chars.next().is_none())
    };
    let ch = match keystroke.key_char.as_deref() {
        Some(typed) => one(typed),
        None if keystroke.key == "space" => Some(' '),
        None => one(&keystroke.key),
    }
    .filter(|ch| !ch.is_control())?;
    Some(MnemonicKey::Char {
        ch,
        alt: held.alt,
        shift: held.shift,
    })
}

/// Whether the installed theme's labels take mnemonic keys: it states a
/// mnemonic mode ([`mnemonic_keys_active`]).
pub(super) fn mnemonic_keys_on(cx: &App) -> bool {
    ThemeSource::of(cx)
        .is_some_and(|ThemeSource::Next(r)| mnemonic_keys_active(r.typography.mnemonic_underline))
}

/// `label` as shown where it is read with mnemonics (`read`): its marks
/// stripped (`qt_strip_mnemonics`); else as written.
pub(super) fn shown(label: &SharedString, read: bool) -> SharedString {
    if !read {
        return label.clone();
    }
    match qt_strip_mnemonics(label) {
        Cow::Borrowed(_) => label.clone(),
        Cow::Owned(text) => text.into(),
    }
}

/// The character `label` marks, by Qt's rule (`qt_mnemonic`).
pub(super) fn mark_of(label: &str) -> Option<char> {
    qt_mnemonic(label).map(|(mark, _)| mark)
}

/// Offers the control keyed `id` to its window's mnemonics while it is
/// drawn: its mark, state and kind (`control`), its focus, and what it does
/// with an effect (`act`).
pub(super) fn offer(
    id: impl Into<ElementId>,
    control: MnemonicControl,
    focus: Option<&FocusHandle>,
    act: Act,
    window: &mut Window,
    cx: &mut App,
) {
    let at = window.window_handle();
    let offer: Entity<Offer> = window.use_keyed_state(id, cx, |_, cx| {
        let made = {
            let all = cx.default_global::<Mnemonics>();
            all.made = all.made.saturating_add(1);
            all.made
        };
        let own = cx.weak_entity();
        cx.default_global::<Mnemonics>().offers.push(own);
        Offer {
            window: at,
            made,
            control,
            focus: focus.cloned(),
            act: act.clone(),
        }
    });
    offer.update(cx, |offer, _| {
        offer.control = control;
        offer.focus = focus.cloned();
        offer.act = act;
    });
    hear(cx);
}

/// Takes `bar`, read with mnemonics, as its window's bar for the keys.
pub(super) fn offer_bar(bar: WeakEntity<MenuBar>, window: &Window, cx: &mut App) {
    let at = window.window_handle();
    let all = cx.default_global::<Mnemonics>();
    all.bars.retain(|(_, held)| held.upgrade().is_some());
    if !all.bars.iter().any(|(_, held)| *held == bar) {
        all.bars.push((at, bar));
    }
    hear(cx);
}

/// The window's bar read with mnemonics, where it has one.
fn bar_of(window: &Window, cx: &App) -> Option<Entity<MenuBar>> {
    let at = window.window_handle();
    cx.try_global::<Mnemonics>()?
        .bars
        .iter()
        .filter(|(on, _)| *on == at)
        .find_map(|(_, bar)| bar.upgrade())
}

/// The titles of the window's bar read with mnemonics, for a menu that
/// takes them as a bar's menu does (K643); none without such a bar.
pub(super) fn bar_titles(window: &Window, cx: &App) -> Rc<[MnemonicItem]> {
    bar_of(window, cx).map_or_else(|| Rc::from([]), |bar| bar.read(cx).mnemonic_titles())
}

/// Installs the interceptor once.
fn hear(cx: &mut App) {
    if cx.default_global::<Mnemonics>().keys.is_some() {
        return;
    }
    let keys = cx.intercept_keystrokes(|event, window, cx| {
        if event.keystroke.is_modifier_key() {
            return;
        }
        if pressed(&event.keystroke, window, cx) {
            window.prevent_default();
            cx.stop_propagation();
        }
    });
    cx.default_global::<Mnemonics>().keys = Some(keys);
}

/// Does what `keystroke` does to the window with its menus closed as a
/// mnemonic ([`mnemonic_in_window`]); whether it took the key. Only where
/// the theme states a mode, no menu of the bar is open and no popup has the
/// focus, which take their own keys. While a dialog or a sheet is open, as
/// Qt's dialog is a window of its own, only the controls in it count, and no
/// title.
fn pressed(keystroke: &Keystroke, window: &mut Window, cx: &mut App) -> bool {
    if !mnemonic_keys_on(cx) || keys::within(keys::POPUP, window) {
        return false;
    }
    let Some(key) = mnemonic_key(keystroke) else {
        return false;
    };
    let bar = bar_of(window, cx);
    if bar
        .as_ref()
        .is_some_and(|bar| bar.read(cx).open_menu().is_some())
    {
        return false;
    }
    let modal = super::overlay::modal_shown(window, cx);
    let holder = if modal {
        match super::overlay::modal_holder(window, cx) {
            Some(holder) => Some(holder),
            None => return false,
        }
    } else {
        None
    };
    let at = window.window_handle();
    let mut offers: Vec<Entity<Offer>> = match cx.try_global::<Mnemonics>() {
        Some(all) => all.offers.iter().filter_map(WeakEntity::upgrade).collect(),
        None => return false,
    };
    offers.retain(|offer| {
        let offer = offer.read(cx);
        offer.window == at
            && holder.as_ref().is_none_or(|holder| {
                offer
                    .focus
                    .as_ref()
                    .is_some_and(|focus| holder.contains(focus, window))
            })
    });
    offers.sort_by_key(|offer| offer.read(cx).made);
    let controls: Vec<MnemonicControl> = offers.iter().map(|o| o.read(cx).control).collect();
    let titles = match (&bar, modal) {
        (Some(bar), false) => bar.read(cx).mnemonic_titles(),
        _ => Rc::from([]),
    };
    let letter = match key {
        MnemonicKey::Char { ch, .. } => ch.to_lowercase().next(),
        _ => None,
    };
    let held = letter.and_then(|letter| cx.try_global::<Mnemonics>()?.last.get(&letter).copied());
    let last = held.and_then(|held| match held {
        Last::Title(ix) => (ix < titles.len()).then_some(MnemonicTarget::Title(ix)),
        Last::Control(made) => offers
            .iter()
            .position(|offer| offer.read(cx).made == made)
            .map(MnemonicTarget::Control),
    });
    let action = mnemonic_in_window(&controls, &titles, key, last);
    let went = match action {
        Some(MnemonicAction::OpenTitle(ix)) => match bar {
            Some(bar) => {
                bar.update(cx, |bar, cx| bar.open(ix, true, window, cx));
                Last::Title(ix)
            }
            None => return false,
        },
        Some(MnemonicAction::LightTitle(ix)) => match bar {
            Some(bar) => {
                bar.update(cx, |bar, cx| bar.light(ix, window, cx));
                Last::Title(ix)
            }
            None => return false,
        },
        Some(MnemonicAction::Control(ix, effect)) => match offers.get(ix) {
            Some(offer) => {
                let (act, made) = {
                    let offer = offer.read(cx);
                    (offer.act.clone(), offer.made)
                };
                act(effect, window, cx);
                Last::Control(made)
            }
            None => return false,
        },
        Some(MnemonicAction::Nothing) => return true,
        _ => return false,
    };
    if let Some(letter) = letter {
        cx.default_global::<Mnemonics>().last.insert(letter, went);
    }
    true
}
