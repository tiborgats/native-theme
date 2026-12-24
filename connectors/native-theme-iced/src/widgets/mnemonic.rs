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

use iced_core::layout::{self, Layout};
use iced_core::widget::operation::Focusable;
use iced_core::widget::{Id, Operation, Tree, tree};
use iced_core::{
    Clipboard, Color, Element, Event, Font, Length, Point, Rectangle, Shell, Size, Theme, Widget,
    keyboard, mouse, renderer, text,
};
use native_theme::fonts::{
    self, MnemonicAction, MnemonicControl, MnemonicEffect, MnemonicItem, MnemonicKey,
    MnemonicLineHost, MnemonicTarget,
};
use native_theme::{MnemonicUnderline, ResolvedTheme, TextStyle};

use super::marked::{Marks, Place, TextLook};
use super::text_field::{state_mut, state_of};
use super::text_line::TextLine;

/// What a control whose label marks a letter hands an operation just
/// before its focus (`Operation::custom`): the control as the keys see it,
/// whether it takes the focus, and the effect a press of its letter has on
/// it, which [`dispatch`] sets on the control that takes the press.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Spot {
    pub(crate) control: MnemonicControl,
    pub(crate) takes_focus: bool,
    pub(crate) effect: Option<MnemonicEffect>,
    /// The control's effect is set anew, to [`Spot::effect`]: on a key
    /// press [`dispatch`] clears every control's before it marks one, and
    /// no other operation changes it.
    pub(crate) set: bool,
}

impl Spot {
    /// The spot of a control `control`, which takes the focus where
    /// `takes_focus`.
    pub(crate) fn new(control: MnemonicControl, takes_focus: bool) -> Self {
        Self {
            control,
            takes_focus,
            effect: None,
            set: false,
        }
    }
}

/// What a menu bar hands an operation where its titles take Alt and their
/// letters (enabled, shown, the theme's mnemonics taking keys): its titles
/// in the bar's order, and whether one of its menus is open, while which a
/// letter goes on past every title and control (K694, K695).
#[derive(Clone, Debug)]
pub(crate) struct BarSpot {
    pub(crate) titles: Vec<MnemonicItem>,
    pub(crate) open: bool,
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
            self.controls.push(spot.control);
            spot.set = true;
        } else if let Some(bar) = state.downcast_mut::<BarSpot>() {
            self.open |= bar.open;
            if self.titles.is_none() {
                self.titles = Some(bar.titles.clone());
            }
        }
    }
}

/// Sets `effect` on the control at `target` in [`Collect`]'s order and,
/// where the effect gives it the focus, gives it the focus and takes it
/// from every other widget, as iced's own focus operation does.
struct Mark {
    target: usize,
    effect: MnemonicEffect,
    seen: usize,
    /// The next focusable met is the marked control's own.
    next: bool,
}

impl Mark {
    fn focuses(&self) -> bool {
        matches!(
            self.effect,
            MnemonicEffect::ToggleAndFocus | MnemonicEffect::CheckAndFocus | MnemonicEffect::Focus
        )
    }
}

impl Operation for Mark {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn custom(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Any) {
        if let Some(spot) = state.downcast_mut::<Spot>() {
            if self.seen == self.target {
                spot.effect = Some(self.effect);
                spot.set = true;
                self.next = spot.takes_focus && self.focuses();
            }
            self.seen = self.seen.saturating_add(1);
        }
    }

    fn focusable(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Focusable) {
        if !self.focuses() {
            return;
        }
        if std::mem::take(&mut self.next) {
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
            operate(&mut Mark {
                target,
                effect,
                seen: 0,
                next: false,
            });
            Dispatch::Answered(action)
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
/// while Alt is held) the marked character is underlined where KDE's Qt
/// draws a control's line (kde-more.md K667 to K669, K709), the text drawn
/// in Qt's pieces, a push button's centred on their summed width (K707).
///
/// Give it to [`super::Button::mnemonic`], [`super::Checkbox::mnemonic`] or
/// [`super::Radio::mnemonic`], which take Alt and its letter across the
/// window under a [`super::window_scale`].
///
/// Requires the `widgets` feature (on by default).
#[derive(Clone, Debug)]
pub struct MnemonicLine {
    line: TextLine<'static>,
    content: String,
    marks: Marks,
    look: TextLook,
    mode: Option<MnemonicUnderline>,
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
}

/// Whether Alt is held, as the label last heard it.
#[derive(Debug, Default)]
struct Alt(bool);

impl<Message, Renderer> Widget<Message, Theme, Renderer> for MnemonicLine
where
    Renderer: text::Renderer<Font = Font>,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Alt>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Alt::default())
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
        if let Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) = event
            && let Some(alt) = state_mut::<Alt>(tree)
            && alt.0 != modifiers.alt()
        {
            let before = fonts::mnemonic_line_shown(self.mode, alt.0);
            alt.0 = modifiers.alt();
            if fonts::mnemonic_line_shown(self.mode, alt.0) != before {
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
        let alt = state_of::<Alt>(tree).is_some_and(|alt| alt.0);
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
mod tests;
