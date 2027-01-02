//! Alt and a letter across a window (design-mnemonics slice 2): the
//! controls whose labels mark a letter and the menu bar's titles, asked of
//! `native_theme::fonts::mnemonic_in_window` as one window, and
//! [`MnemonicLine`], the label such a control shows.
//!
//! A control hands a [`Spot`] to an operation (`Operation::custom`) just
//! before its focus; the menu bar hands a [`BarSpot`]. On a key press
//! [`super::window_scale`] collects them in the order the operation meets
//! them, which is the order iced lays the controls out in, asks core, and
//! marks the control that takes the key ([`dispatch`]), which then acts on
//! the same press.

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::time::Duration;

use iced_core::layout::{self, Layout};
use iced_core::widget::operation::Focusable;
use iced_core::widget::{Id, Operation, Tree, tree};
use iced_core::{
    Clipboard, Color, Element, Event, Font, Length, Point, Rectangle, Shell, Size, Theme, Vector,
    Widget, keyboard, mouse, overlay, renderer, text,
};
use native_theme::fonts::{
    self, MnemonicAction, MnemonicControl, MnemonicControlKind, MnemonicEffect, MnemonicItem,
    MnemonicKey, MnemonicLineHost, MnemonicTarget,
};
use native_theme::{MnemonicUnderline, ResolvedTheme, TextStyle};

use super::marked::{Marks, Place, TextLook};
use super::text_field::{state_mut, state_of};
use super::text_line::TextLine;
use held::AltHeld;

pub(crate) mod held;

/// What a control whose label marks a letter hands an operation just
/// before its focus (`Operation::custom`): the control as the keys see it,
/// whether it takes the focus, and the effect a press of its letter has on
/// it, which [`dispatch`] sets on the control that takes the press.
#[derive(Clone, Debug)]
pub(crate) struct Spot {
    pub(crate) control: MnemonicControl,
    pub(crate) takes_focus: bool,
    /// Which control it is ([`owner`]): an operation can meet one twice, as
    /// `iced_aw`'s `ContextMenu` hands its open menu's content to the
    /// window's operation and the menu, an overlay, hands it too.
    owner: Which,
    /// A label's buddy, the widget its letter gives the focus to.
    buddy: Option<Id>,
    pub(crate) effect: Option<MnemonicEffect>,
    /// The control's effect is set anew, to [`Spot::effect`]: on a key
    /// press [`dispatch`] clears every control's before it marks one, and
    /// no other operation changes it.
    pub(crate) set: bool,
}

/// Which control a [`Spot`] is: where its widget's tree stands, and its
/// place among the controls that widget hands.
pub(crate) type Which = (usize, usize);

/// Which control ([`Which`]) is the one at `index` among those the widget
/// whose tree is `tree` hands.
pub(crate) fn owner(tree: &Tree, index: usize) -> Which {
    (std::ptr::from_ref(tree).addr(), index)
}

impl Spot {
    /// The spot of a control `control`, which takes the focus where
    /// `takes_focus`, `owner` ([`owner`]).
    pub(crate) fn new(control: MnemonicControl, takes_focus: bool, owner: Which) -> Self {
        Self {
            control,
            takes_focus,
            owner,
            buddy: None,
            effect: None,
            set: false,
        }
    }
}

/// What a disabled control that takes the focus while enabled hands an
/// operation (`Operation::custom`) in place of its focus, with its id:
/// iced's operations meet no disabled widget's focus, or meet it as an
/// enabled one's (`text_input`), where a group box's letter stops at a
/// disabled child in front (K657) and a label's gives a disabled buddy
/// nothing (K658).
pub(crate) struct Disabled(pub(crate) Option<Id>);

/// What a menu bar hands an operation where its titles take Alt and their
/// letters (enabled, shown, the theme's mnemonics taking keys): its titles
/// in the bar's order, and whether one of its menus is open, while which a
/// letter goes on past every title and control (K694, K695).
#[derive(Clone, Debug)]
pub(crate) struct BarSpot {
    pub(crate) titles: Vec<MnemonicItem>,
    pub(crate) open: bool,
}

/// What a menu bar hands an operation while one of its titles has the keys
/// of the widget that holds the focus: whether it takes a key press, and the
/// press [`lend`] gives it, which it acts on once the operation is back.
pub(crate) struct Lent {
    pub(crate) takes: fn(&Event) -> bool,
    pub(crate) pressed: Option<Event>,
}

/// The operation that gives `event` to the title that has the keys.
struct Lend<'e> {
    event: &'e Event,
    taken: bool,
}

impl Operation for Lend<'_> {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn custom(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Any) {
        if let Some(lent) = state.downcast_mut::<Lent>()
            && !self.taken
            && (lent.takes)(self.event)
        {
            lent.pressed = Some(self.event.clone());
            self.taken = true;
        }
    }
}

/// Gives the key press `event` to the title of a bar that has the keys of
/// the focused widget ([`Lent`]), before that widget, which asks for no
/// captured event (iced_widget 0.14.2 `src/text_input.rs`), is handed it;
/// whether a title took it. `operate` goes through the window's widgets.
pub(crate) fn lend(event: &Event, operate: impl FnOnce(&mut dyn Operation)) -> bool {
    let mut lend = Lend {
        event,
        taken: false,
    };
    operate(&mut lend);
    lend.taken
}

thread_local! {
    /// Each letter's last target, in lower case: the control or title its
    /// Alt+letter last went to in any window of the thread, which takes the
    /// letter's next press on from there where several share it (K605,
    /// K621, K622). One state for the thread, as `menu`'s bar has kept it
    /// for its titles (K605); two windows sharing it at once was not
    /// measured.
    static LAST: RefCell<Vec<(char, MnemonicTarget)>> = const { RefCell::new(Vec::new()) };
    /// What the window's [`dispatch`] answered for the key press being
    /// handed to its widgets: `Some(action)` where it asked core, `None`
    /// where it did not (no control marks a letter in the window).
    static DISPATCHED: Cell<Option<Option<MnemonicAction>>> = const { Cell::new(None) };
    /// The key presses the windows' overlays hold back for their windows'
    /// dispatch ([`defers`]), in the order held: iced hands a batch of
    /// events to the overlays one after another, then the same ones to the
    /// windows' widgets, so each window takes back, one for one, the
    /// presses its own overlays held (review 44, M1).
    static HELD: RefCell<Vec<Held>> = const { RefCell::new(Vec::new()) };
    /// Whether a window hands a press its overlays held back to them
    /// ([`forwarding`]).
    static FORWARDING: Cell<bool> = const { Cell::new(false) };
}

/// A key press an overlay holds back.
struct Held {
    /// The event's address, the same in the overlays' pass and the
    /// widgets' where iced hands both the one batch.
    press: usize,
    /// The address of the tree of the [`super::window_scale`] whose overlay
    /// held it.
    window: usize,
    /// The event, which tells the press where it was handed on as a copy.
    event: Event,
}

/// Whether an overlay of a [`super::window_scale`] holds `event` back, so
/// that the window under it asks core first, with the overlay's controls
/// among its own ([`dispatch`]), and then hands it the press
/// ([`forwarding`]): iced hands an overlay each event before the window's
/// widgets, so that a control in it, marked after, would not act on the
/// press. Alt and a letter, where `operate`, the overlay's operation, meets a
/// control that marks a letter and no open menu, or another overlay held
/// this press back; never while a window hands it on. `window` is the
/// address of the window's tree, which [`deferred`] is asked with.
pub(crate) fn defers(
    event: &Event,
    window: usize,
    operate: impl FnOnce(&mut dyn Operation),
) -> bool {
    if FORWARDING.with(Cell::get) || dispatched().is_some() {
        return false;
    }
    let Event::Keyboard(keyboard::Event::KeyPressed {
        key,
        modified_key,
        modifiers,
        ..
    }) = event
    else {
        return false;
    };
    let Some(MnemonicKey::Char { alt: true, .. }) = mnemonic_key(key, modified_key, *modifiers)
    else {
        return false;
    };
    let press = std::ptr::from_ref(event).addr();
    let already = HELD.with(|held| {
        held.try_borrow()
            .is_ok_and(|held| held.iter().any(|each| each.press == press))
    });
    if !already {
        let mut collect = Collect::default();
        operate(&mut collect);
        if collect.controls.is_empty() || collect.open {
            return false;
        }
    }
    // Held only where the window can be told, so that a press is never
    // held and then lost. A press another event at its address left held
    // (one that an overlay outside the window took, so the window never
    // asked) is dropped (review 45, minor 3).
    HELD.with(|held| {
        held.try_borrow_mut().is_ok_and(|mut held| {
            held.retain(|each| each.press != press || each.event == *event);
            if !held
                .iter()
                .any(|each| each.press == press && each.window == window)
            {
                held.push(Held {
                    press,
                    window,
                    event: event.clone(),
                });
            }
            true
        })
    })
}

/// Whether an overlay of the window whose tree lies at `window` held
/// `event` back ([`defers`]), forgotten once asked: the press held at the
/// event's address where it is that event, else the first held of an equal
/// event, where the event reaches the window as a copy. A press held at
/// that address that is another event (one left held when an overlay
/// outside the window took it) is not this one (review 45, minor 3).
pub(crate) fn deferred(event: &Event, window: usize) -> bool {
    let press = std::ptr::from_ref(event).addr();
    HELD.with(|held| {
        held.try_borrow_mut().is_ok_and(|mut held| {
            let at = held
                .iter()
                .position(|each| {
                    each.window == window && each.press == press && each.event == *event
                })
                .or_else(|| {
                    held.iter()
                        .position(|each| each.window == window && each.event == *event)
                });
            at.map(|at| held.remove(at)).is_some()
        })
    })
}

/// The window handing a press its overlays held back to them
/// ([`forwarding`]), until it is dropped.
pub(crate) struct Forwarding;

impl Drop for Forwarding {
    fn drop(&mut self) {
        let _ = FORWARDING.try_with(|cell| cell.set(false));
    }
}

/// The window hands the press its overlays held back to them
/// ([`defers`]) while what this returns is kept.
#[must_use = "the overlays take the press only while what this returns is kept"]
pub(crate) fn forwarding() -> Forwarding {
    FORWARDING.with(|cell| cell.set(true));
    Forwarding
}

/// `letter`'s last target ([`LAST`]).
pub(crate) fn last(letter: char) -> Option<MnemonicTarget> {
    LAST.with(|letters| {
        let letters = letters.try_borrow().ok()?;
        letters
            .iter()
            .find(|(each, _)| *each == letter)
            .map(|&(_, target)| target)
    })
}

/// Keeps `target` as `letter`'s last ([`LAST`]).
pub(crate) fn set_last(letter: char, target: MnemonicTarget) {
    LAST.with(|letters| {
        if let Ok(mut letters) = letters.try_borrow_mut() {
            match letters.iter_mut().find(|(each, _)| *each == letter) {
                Some(last) => last.1 = target,
                None => letters.push((letter, target)),
            }
        }
    });
}

/// Forgets `letter`'s last target ([`LAST`]).
fn forget_last(letter: char) {
    LAST.with(|letters| {
        if let Ok(mut letters) = letters.try_borrow_mut() {
            letters.retain(|(each, _)| *each != letter);
        }
    });
}

/// How many of `controls`, enabled and shown, and of `titles`, enabled or
/// not, mark `letter` (in lower case): the letter's owners, whose turns a
/// press moves where they are more than one.
fn owners(controls: &[MnemonicControl], titles: &[MnemonicItem], letter: char) -> usize {
    let marks = |mark: Option<char>| mark.map(letter_of) == Some(letter);
    let controls = controls
        .iter()
        .filter(|control| control.enabled && control.shown && marks(control.mark))
        .count();
    let titles = titles.iter().filter(|title| marks(title.mark)).count();
    controls.saturating_add(titles)
}

/// The letter a mnemonic key types, in lower case.
pub(crate) fn letter_of(ch: char) -> char {
    ch.to_lowercase().next().unwrap_or(ch)
}

/// What the window's [`dispatch`] answered for the key press being handed
/// to its widgets now: `None` where it asked nothing, the bar then asking
/// core alone, and a `window_scale` inside the window asking nothing again.
pub(crate) fn dispatched() -> Option<Option<MnemonicAction>> {
    DISPATCHED.with(Cell::get)
}

/// What a key pressed with `modifiers` is to the mnemonics: Alt alone, or
/// the character it types with Alt and Shift held or not (Space types a
/// space: K600); `None` with Ctrl or the logo key held, which were not
/// measured as mnemonic keys (`native_theme::fonts::MnemonicKey`), and for
/// every other key. The character is the one `modified` types, the key
/// with Shift and AltGr applied: iced_winit 0.14.1 hands `key` without
/// them and no AltGr flag, so AltGr+o, `ó` on a Polish layout, is no `o`
/// (review 38, S1); Alt does not change it.
pub(crate) fn mnemonic_key(
    key: &keyboard::Key,
    modified: &keyboard::Key,
    modifiers: keyboard::Modifiers,
) -> Option<MnemonicKey> {
    if modifiers.control() || modifiers.logo() {
        return None;
    }
    let ch = match (key, modified) {
        (keyboard::Key::Named(keyboard::key::Named::Alt), _) => return Some(MnemonicKey::Alt),
        (keyboard::Key::Named(keyboard::key::Named::Space), _) => ' ',
        (keyboard::Key::Character(_), keyboard::Key::Character(text)) => text.chars().next()?,
        _ => return None,
    };
    Some(MnemonicKey::Char {
        ch,
        alt: modifiers.alt(),
        shift: modifiers.shift(),
    })
}

/// The controls and the bar's titles an operation meets, in its order.
#[derive(Default)]
struct Collect {
    controls: Vec<MnemonicControl>,
    /// Which each control is, in the controls' order: a control met again
    /// is not counted again.
    owners: Vec<Which>,
    /// Each control's buddy, in the controls' order.
    buddies: Vec<Option<Id>>,
    titles: Option<Vec<MnemonicItem>>,
    /// A bar's menu is open.
    open: bool,
}

impl Operation for Collect {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn custom(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Any) {
        if let Some(spot) = state.downcast_mut::<Spot>() {
            if !self.owners.contains(&spot.owner) {
                self.controls.push(spot.control);
                self.owners.push(spot.owner);
                self.buddies.push(spot.buddy.clone());
            }
            spot.set = true;
        } else if let Some(bar) = state.downcast_mut::<BarSpot>() {
            self.open |= bar.open;
            if self.titles.is_none() {
                self.titles = Some(bar.titles.clone());
            }
        }
    }
}

/// Sets `effect` on the control `target` ([`Which`]) and, where the effect
/// gives the focus, finds the focusable widget that takes it: the control's
/// own (the focusable it hands right after its spot), a group box's first
/// focusable child (met inside the box's traversal), or a label's buddy (by
/// its id, before the label or after it).
struct Mark {
    target: Which,
    effect: MnemonicEffect,
    /// The marked label's buddy.
    buddy: Option<Id>,
    /// The focusable that takes the focus, by where its state stands.
    found: Option<usize>,
    /// The next focusable met is the marked control's own.
    next: bool,
    /// How deep in the traversal the operation is.
    depth: usize,
    /// The depth of the marked group box while its children are met.
    within: Option<usize>,
}

impl Mark {
    fn new(target: Which, effect: MnemonicEffect, buddy: Option<Id>) -> Self {
        Self {
            target,
            effect,
            buddy: buddy.filter(|_| effect == MnemonicEffect::FocusBuddy),
            found: None,
            next: false,
            depth: 0,
            within: None,
        }
    }
}

/// Where a focusable widget's state stands, which tells it from the others
/// where an operation meets it twice ([`Spot::owner`]).
fn place_of(state: &dyn Focusable) -> usize {
    std::ptr::from_ref(state).cast::<()>().addr()
}

/// Whether `effect` gives a widget the focus.
pub(crate) fn focuses(effect: MnemonicEffect) -> bool {
    matches!(
        effect,
        MnemonicEffect::ToggleAndFocus
            | MnemonicEffect::CheckAndFocus
            | MnemonicEffect::Focus
            | MnemonicEffect::FocusFirstChild
            | MnemonicEffect::FocusBuddy
    )
}

impl Operation for Mark {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        self.depth = self.depth.saturating_add(1);
        operate(self);
        self.depth = self.depth.saturating_sub(1);
        if self.within == Some(self.depth) {
            self.within = None;
        }
    }

    fn custom(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Any) {
        if let Some(spot) = state.downcast_mut::<Spot>() {
            if spot.owner == self.target {
                spot.effect = Some(self.effect);
                spot.set = true;
                match self.effect {
                    MnemonicEffect::FocusFirstChild => self.within = Some(self.depth),
                    effect => self.next = spot.takes_focus && focuses(effect),
                }
            }
        } else if let Some(Disabled(id)) = state.downcast_ref::<Disabled>() {
            // A disabled child in front stops a group box's letter, and a
            // disabled buddy takes nothing (K657, K658).
            if self.found.is_none() {
                self.within = None;
            }
            if self.buddy.is_some() && id.as_ref() == self.buddy.as_ref() {
                self.buddy = None;
            }
        }
    }

    fn focusable(&mut self, id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Focusable) {
        let next = std::mem::take(&mut self.next);
        let buddy = self.buddy.is_some() && id == self.buddy.as_ref();
        if self.found.is_none() && (next || buddy || self.within.is_some()) {
            self.found = Some(place_of(state));
        }
    }
}

/// Gives the focus to the focusable widget whose state stands at `place`
/// ([`place_of`]) and takes it from every other, as iced's own focus
/// operation does.
struct FocusAt(usize);

impl Operation for FocusAt {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn focusable(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Focusable) {
        if place_of(state) == self.0 {
            state.focus();
        } else {
            state.unfocus();
        }
    }
}

/// What [`super::window_scale`] does with an event after [`dispatch`].
pub(crate) enum Dispatch {
    /// It hands the event on as it would without mnemonics.
    On,
    /// The key is used up: it hands it to no widget.
    UsedUp,
    /// The key is used up where the dispatch acted itself, the focus
    /// perhaps moved: it hands it to no widget and redraws.
    Taken,
    /// It hands the event on while [`dispatched`] answers `action`.
    Answered(Option<MnemonicAction>),
}

/// Alt and a letter pressed in a window whose widgets `operate` goes
/// through, asked of `native_theme::fonts::mnemonic_in_window` with the
/// controls and the bar's titles that mark letters in the order the
/// operation meets them and the letter's last target ([`LAST`]); a last
/// target no longer among the letter's owners (a control gone, or another
/// in its place) is dropped and core asked again without it. Where no
/// control marks a letter the window asks nothing and the bar answers
/// alone, as before. The control core names is marked with its effect,
/// which it takes on the same press; a title's action goes to the bar
/// ([`dispatched`]).
pub(crate) fn dispatch(event: &Event, mut operate: impl FnMut(&mut dyn Operation)) -> Dispatch {
    let Event::Keyboard(keyboard::Event::KeyPressed {
        key,
        modified_key,
        modifiers,
        ..
    }) = event
    else {
        return Dispatch::On;
    };
    // Every key press clears the controls' marks, so that none outlives
    // the press it was made for.
    let mut collect = Collect::default();
    operate(&mut collect);
    let Some(key @ MnemonicKey::Char { ch, alt: true, .. }) =
        mnemonic_key(key, modified_key, *modifiers)
    else {
        return Dispatch::On;
    };
    if collect.controls.is_empty() || collect.open {
        return Dispatch::On;
    }
    let letter = letter_of(ch);
    let titles = collect.titles.unwrap_or_default();
    let ask = |last| fonts::mnemonic_in_window(&collect.controls, &titles, key, last);
    let action = match last(letter) {
        Some(before) => ask(Some(before)).or_else(|| ask(None)),
        None => ask(None),
    };
    // A press to a letter one control or title marks alone is no tie's
    // turn: the turns start again from the first once several share it.
    // Measured only for presses made while the bar was hidden or disabled,
    // whose titles then took no letter (K692, K693; core's doc of
    // `mnemonic_in_window`); for a control disabled and enabled again, or
    // hidden and shown, forgetting the turn is not measured, and keeping it
    // was not either.
    if let Some(target) = action.and_then(MnemonicAction::target) {
        if owners(&collect.controls, &titles, letter) > 1 {
            set_last(letter, target);
        } else {
            forget_last(letter);
        }
    }
    match action {
        Some(MnemonicAction::Nothing) => Dispatch::UsedUp,
        Some(MnemonicAction::Control(target, effect)) => {
            let Some(&which) = collect.owners.get(target) else {
                return Dispatch::Answered(action);
            };
            let buddy = collect.buddies.get(target).cloned().flatten();
            let mut mark = Mark::new(which, effect, buddy);
            operate(&mut mark);
            if let Some(place) = mark.found {
                operate(&mut FocusAt(place));
            }
            match effect {
                // A group box or a label acts by the focus alone, and takes
                // the key where nothing takes the focus too (K657, K658).
                MnemonicEffect::FocusFirstChild | MnemonicEffect::FocusBuddy => Dispatch::Taken,
                _ => Dispatch::Answered(action),
            }
        }
        _ => Dispatch::Answered(action),
    }
}

/// [`dispatched`] answering what it was given until it is dropped.
pub(crate) struct Answered(Option<Option<MnemonicAction>>);

impl Drop for Answered {
    fn drop(&mut self) {
        let _ = DISPATCHED.try_with(|cell| cell.set(self.0));
    }
}

/// [`dispatched`] answering `answer` until what this returns is dropped.
#[must_use = "the answer stands only while what this returns is kept"]
pub(crate) fn dispatching(answer: Option<MnemonicAction>) -> Answered {
    Answered(DISPATCHED.with(|cell| cell.replace(Some(answer))))
}

/// Whether a control marked with `effect` publishes its message: a push
/// button clicked, a check box toggled, a radio button checked; not one
/// that takes the focus alone.
pub(crate) fn publishes(effect: MnemonicEffect) -> bool {
    matches!(
        effect,
        MnemonicEffect::Click | MnemonicEffect::ToggleAndFocus | MnemonicEffect::CheckAndFocus
    )
}

/// A control's label read as KDE's Qt reads one with mnemonics: `&Save`
/// shows `Save` and marks the S, `&&` shows a literal `&`
/// (`native_theme::fonts::qt_strip_mnemonics`). It lays out as a
/// [`TextLine`] of the text it shows, and draws as one while its line does
/// not show; while it shows (`typography.mnemonic_underline`: always, or
/// while Alt is held, from `typography.mnemonic_delay_ms` after it went
/// down where the theme states that, the key itself acting at once) the
/// marked character is underlined where KDE's Qt
/// draws a control's line (kde-more.md K667 to K669, K709), the text drawn
/// in Qt's pieces, a push button's centred on their summed width (K707),
/// where the theme states `typography.mnemonic_line` `QtBand`; else
/// unsplit.
///
/// Give it to [`super::Button::mnemonic`], [`super::Checkbox::mnemonic`],
/// [`super::Radio::mnemonic`] or [`super::TabBar::mnemonic`], or make it a
/// buddy's label ([`MnemonicLine::buddy`]), which take Alt and its letter
/// across the window under a [`super::window_scale`];
/// [`super::group_box_mnemonic`] reads its title as one.
///
/// Requires the `widgets` feature (on by default).
#[derive(Clone, Debug)]
pub struct MnemonicLine {
    line: TextLine<'static>,
    content: String,
    marks: Marks,
    look: TextLook,
    mode: Option<MnemonicUnderline>,
    delay: Option<Duration>,
    place: Place,
}

impl MnemonicLine {
    /// `label` in `style`, a text style of the theme `r`, read as Qt reads
    /// a label with mnemonics.
    pub fn new(r: &ResolvedTheme, style: &TextStyle, label: &str) -> Self {
        let (content, marks) = Marks::read(label);
        Self {
            line: TextLine::new(r, style, content.clone()),
            content,
            marks,
            look: TextLook::of(r, style),
            mode: r.typography.mnemonic_underline,
            delay: held::alt_delay(r),
            place: Place::Start,
        }
    }

    /// The text's colour in place of the one round it ([`TextLine::color`]).
    #[must_use]
    pub fn color(mut self, color: impl Into<Color>) -> Self {
        self.line = self.line.color(color);
        self
    }

    /// The character the label marks, where its theme's mnemonics take keys
    /// (`native_theme::fonts::mnemonic_keys_active`).
    pub(crate) fn key(&self) -> Option<char> {
        self.marks
            .key
            .filter(|_| fonts::mnemonic_keys_active(self.mode))
    }

    /// The label centred in its room, as a push button's.
    pub(crate) fn centred(mut self) -> Self {
        self.place = Place::Centre;
        self
    }

    /// The label of the widget named `buddy`, as a Qt label with a buddy:
    /// under a [`super::window_scale`] Alt and its
    /// letter give the focus to the buddy, and nothing else changes; where
    /// the buddy takes no focus (disabled, not in the window, or no
    /// focusable widget) nothing changes and the key is used up
    /// (`native_theme::fonts::MnemonicEffect::FocusBuddy`, K620, K658). A
    /// label sharing its letter with other controls gives the focus on its
    /// turn. A disabled buddy is told where it is this crate's push button,
    /// check box, radio button or text field; another is focused where
    /// iced's operations meet its focus.
    pub fn buddy<'a, Message, Renderer>(
        self,
        buddy: impl Into<Id>,
    ) -> Element<'a, Message, Theme, Renderer>
    where
        Message: 'a,
        Renderer: text::Renderer<Font = Font> + 'a,
    {
        let control = MnemonicControl::new(self.key(), true, true, MnemonicControlKind::Label);
        Element::new(Owner {
            control,
            buddy: Some(buddy.into()),
            inner: self.into(),
        })
    }
}

/// An element that owns a letter for the window's controls without being
/// a focusable widget itself: a label with a buddy, or a group box. It
/// hands its spot to an operation and then has its content met inside its
/// own traversal, which [`Mark`] reads as a group box's children.
pub(crate) struct Owner<'a, Message, Renderer> {
    pub(crate) control: MnemonicControl,
    pub(crate) buddy: Option<Id>,
    pub(crate) inner: Element<'a, Message, Theme, Renderer>,
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Owner<'_, Message, Renderer>
where
    Renderer: renderer::Renderer,
{
    fn tag(&self) -> tree::Tag {
        self.inner.as_widget().tag()
    }

    fn state(&self) -> tree::State {
        self.inner.as_widget().state()
    }

    fn children(&self) -> Vec<Tree> {
        self.inner.as_widget().children()
    }

    fn diff(&self, tree: &mut Tree) {
        self.inner.as_widget().diff(tree);
    }

    fn size(&self) -> Size<Length> {
        self.inner.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.inner.as_widget().size_hint()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.inner.as_widget_mut().layout(tree, renderer, limits)
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.inner
            .as_widget()
            .draw(tree, renderer, theme, style, layout, cursor, viewport);
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        if self.control.mark.is_some() {
            let mut spot = Spot::new(self.control, false, owner(tree, 0));
            spot.buddy.clone_from(&self.buddy);
            operation.custom(None, layout.bounds(), &mut spot);
        }
        operation.traverse(&mut |operation| {
            self.inner
                .as_widget_mut()
                .operate(tree, layout, renderer, operation);
        });
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        self.inner.as_widget_mut().update(
            tree, event, layout, cursor, renderer, clipboard, shell, viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.inner
            .as_widget()
            .mouse_interaction(tree, layout, cursor, viewport, renderer)
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        self.inner
            .as_widget_mut()
            .overlay(tree, layout, renderer, viewport, translation)
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for MnemonicLine
where
    Renderer: text::Renderer<Font = Font>,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<AltHeld>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(AltHeld::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(
            &self.line as &dyn Widget<Message, Theme, Renderer>,
        )]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&[&self.line as &dyn Widget<Message, Theme, Renderer>]);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        match tree.children.first_mut() {
            Some(child) => {
                Widget::<Message, Theme, Renderer>::layout(&mut self.line, child, renderer, limits)
            }
            None => layout::Node::new(Size::ZERO),
        }
    }

    fn operate(
        &mut self,
        _tree: &mut Tree,
        layout: Layout<'_>,
        _renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.text(None, layout.bounds(), &self.content);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _renderer: &Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        if let Some(alt) = state_mut::<AltHeld>(tree) {
            let shown = |alt: &AltHeld| fonts::mnemonic_line_shown(self.mode, alt.counts());
            let before = shown(alt);
            alt.see(event, self.delay, shell);
            if shown(alt) != before {
                shell.request_redraw();
            }
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let alt = state_of::<AltHeld>(tree).is_some_and(|alt| alt.counts());
        let shown = self.marks.key.is_some() && fonts::mnemonic_line_shown(self.mode, alt);
        if !shown {
            if let Some(child) = tree.children.first() {
                Widget::<Message, Theme, Renderer>::draw(
                    &self.line, child, renderer, theme, style, layout, cursor, viewport,
                );
            }
            return;
        }
        let bounds = layout.bounds();
        let color = self.line.ink_of(style.text_color);
        self.look.draw_marked(
            renderer,
            (&self.content, &self.marks),
            Some(MnemonicLineHost::Control),
            Point::new(bounds.x, bounds.center_y()),
            self.place,
            color,
            *viewport,
        );
    }
}

impl<'a, Message, Renderer> From<MnemonicLine> for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: text::Renderer<Font = Font> + 'a,
{
    fn from(line: MnemonicLine) -> Self {
        Element::new(line)
    }
}

#[cfg(test)]
pub(crate) mod tests;
