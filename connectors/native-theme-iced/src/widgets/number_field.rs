//! [`NumberField`]: the platform's spin box, a [`TextField`] of a number
//! with two step buttons at its end.

use std::ops::RangeInclusive;

use iced_core::layout::{self, Layout};
use iced_core::text::{self, Paragraph as _, paragraph};
use iced_core::time::{Duration, Instant};
use iced_core::widget::{self, Operation, Tree, tree};
use iced_core::{
    Clipboard, Element, Event, Length, Pixels, Rectangle, Shell, Size, Theme, Widget, alignment,
    keyboard, mouse, renderer, svg, touch, window,
};
use iced_widget::text_input::{self, cursor};
use native_theme::{Direction, IconStated, ResolvedTheme, WidgetState};

pub use self::numbers::FieldNumber;
use self::numbers::{Numbers, Reading};
use super::row::over_the_parts;
use super::steps::{StepArrows, StepColumn, StepFade, letter_color};
use super::text_field::{TextField, input_of, state_mut, state_of};
use crate::Mapped;
use crate::focus_ring::FocusRing;
use crate::opacity::ink;

mod numbers;
#[cfg(test)]
mod tests;

/// The steps of Page Up and Page Down, and of every other step while
/// Control is held, as KDE's spin box takes them (K243: Page Up and Page
/// Down 10 steps, Ctrl with Up, Down or the wheel 10).
const LONG: u32 = 10;

/// How many of GTK's first steps are one, of a held button (gnome-rows.md
/// GN-84.11).
const GTK_BUTTON_ONES: u32 = 8;

/// The same of a held Up or Down key (GN-84.12).
const GTK_KEY_ONES: u32 = 6;

/// The size of GTK's step after `made` others without letting go: one for
/// the first `ones`, then six each of two to nine, then ten (GN-84.11,
/// GN-84.12).
fn gtk_grown(made: u32, ones: u32) -> u32 {
    match made.checked_sub(ones).and_then(|past| past.checked_div(6)) {
        None => 1,
        Some(sixes) => sixes.saturating_add(2).min(10),
    }
}

/// How many parts a wheel's notch has: what a wheel sends is summed in
/// them until it makes a notch (K243: eight events of 15 give one step).
const NOTCH: f32 = 120.0;

/// How many logical pixels of a touchpad's scroll are one notch: 12 of a
/// notch's 120 parts for each, as Qt was read to count them under Wayland.
/// Qt's spin box counts the parts alone, never the pixels (kde-more.md
/// K1081); how many parts a touchpad's pixels come with was not measured
/// (the `(KDE K243)` entry).
const NOTCH_PIXELS: f32 = 10.0;

/// The room between the widest number and the step column, which makes
/// Breeze's 60 wide for 0 to 100 at 10 pt (kde-more.md K161); its split, 2
/// for the caret and 2 a line edit keeps beside its text, was read in Qt's
/// code, not measured (the `(KDE K243)` entry).
const TEXT_ROOM: f32 = 4.0;

/// How many characters of a range's ends the width is made for, as Qt was
/// read to cut them; not measured (the `(KDE K243)` entry).
const WIDEST: usize = 18;

/// The width of a field of [`Length::Shrink`] where the theme states no
/// `input.interaction`: `iced_aw`'s `NumberInput`'s text input
/// (iced_aw 0.14.1 `src/widget/number_input.rs`, `new`:
/// `Length::Fixed(127.0)`).
const ICED_AW_WIDTH: f32 = 127.0;

/// A number field in the theme's look, KDE's spin box: a [`TextField`] of a
/// number, and at its end two step buttons, up over down, in the column
/// `input.step_buttons` states, their arrows `marks.arrow` at
/// `input.step_arrow`'s size, stroke and colours, each state's fading as the
/// theme says. Where the theme states no buttons the column is as wide as the
/// arrow, at the field's own padding; without an arrow the renderer's
/// chevrons stand there. Where the theme states `input.step_buttons` `Row`
/// the two stand beside each other, touching, each as large as that says,
/// the decrease button
/// first in the reading direction, a minus and a plus on them in the
/// renderer's default font in place of the arrows. Where the theme states
/// `input.step_button` each button's box has its fill and its line under
/// the glyph, inside the field's own line and corners, a line stated by
/// sides mirrored from right to left; it goes from one state's look to the
/// next's by the fades `input.step_button` states, else by its transition.
/// Where an
/// arrow or a box that cannot step looks as at rest but for its opacity,
/// that opacity is the button's own, and in a disabled field
/// `input.disabled_opacity` comes over it, which stands alone where the
/// theme states none (gnome-rows.md GN-89.31).
///
/// A step moves the number by [`Self::step`], no further than the range's
/// end, and, where the theme states `input.interaction` `QLineEdit` (K243),
/// selects it; the keys below step there and under `GtkEntry`. A step is:
///
/// - a press on an arrow, at once, and again while it is held after
///   `timings.spin_repeat_delay_ms` and then every
///   `timings.spin_repeat_interval_ms`; one step a press where the theme
///   leaves either unstated;
/// - Up and Down, and ten of them Page Up and Page Down, with each repeat of
///   the keyboard;
/// - a notch of the wheel over the field, where `input.wheel_steps` is
///   true, the parts of a notch summed; the field keeps the wheel at the
///   range's end too, and a disabled one hands it on.
///
/// Under `QLineEdit` a step of the arrows, Up, Down and the wheel is ten
/// with Control, a press on an arrow gives the field the focus, and a focus
/// from another widget selects the number, as each event of the wheel does.
/// Under `GtkEntry` the keys step without a modifier alone, a step is one
/// whatever is held, and an arrow that steps gives the field the focus
/// (gnome-rows.md GN-23, GN-83.21); the steps of an arrow or of Up or Down
/// held grow, one for the first eight of an arrow's (the first six of a
/// key's), then six each of two to nine, then ten (GN-84.11, GN-84.12).
/// Control with Page Up and Page Down goes to the range's largest and
/// smallest number, the middle button on an arrow steps ten at the press,
/// and the secondary one goes to the range's end that way at the release
/// (GN-89.28). After every step the caret stands before the number, nothing
/// selected (GN-89.27), and a part of a wheel's notch changes nothing.
/// Under `WinUiTextBox` (windows.md E62 to E66) Up and Down step by one
/// and the page keys by [`Self::large_step`], whatever the step is, with
/// Control too; the wheel steps once an event, only while the field has the focus,
/// though `input.wheel_steps` states none; a held arrow does not step while
/// the pointer is off it; and after a step the caret stands at the text's
/// end. Elsewhere no key steps, `NsTextField`'s
/// not being read, a step is one and an arrow gives no focus. Each event of
/// the wheel, a part of a notch too, takes what was typed.
///
/// Under `WinUiTextBox` any text may be typed, and nothing is sent until it
/// is taken: by a step, by Enter's release or as the field loses the focus.
/// A number beyond the range is then its end, one with more digits than
/// [`Self::decimals`] is rounded, and the value comes back for text that is
/// no number. An empty text is no value: [`Self::on_clear`] tells it, and
/// without that the value comes back for it too. Escape's release brings the value back, both
/// keys are the field's, their presses too, and a focus by a key or a press
/// selects the number (E64).
///
/// Under `GtkEntry` too any text may be typed, and nothing is sent until it
/// is taken: by a step, which goes on from it, by Return or as the field
/// loses the focus. Of text that is no number the one it begins with counts,
/// blanks before it skipped, and where it begins with none, as an empty text,
/// zero; it is then brought into the range, and the caret stands before it
/// (GN-89.30). A focus by Tab selects the number, a press nothing (GN-89.29).
/// Not measured, and as under `WinUiTextBox`: one with more digits than the
/// decimals is rounded.
///
/// Where the theme states `NsTextField` or no interaction,
/// typing is checked as
/// iced_aw's `NumberInput` checks it (iced_aw 0.14.1
/// `src/widget/number_input.rs`, `update`'s `check_value`): an edit stands
/// where the text it leaves is a number of the range as `T::from_str`
/// reads it (with [`Self::decimal_separator`] in the place of `.`, and no
/// more digits after it than [`Self::decimals`]), and that number is sent;
/// the empty text, and `-` where the range holds a number below zero,
/// stand for zero, which a step moves from and nothing sends; every other
/// edit is refused, the field keeping its text. Enter and the loss of the
/// focus leave the text as it is.
///
/// Where it states `input.interaction` `QLineEdit`, typing is checked as
/// Qt's spin box checks it. White space typed at
/// either end is dropped, and the decimal separator typed on the separator
/// steps over it. Text that no further typing makes a number of the range
/// (a letter, an exponent in a whole number or one with no digit yet, a
/// space inside, a `-` where the range has no number below zero, in a float
/// none at or below zero, a `+` where it has none at or above zero, a number
/// beyond the range's end on its side of zero, more characters after the
/// decimal separator than the decimals) is refused, and the field keeps its
/// text; a float reads an exponent (`1e2`, pasted, is 100); the group
/// separator ([`Self::group_separator`]) is read where the range reaches
/// 1000 from zero. A number of the range is the value as soon
/// as it is typed. Text that further typing can still make one stays in the
/// field and changes nothing; Enter and the loss of the focus put the last
/// number back for it (Qt's `CorrectToPreviousValue`). Enter goes on to the
/// window. A number is written and read with [`Self::decimal_separator`].
///
/// The wheel gives the field the focus where [`crate::window_scale`] is
/// round the view, which takes it from the widget that held it and tells
/// the field how far a touchpad scrolled; without one the wheel steps the
/// field and leaves the focus where it was.
///
/// Requires the `widgets` feature (on by default) and a renderer that draws
/// text and svgs.
pub struct NumberField<'a, T, Message, Renderer>
where
    Renderer: text::Renderer,
{
    field: TextField<'a, Typed, Renderer>,
    value: T,
    range: RangeInclusive<T>,
    step: T,
    large: T,
    decimals: Option<usize>,
    separator: char,
    group: char,
    refused: Option<NumberFieldFault>,
    on_change: Box<dyn Fn(T) -> Message + 'a>,
    on_clear: Option<Box<dyn Fn() -> Message + 'a>>,
    enabled: bool,
    width: Length,
    font: Option<Renderer::Font>,
    look: Look,
}

/// What a [`NumberField`] was given that it cannot take, which
/// [`NumberField::fault`] reports.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum NumberFieldFault {
    /// A decimal or group separator that is a digit, a sign or an
    /// exponent's `e` or `E`, or a decimal separator that is white space,
    /// which typed text could not be read with: the field keeps the
    /// separator it had.
    Separator(char),
}

/// Whether `c` can stand between a number's parts: no digit, sign or
/// exponent's `e` or `E`, each of which a number's text holds. White space
/// may group digits (such as U+00A0 or U+202F), as the field reads a gap of
/// it between them.
fn separates(c: char) -> bool {
    !(c.is_ascii_digit() || matches!(c, '+' | '-' | 'e' | 'E'))
}

/// Whether `c` can be the decimal separator: one that [`separates`], and no
/// white space, which the field drops at either end of its text, so that a
/// decimal separator typed last would go.
fn separates_decimals(c: char) -> bool {
    separates(c) && !c.is_whitespace()
}

/// What a [`NumberField`] reads from the theme beside its [`TextField`]'s.
struct Look {
    arrows: StepArrows,
    /// `input.step_buttons`.
    column: Option<StepColumn>,
    /// The arrow's stated size, for the chevrons and their column where the
    /// theme draws no arrow.
    arrow_size: Option<f32>,
    /// The text's size, where the theme states it.
    text_size: Option<f32>,
    /// The field's padding before its text and after it.
    padding: [f32; 2],
    rtl: bool,
    /// The wait before a held arrow's second step and the one before each
    /// further, where the theme states both.
    repeat: Option<[Duration; 2]>,
    /// `input.wheel_steps`.
    wheel: Option<bool>,
    /// `input.interaction` `QLineEdit`: Up, Down, Page Up and Page Down
    /// step and a step selects the number, as Qt's spin box (K243); else
    /// the field binds no key and a step leaves the text's selection as
    /// it was.
    qt: bool,
    /// `input.interaction` `GtkEntry`: GTK's spin button (gnome-rows.md
    /// GN-23, GN-83.21, GN-89.27 to GN-89.29).
    gtk: bool,
    /// `input.interaction` `WinUiTextBox`: WinUI's number box (windows.md
    /// E62 to E66).
    win: bool,
}

impl Look {
    /// Whether typed text is read only as it is taken, any text standing
    /// until then: GTK's (GN-89.29) and WinUI's (E64).
    fn late(&self) -> bool {
        self.gtk || self.win
    }
}

/// What the [`TextField`] of a [`NumberField`] sends: its text, changed.
#[derive(Clone)]
struct Typed(String);

impl<'a, T, Message, Renderer> NumberField<'a, T, Message, Renderer>
where
    T: FieldNumber,
    Renderer: text::Renderer + 'a,
{
    /// A field of the theme `r` showing `value`, a number of `range`, which
    /// sends `on_change` of each new one; its step 1. An end of the range
    /// that is not finite is the last number `T` holds.
    ///
    /// # Errors
    ///
    /// [`crate::Unmapped`] where the theme states the field, its caret, its
    /// focus ring or a step button's box in a form iced cannot draw.
    pub fn new(
        r: &ResolvedTheme,
        value: T,
        range: RangeInclusive<T>,
        on_change: impl Fn(T) -> Message + 'a,
    ) -> Mapped<Self> {
        let padding = crate::input_padding(r)?;
        let rtl = r.context.direction == Direction::Rtl;
        let label = r.input.text(WidgetState::NONE);
        let arrow = r.input.step_arrow(WidgetState::NONE);
        let arrow_size = Some(arrow.size).filter(|size| {
            arrow.stated.contains(IconStated::SIZE) && size.is_finite() && *size > 0.0
        });
        let timings = &r.timings;
        let ms = |ms: Option<u32>| ms.map(|ms| Duration::from_millis(ms.into()));
        Ok(Self {
            field: TextField::new(r, "", "")?.in_theme_text(r, padding),
            value,
            range,
            step: T::ONE,
            large: T::TEN,
            decimals: None,
            separator: '.',
            group: ',',
            refused: None,
            on_change: Box::new(on_change),
            on_clear: None,
            enabled: true,
            width: Length::Shrink,
            font: None,
            look: Look {
                arrows: StepArrows::of(r)?,
                column: StepColumn::of(r),
                arrow_size,
                text_size: super::drop_down::text_size(&label),
                padding: if rtl {
                    [padding.right, padding.left]
                } else {
                    [padding.left, padding.right]
                },
                rtl,
                repeat: ms(timings.spin_repeat_delay_ms)
                    .zip(ms(timings.spin_repeat_interval_ms))
                    .map(|(delay, interval)| [delay, interval]),
                wheel: r.input.wheel_steps,
                qt: matches!(
                    r.input.interaction,
                    Some(native_theme::InputInteraction::QLineEdit)
                ),
                gtk: matches!(
                    r.input.interaction,
                    Some(native_theme::InputInteraction::GtkEntry)
                ),
                win: matches!(
                    r.input.interaction,
                    Some(native_theme::InputInteraction::WinUiTextBox)
                ),
            },
        })
    }

    /// The step, above zero; a field with another takes typed numbers only.
    #[must_use]
    pub fn step(mut self, step: T) -> Self {
        self.step = step;
        self
    }

    /// What Page Up and Page Down move the number by where the theme states
    /// `input.interaction` `WinUiTextBox`, WinUI's `LargeChange` (windows.md
    /// E62): an amount of its own, 10 unless set, whatever [`Self::step`] is.
    /// Under `QLineEdit` and `GtkEntry` a page is ten steps, and elsewhere no
    /// key steps. Above zero; with another the two keys move nothing.
    #[must_use]
    pub fn large_step(mut self, step: T) -> Self {
        self.large = step;
        self
    }

    /// How many digits stand after the separator, as KDE's double spin
    /// box's decimals do: a digit typed past them is refused, the number
    /// not rounded (K1078), and a number the field writes is rounded to
    /// them (not measured: the `(KDE K243)` entry, item 1).
    /// Unset, a number is written as `T`
    /// writes itself; a whole number has none either way.
    #[must_use]
    pub fn decimals(mut self, decimals: u8) -> Self {
        self.decimals = Some(decimals.into());
        self
    }

    /// The character between a number's whole part and its decimals, shown
    /// and read: the application's locale's, such as `,` for Hungarian,
    /// which the theme does not carry (KDE's Qt writes a number in the
    /// widget's `QLocale`). Unset, `.`, as Rust writes and reads a number.
    /// A digit, a sign, `e`, `E` or white space is refused: the separator
    /// stays as it was, and [`Self::fault`] reports it.
    #[must_use]
    pub fn decimal_separator(mut self, separator: char) -> Self {
        if separates_decimals(separator) {
            self.separator = separator;
        } else {
            self.refused = Some(NumberFieldFault::Separator(separator));
        }
        self
    }

    /// The character between groups of a number's digits that typed text
    /// may hold, read where the range reaches 1000 from zero, as Qt's spin
    /// boxes read it: the application's locale's, which the theme does not
    /// carry (KDE's Qt reads it from the widget's `QLocale`). It is never shown, and
    /// the same character as [`Self::decimal_separator`] is no group
    /// separator. Unset, `,`, the C locale's, as `.` is its decimal one. It
    /// may be white space, such as the no-break space U+00A0 or the narrow
    /// one U+202F; a digit, a sign, `e` or `E` is refused: the separator
    /// stays as it was, and [`Self::fault`] reports it.
    #[must_use]
    pub fn group_separator(mut self, group: char) -> Self {
        if separates(group) {
            self.group = group;
        } else {
            self.refused = Some(NumberFieldFault::Separator(group));
        }
        self
    }

    /// What the field refused of what it was given, the last such setting
    /// where it refused more than one; `None` where it took everything.
    #[must_use]
    pub fn fault(&self) -> Option<NumberFieldFault> {
        self.refused
    }

    /// The message sent when an emptied text is taken, as it is under
    /// `input.interaction` `WinUiTextBox`: the field has no number then, as
    /// WinUI's has none (windows.md E64). It stays empty and steps nowhere
    /// until a number is typed, which is sent, the one it had before too, or
    /// until the application shows another than it did. Without one the
    /// value comes back; under no other interaction can the field be empty.
    #[must_use]
    pub fn on_clear(mut self, message: Message) -> Self
    where
        Message: Clone + 'a,
    {
        self.on_clear = Some(Box::new(move || message.clone()));
        self
    }

    /// Whether the field takes input; a disabled one is drawn so.
    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// The field's width; unset, where the theme states `input.interaction`
    /// `QLineEdit`, as wide as the range's wider end needs, as Qt's spin box
    /// (K161), else `iced_aw`'s `NumberInput`'s 127.
    #[must_use]
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// The text shown while the field is empty.
    #[must_use]
    pub fn placeholder(mut self, placeholder: &str) -> Self {
        self.field = self.field.with_placeholder(placeholder);
        self
    }

    /// The field's id, by which iced's focus and text operations find it.
    #[must_use]
    pub fn id(mut self, id: impl Into<widget::Id>) -> Self {
        self.field = self.field.id(id);
        self
    }

    /// The text's font; the renderer's default where unset.
    #[must_use]
    pub fn font(mut self, font: Renderer::Font) -> Self {
        self.field = self.field.font(font);
        self.font = Some(font);
        self
    }

    /// The field as a widget, with its settings in place.
    fn built(self) -> Number<'a, T, Message, Renderer> {
        let numbers = Numbers::new(
            self.range.into_inner(),
            self.step,
            self.decimals,
            self.separator,
        )
        .grouped(self.group)
        .judged_as_qt(self.look.qt)
        .read_late(self.look.late());
        let mut field = self.field;
        if self.enabled {
            field = field.on_input(Typed);
        }
        field.set_value(&numbers.text(self.value));
        Number {
            field,
            value: self.value,
            numbers,
            large: self.large,
            on_change: self.on_change,
            on_clear: self.on_clear.filter(|_| self.look.win),
            enabled: self.enabled,
            width: self.width,
            font: self.font,
            look: self.look,
        }
    }
}

/// A [`NumberField`] with its settings in place.
struct Number<'a, T, Message, Renderer>
where
    Renderer: text::Renderer,
{
    field: TextField<'a, Typed, Renderer>,
    value: T,
    numbers: Numbers<T>,
    /// [`NumberField::large_step`].
    large: T,
    on_change: Box<dyn Fn(T) -> Message + 'a>,
    /// Under WinUI's rule alone.
    on_clear: Option<Box<dyn Fn() -> Message + 'a>>,
    enabled: bool,
    width: Length,
    font: Option<Renderer::Font>,
    look: Look,
}

/// An arrow held down.
#[derive(Clone, Copy)]
struct Hold {
    up: bool,
    /// When it steps again; `None` until the first frame after its step.
    due: Option<Instant>,
    /// How many steps it has made.
    made: u32,
}

/// The number field's own state; the text field's is its child's.
struct State<P: text::Paragraph> {
    /// The value's text as last shown or sent: an application that shows
    /// another has changed the value, and what was typed is dropped.
    last: String,
    /// What was typed since, until it is taken; the empty text while
    /// `empty`.
    draft: Option<String>,
    /// Whether the application was last told that the field has no number
    /// ([`NumberField::on_clear`]).
    empty: bool,
    held: Option<Hold>,
    /// How many times the keyboard has repeated the key held down.
    repeats: u32,
    /// The parts of a notch ([`NOTCH`]) the wheel has sent since its last
    /// step.
    wheel: f32,
    modifiers: keyboard::Modifiers,
    /// Whether the field held the focus after the last event.
    focused: bool,
    /// Whether the press that gave WinUI's field the focus is held: its
    /// whole text stays selected (E64).
    entering: bool,
    /// The arrow GTK's secondary button is held on, up's index first.
    secondary: Option<usize>,
    /// What the last redraw request showed of the two arrows.
    shown: Option<[WidgetState; 2]>,
    arrows: [StepFade; 2],
    /// The range's ends, as wide as the field is made.
    ends: [paragraph::Plain<P>; 2],
}

/// `tree`'s own state and its field's tree.
fn parts<P: text::Paragraph + 'static>(tree: &mut Tree) -> Option<(&mut State<P>, &mut Tree)> {
    let tree::State::Some(state) = &mut tree.state else {
        return None;
    };
    Some((
        state.downcast_mut::<State<P>>()?,
        tree.children.first_mut()?,
    ))
}

/// The state of iced's input in `field`, a [`TextField`]'s tree.
fn input_mut<P: text::Paragraph + 'static>(field: &mut Tree) -> Option<&mut text_input::State<P>> {
    field
        .children
        .first_mut()
        .and_then(state_mut::<text_input::State<P>>)
}

/// Whether the [`TextField`] in `field` holds the focus.
fn is_focused<P: text::Paragraph + 'static>(field: &Tree) -> bool {
    input_of::<P>(field).is_some_and(|(focused, _)| focused)
}

/// Gives the [`TextField`] in `field` the focus, where it lacks it.
fn give_focus<P: text::Paragraph + 'static>(field: &mut Tree) {
    if let Some(input) = input_mut::<P>(field)
        && !input.is_focused()
    {
        input.focus();
    }
}

/// Puts `caret`, the caret or selection `input` had in `shown`, back, as Qt's
/// line edit does after its validator refused a change.
fn put_back<P: text::Paragraph>(
    input: &mut text_input::State<P>,
    caret: cursor::Cursor,
    shown: &text_input::Value,
) {
    match caret.state(shown) {
        cursor::State::Index(at) => input.move_cursor_to(at),
        cursor::State::Selection { start, end } => input.select_range(start, end),
    }
}

fn select_all<P: text::Paragraph + 'static>(field: &mut Tree) {
    if let Some(input) = input_mut::<P>(field) {
        input.select_all();
    }
}

/// Puts the caret before the number, nothing selected, where GTK's spin
/// button has it after a step (GN-89.27).
fn caret_before<P: text::Paragraph + 'static>(field: &mut Tree) {
    if let Some(input) = input_mut::<P>(field) {
        input.move_cursor_to_front();
    }
}

/// The step button at the pointer, up's index first.
fn button_at(buttons: [Rectangle; 2], cursor: mouse::Cursor) -> Option<usize> {
    buttons.iter().position(|button| cursor.is_over(*button))
}

/// The end of the range `event` asks GTK's focused spin button for: the
/// largest number at Control and Page Up, the smallest at Control and Page
/// Down (GN-89.28).
fn gtk_end(event: &Event) -> Option<bool> {
    let Event::Keyboard(keyboard::Event::KeyPressed {
        modified_key: keyboard::Key::Named(named),
        modifiers,
        ..
    }) = event
    else {
        return None;
    };
    if *modifiers != keyboard::Modifiers::COMMAND {
        return None;
    }
    match named {
        keyboard::key::Named::PageUp => Some(true),
        keyboard::key::Named::PageDown => Some(false),
        _ => None,
    }
}

impl<'a, T, Message, Renderer> Number<'a, T, Message, Renderer>
where
    T: FieldNumber,
    Renderer: text::Renderer + 'a,
{
    /// The size the chevrons and their column have where the theme states
    /// neither.
    fn text_size(&self, renderer: &Renderer) -> f32 {
        self.look
            .text_size
            .unwrap_or_else(|| renderer.default_size().0)
    }

    /// The step buttons' column: the theme's, else as wide as its arrow, or
    /// the chevron, beside the field's own padding.
    fn column(&self, renderer: &Renderer) -> StepColumn {
        self.look.column.unwrap_or_else(|| {
            let width = self
                .look
                .arrow_size
                .unwrap_or_else(|| self.text_size(renderer));
            let [_, after] = self.look.padding;
            StepColumn::in_field(after, width, self.look.rtl)
        })
    }

    /// Whether each button steps, up's first; neither where the field is
    /// `empty`.
    fn steps(&self, empty: bool) -> [bool; 2] {
        [true, false].map(|up| self.enabled && !empty && self.numbers.steps(self.value, up))
    }

    /// The state each button is in with the pointer at `over` and `held`
    /// down, the field `empty` or not.
    fn button_states(
        &self,
        empty: bool,
        held: Option<Hold>,
        over: Option<usize>,
    ) -> [WidgetState; 2] {
        let [up, down] = self.steps(empty);
        [(0, up), (1, down)].map(|(index, steps)| {
            if !steps {
                return WidgetState::DISABLED;
            }
            let mut state = WidgetState::NONE;
            if over == Some(index) {
                state |= WidgetState::HOVER;
            }
            if held.is_some_and(|held| held.up == (index == 0)) {
                state |= WidgetState::PRESSED;
            }
            state
        })
    }

    /// Makes `value` the field's and shows it, in place of what was typed;
    /// sends it where it is another, or the field had none.
    fn set(
        &mut self,
        value: T,
        state: &mut State<Renderer::Paragraph>,
        shell: &mut Shell<'_, Message>,
    ) {
        state.draft = None;
        state.last = self.numbers.text(value);
        self.field.set_value(&state.last);
        let had_none = std::mem::take(&mut state.empty);
        if (value != self.value || had_none) && value.is_finite() {
            self.value = value;
            shell.publish((self.on_change)(value));
        }
        shell.invalidate_layout();
        shell.request_redraw();
    }

    /// Leaves the field without a number, telling the application once
    /// ([`NumberField::on_clear`]).
    fn clear(&mut self, state: &mut State<Renderer::Paragraph>, shell: &mut Shell<'_, Message>) {
        state.draft = Some(String::new());
        self.field.set_value("");
        if !std::mem::replace(&mut state.empty, true)
            && let Some(on_clear) = &self.on_clear
        {
            shell.publish(on_clear());
        }
        shell.invalidate_layout();
        shell.request_redraw();
    }

    /// The number WinUI's box, or GTK's, has once its text is read (E62,
    /// E64; GN-89.29). After text that is no number GTK's has the one it
    /// begins with, else zero ([`Numbers::begun`]); WinUI's has none after an
    /// empty text where the application hears of it, and else the one before,
    /// or none still.
    fn read_late(&self, state: &State<Renderer::Paragraph>) -> Option<T> {
        let Some(draft) = &state.draft else {
            return Some(self.value);
        };
        match self.numbers.read(draft) {
            Reading::Number(number) => Some(number),
            _ if self.look.gtk => Some(self.numbers.begun(draft)),
            _ if self.on_clear.is_some() && (state.empty || draft.trim().is_empty()) => None,
            _ => Some(self.value),
        }
    }

    /// The number what was typed leaves: its number where it is one of the
    /// range, else the last one; and whether it was one of the range.
    /// Judged as iced_aw's, the empty text and a `-` alone leave zero,
    /// brought into the range. WinUI's box and GTK's read their own
    /// ([`Self::read_late`]).
    fn taken(&self, draft: Option<&str>) -> (T, bool) {
        match draft.map(|draft| self.numbers.read(draft)) {
            None => (self.value, true),
            Some(Reading::Number(number)) => (number, true),
            Some(Reading::Unfinished) if !self.numbers.is_qt() => {
                (self.numbers.clamped(T::ZERO), true)
            }
            Some(Reading::Unfinished | Reading::Refused) => (self.value, false),
        }
    }

    /// Takes what was typed.
    fn take(&mut self, state: &mut State<Renderer::Paragraph>, shell: &mut Shell<'_, Message>) {
        let Some(draft) = &state.draft else {
            return;
        };
        if !self.look.late() {
            let (value, _) = self.taken(Some(draft));
            self.set(value, state, shell);
        } else if let Some(value) = self.read_late(state) {
            self.set(value, state, shell);
        } else {
            self.clear(state, shell);
        }
    }

    /// Makes the range's largest number GTK's box's where `up`, else its
    /// smallest (GN-89.28), the caret before it as after a step.
    fn go_to_end(
        &mut self,
        up: bool,
        state: &mut State<Renderer::Paragraph>,
        field: &mut Tree,
        shell: &mut Shell<'_, Message>,
    ) {
        let [least, most] = self.numbers.ends();
        self.set(if up { most } else { least }, state, shell);
        caret_before::<Renderer::Paragraph>(field);
    }

    /// Moves the number by `count` steps and selects it, after taking what
    /// was typed: after text that is no number of the range yet the last
    /// number comes back and it does not step, as Qt's `stepBy` does.
    /// WinUI's box reads what was typed first (E62), its step of [`LONG`],
    /// the page keys' alone, is [`NumberField::large_step`], and the caret then stands at the text's end (E63). GTK's reads it first
    /// too, and the caret then stands before the number (GN-89.27, GN-89.29).
    /// Whether it could step that way.
    fn step(
        &mut self,
        up: bool,
        count: u32,
        state: &mut State<Renderer::Paragraph>,
        field: &mut Tree,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        if self.look.win {
            let Some(from) = self.read_late(state) else {
                self.clear(state, shell);
                return false;
            };
            let steps = self.enabled && self.numbers.steps(from, up);
            let to = match count {
                _ if !steps => from,
                LONG => self.numbers.moved_by(from, up, self.large),
                _ => self.numbers.moved(from, up, count),
            };
            self.set(to, state, shell);
            if let Some(input) = input_mut::<Renderer::Paragraph>(field) {
                input.move_cursor_to_end();
            }
            return steps;
        }
        if self.look.gtk {
            let from = self.read_late(state).unwrap_or(self.value);
            let steps = self.numbers.steps(from, up);
            if steps || state.draft.is_some() {
                let to = self.numbers.moved(from, up, count);
                self.set(to, state, shell);
                caret_before::<Renderer::Paragraph>(field);
            }
            return steps;
        }
        let [ups, downs] = self.steps(false);
        if !(if up { ups } else { downs }) {
            return false;
        }
        let (value, held) = self.taken(state.draft.as_deref());
        let value = if held {
            self.numbers.moved(value, up, count)
        } else {
            value
        };
        self.set(value, state, shell);
        if self.look.qt {
            select_all::<Renderer::Paragraph>(field);
        }
        true
    }

    /// The step `event` asks for while the field holds the focus: up or
    /// not, and how many. GTK's takes none with a modifier (GN-83.21;
    /// [`gtk_end`] has the two of Control), and Control changes nothing in
    /// WinUI's, whose other modifiers are not read (E62).
    fn key_step(&self, event: &Event) -> Option<(bool, u32)> {
        use keyboard::key::Named;
        // The key as the keyboard's locks leave it: with Num Lock on, the
        // keypad's 8 is an 8, not Up.
        let Event::Keyboard(keyboard::Event::KeyPressed {
            modified_key: keyboard::Key::Named(named),
            modifiers,
            ..
        }) = event
        else {
            return None;
        };
        let held = if self.look.win {
            modifiers.difference(keyboard::Modifiers::CTRL)
        } else {
            *modifiers
        };
        if !(self.look.qt || (self.look.gtk || self.look.win) && held.is_empty()) {
            return None;
        }
        let short = if held.command() { LONG } else { 1 };
        match named {
            Named::ArrowUp => Some((true, short)),
            Named::ArrowDown => Some((false, short)),
            Named::PageUp => Some((true, LONG)),
            Named::PageDown => Some((false, LONG)),
            _ => None,
        }
    }

    /// How many steps an arrow's press or a wheel's notch makes: ten while
    /// Control is held, as Qt's spin box takes them (K243), where the theme
    /// states `input.interaction` `QLineEdit`; else one, as `iced_aw`'s
    /// `NumberInput` steps whatever the modifiers, and GTK's spin button at
    /// the wheel (GN-23).
    fn short(&self, state: &State<Renderer::Paragraph>) -> u32 {
        if self.look.qt && state.modifiers.command() {
            LONG
        } else {
            1
        }
    }

    /// What an arrow, a key or the wheel does in an enabled field; whether
    /// the event was one of theirs, which the text field then does not see.
    fn act(
        &mut self,
        event: &Event,
        over: Option<usize>,
        on_field: bool,
        state: &mut State<Renderer::Paragraph>,
        field: &mut Tree,
        shell: &mut Shell<'_, Message>,
    ) -> bool {
        let short = self.short(state);
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. }) => {
                let Some(index) = over else {
                    return false;
                };
                let up = index == 0;
                // WinUI disables the button at the range's end (E65), by the
                // value, what is typed being read only as it is taken.
                let [ups, downs] = self.steps(state.empty);
                if self.look.win && !(if up { ups } else { downs }) {
                    shell.capture_event();
                    return true;
                }
                // Qt's spin box takes the focus at a press on an arrow, and
                // an arrow that cannot step leaves the press to what is
                // round the field (K243); `iced_aw`'s `NumberInput` gives
                // its input no focus and keeps every press on an arrow
                // (iced_aw 0.14.1 `src/widget/number_input.rs`, `update`).
                if self.look.qt {
                    give_focus::<Renderer::Paragraph>(field);
                }
                if self.step(up, short, state, field, shell) {
                    if self.look.gtk {
                        give_focus::<Renderer::Paragraph>(field);
                        caret_before::<Renderer::Paragraph>(field);
                    }
                    state.held = Some(Hold {
                        up,
                        due: None,
                        made: 1,
                    });
                    shell.capture_event();
                } else if !self.look.qt {
                    shell.capture_event();
                }
                shell.request_redraw();
                true
            }
            // GTK's middle button steps ten at the press, and its secondary
            // one goes to the range's end at the release (GN-89.28); the
            // focus is given as the primary's step gives it, where it is
            // taken from another widget, which iced's fields give up at the
            // primary alone, and a release off the arrow does nothing, which
            // were not measured.
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Middle))
                if self.look.gtk && over.is_some() =>
            {
                if self.step(over == Some(0), LONG, state, field, shell) {
                    if crate::scale::keeps_one_focus() {
                        give_focus::<Renderer::Paragraph>(field);
                    }
                    caret_before::<Renderer::Paragraph>(field);
                }
                shell.capture_event();
                shell.request_redraw();
                true
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right))
                if self.look.gtk && over.is_some() =>
            {
                state.secondary = over;
                shell.capture_event();
                true
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Right))
                if state.secondary.is_some() =>
            {
                let pressed = state.secondary.take();
                if self.look.gtk && pressed == over {
                    if crate::scale::keeps_one_focus() {
                        give_focus::<Renderer::Paragraph>(field);
                    }
                    self.go_to_end(over == Some(0), state, field, shell);
                }
                shell.capture_event();
                true
            }
            // WinUI's box steps once an event, whatever its size, and only
            // while it has the focus (E66), which `input.wheel_steps` does
            // not state.
            Event::Mouse(mouse::Event::WheelScrolled { delta })
                if on_field && self.look.win && self.look.wheel.is_none() =>
            {
                let (mouse::ScrollDelta::Lines { y, .. } | mouse::ScrollDelta::Pixels { y, .. }) =
                    *delta;
                if y == 0.0 || !is_focused::<Renderer::Paragraph>(field) {
                    return false;
                }
                self.step(y > 0.0, 1, state, field, shell);
                shell.capture_event();
                true
            }
            // Its box takes Enter and Escape at their release (E64), and
            // what is round it has neither press: a dialog that closed at
            // one would do so before the number is read.
            Event::Keyboard(keyboard::Event::KeyPressed {
                key:
                    keyboard::Key::Named(keyboard::key::Named::Enter | keyboard::key::Named::Escape),
                ..
            }) if self.look.win && is_focused::<Renderer::Paragraph>(field) => {
                shell.capture_event();
                true
            }
            Event::Keyboard(keyboard::Event::KeyReleased {
                key: keyboard::Key::Named(named),
                ..
            }) if self.look.win && is_focused::<Renderer::Paragraph>(field) => {
                match named {
                    keyboard::key::Named::Enter => self.take(state, shell),
                    keyboard::key::Named::Escape if state.empty => self.clear(state, shell),
                    keyboard::key::Named::Escape => self.set(self.value, state, shell),
                    _ => return false,
                }
                shell.capture_event();
                true
            }
            Event::Mouse(mouse::Event::WheelScrolled { delta })
                if on_field && self.look.wheel == Some(true) =>
            {
                let parts = match delta {
                    mouse::ScrollDelta::Lines { y, .. } => y * NOTCH,
                    mouse::ScrollDelta::Pixels { y, .. } => {
                        y / crate::scale::current() * (NOTCH / NOTCH_PIXELS)
                    }
                };
                if parts.is_finite() {
                    state.wheel += parts;
                }
                let notches = (state.wheel / NOTCH).trunc();
                state.wheel -= notches * NOTCH;
                if crate::scale::keeps_one_focus() {
                    give_focus::<Renderer::Paragraph>(field);
                }
                let count = (notches.abs() as u32).saturating_mul(short);
                // A part of a notch steps by none, as Qt's `stepBy(0)`: it
                // takes what was typed and selects the number; GTK's does
                // nothing before a step.
                if count > 0 || !self.look.gtk {
                    self.step(notches > 0.0, count, state, field, shell);
                }
                shell.capture_event();
                shell.request_redraw();
                true
            }
            _ => {
                if let Event::Keyboard(keyboard::Event::KeyPressed { repeat, .. }) = event {
                    state.repeats = if *repeat {
                        state.repeats.saturating_add(1)
                    } else {
                        0
                    };
                }
                if self.look.gtk
                    && let Some(up) = gtk_end(event)
                    && is_focused::<Renderer::Paragraph>(field)
                {
                    self.go_to_end(up, state, field, shell);
                    shell.capture_event();
                    return true;
                }
                let Some((up, count)) = self.key_step(event) else {
                    return false;
                };
                if !is_focused::<Renderer::Paragraph>(field) {
                    return false;
                }
                let count = if self.look.gtk && count == 1 {
                    gtk_grown(state.repeats, GTK_KEY_ONES)
                } else {
                    count
                };
                self.step(up, count, state, field, shell);
                shell.capture_event();
                true
            }
        }
    }

    /// Selects the whole text of WinUI's box as a press gives it the focus
    /// (E64), `focused` whether it has it after `event`, and keeps it so
    /// until the button is let go of: iced's field would select from the
    /// press to the pointer as it moves.
    fn enter_by_press(
        &self,
        event: &Event,
        focused: bool,
        state: &mut State<Renderer::Paragraph>,
        field: &mut Tree,
    ) {
        let pressed = matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                | Event::Touch(touch::Event::FingerPressed { .. })
        );
        if pressed {
            state.entering = focused && !state.focused;
        }
        if state.entering {
            select_all::<Renderer::Paragraph>(field);
        }
        if matches!(
            event,
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
                | Event::Touch(touch::Event::FingerLifted { .. } | touch::Event::FingerLost { .. })
        ) {
            state.entering = false;
        }
    }

    /// Follows a held arrow: its next step when that is due, the other
    /// arrow where the pointer went onto that, and its end where it left
    /// both, or the button was let go of.
    fn follow(
        &mut self,
        event: &Event,
        over: Option<usize>,
        state: &mut State<Renderer::Paragraph>,
        field: &mut Tree,
        shell: &mut Shell<'_, Message>,
    ) {
        let Some(held) = state.held else {
            return;
        };
        let over = over.map(|index| index == 0);
        let count = self.short(state);
        match event {
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerLifted { .. } | touch::Event::FingerLost { .. })
            | Event::Window(window::Event::Unfocused) => state.held = None,
            // WinUI's button steps no further while the pointer is off it
            // (E65), and waits anew once it is back.
            _ if self.look.win && over != Some(held.up) => {
                state.held = Some(Hold { due: None, ..held });
            }
            _ if over.is_none() => state.held = None,
            _ if over != Some(held.up) => {
                let up = !held.up;
                let stepped = self.step(up, count, state, field, shell);
                state.held = stepped.then_some(Hold {
                    up,
                    due: None,
                    made: 1,
                });
            }
            Event::Window(window::Event::RedrawRequested(now)) => {
                let Some([delay, interval]) = self.look.repeat else {
                    return;
                };
                let mut made = held.made;
                let next = match held.due {
                    None => now.checked_add(delay),
                    Some(due) if *now < due => Some(due),
                    Some(due) => {
                        let count = if self.look.gtk {
                            gtk_grown(made, GTK_BUTTON_ONES)
                        } else {
                            count
                        };
                        if !self.step(held.up, count, state, field, shell) {
                            state.held = None;
                            return;
                        }
                        made = made.saturating_add(1);
                        due.checked_add(interval)
                            .filter(|next| next > now)
                            .or_else(|| now.checked_add(interval))
                    }
                };
                state.held = Some(Hold {
                    due: next,
                    made,
                    ..held
                });
                if let Some(next) = next {
                    shell.request_redraw_at(next);
                }
            }
            _ if self.look.win && held.due.is_none() => shell.request_redraw(),
            _ => {}
        }
    }

    /// The width the range's wider end takes: its text and a space, and
    /// beside it the field's padding, [`TEXT_ROOM`] and the step column.
    fn natural(&self, ends: &mut [paragraph::Plain<Renderer::Paragraph>; 2], r: &Renderer) -> f32 {
        let size = Pixels(self.text_size(r));
        let font = self.font.unwrap_or_else(|| r.default_font());
        let mut widest = 0.0_f32;
        for (plain, end) in ends.iter_mut().zip(self.numbers.ends()) {
            let mut content: String = self.numbers.text(end).chars().take(WIDEST).collect();
            content.push(' ');
            let _ = plain.update(text::Text {
                content: content.as_str(),
                bounds: Size::INFINITE,
                size,
                line_height: text::LineHeight::default(),
                font,
                align_x: text::Alignment::Default,
                align_y: alignment::Vertical::Center,
                shaping: text::Shaping::Advanced,
                wrapping: text::Wrapping::None,
            });
            widest = widest.max(plain.raw().min_width());
        }
        let [before, _] = self.look.padding;
        before + widest.round() + TEXT_ROOM + self.column(r).taken()
    }
}

/// Hands what `inner`, a text field's shell, was asked on to `shell`, but
/// its messages.
fn hand_on<Message>(inner: &Shell<'_, Typed>, shell: &mut Shell<'_, Message>) {
    if inner.is_event_captured() {
        shell.capture_event();
    }
    if inner.is_layout_invalid() {
        shell.invalidate_layout();
    }
    if inner.are_widgets_invalid() {
        shell.invalidate_widgets();
    }
    shell.request_redraw_at(inner.redraw_request());
    shell.request_input_method(inner.input_method());
}

impl<'a, T, Message, Renderer> Widget<Message, Theme, Renderer> for Number<'a, T, Message, Renderer>
where
    T: FieldNumber,
    Renderer: text::Renderer + svg::Renderer + 'a,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State<Renderer::Paragraph>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::<Renderer::Paragraph> {
            last: self.numbers.text(self.value),
            draft: None,
            empty: false,
            held: None,
            repeats: 0,
            wheel: 0.0,
            modifiers: keyboard::Modifiers::default(),
            focused: false,
            entering: false,
            secondary: None,
            shown: None,
            arrows: Default::default(),
            ends: Default::default(),
        })
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(
            &self.field as &dyn Widget<Typed, Theme, Renderer>,
        )]
    }

    fn diff(&self, tree: &mut Tree) {
        let field: &dyn Widget<Typed, Theme, Renderer> = &self.field;
        tree.diff_children(&[field]);
    }

    fn size(&self) -> Size<Length> {
        Size::new(self.width, Length::Shrink)
    }

    /// The text field, its text cut where the step column starts. A value
    /// the application changed takes the place of what was typed; else what
    /// was typed stays shown.
    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let Some((state, field)) = parts::<Renderer::Paragraph>(tree) else {
            return layout::Node::new(Size::ZERO);
        };
        let own = self.numbers.text(self.value);
        if state.last != own || (state.empty && self.on_clear.is_none()) {
            state.last = own;
            state.draft = None;
            state.empty = false;
        }
        if !self.enabled {
            state.draft = state.empty.then(String::new);
            state.held = None;
        }
        if let Some(draft) = &state.draft {
            self.field.set_value(draft);
        }
        let width = match self.width {
            Length::Shrink if self.look.qt => {
                Length::Fixed(self.natural(&mut state.ends, renderer))
            }
            Length::Shrink => Length::Fixed(ICED_AW_WIDTH),
            width => width,
        };
        let limits = limits.width(width);
        let node = Widget::layout(&mut self.field, field, renderer, &limits);
        let node = self.column(renderer).clear_of(&node);
        layout::Node::with_children(node.size(), vec![node])
    }

    /// The text field's; where the theme states `input.interaction`
    /// `QLineEdit`, a focus it gives selects the number, as Qt's Tab does,
    /// and under `WinUiTextBox` (E64) and `GtkEntry` (GN-89.29) too.
    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let (Some(field), Some(at)) = (tree.children.first_mut(), layout.children().next()) else {
            return;
        };
        let before = is_focused::<Renderer::Paragraph>(field);
        Widget::operate(&mut self.field, field, at, renderer, operation);
        let shown = self.field.value();
        // A dialog that gives the focus back puts the caret where it was.
        let at_end = |cursor: cursor::Cursor| matches!(cursor.state(shown), cursor::State::Index(at) if at == shown.len());
        if (self.look.qt || self.look.late())
            && !before
            && let Some((true, cursor)) = input_of::<Renderer::Paragraph>(field)
            && at_end(cursor)
        {
            select_all::<Renderer::Paragraph>(field);
        }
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
        let Some(at) = layout.children().next() else {
            return;
        };
        let Some((state, field)) = parts::<Renderer::Paragraph>(tree) else {
            return;
        };
        let bounds = layout.bounds();
        let over = button_at(self.column(renderer).buttons(bounds), cursor);
        if let Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) = event {
            state.modifiers = *modifiers;
        }
        let taken = self.enabled
            && !shell.is_event_captured()
            && self.act(event, over, cursor.is_over(bounds), state, field, shell);
        if !taken {
            let captured = shell.is_event_captured();
            // iced's text input takes the focus from a press disabled too.
            let pointer = if self.enabled {
                cursor
            } else {
                mouse::Cursor::Unavailable
            };
            let shown = self.field.value().clone();
            let caret = input_of::<Renderer::Paragraph>(field).map(|(_, caret)| caret);
            let mut typed = Vec::new();
            let mut inner = Shell::new(&mut typed);
            Widget::update(
                &mut self.field,
                field,
                event,
                at,
                pointer,
                renderer,
                clipboard,
                &mut inner,
                viewport,
            );
            hand_on(&inner, shell);
            if let Some(Typed(typed)) = typed.pop() {
                let edited = text_input::Value::new(&typed);
                let at = match input_of::<Renderer::Paragraph>(field)
                    .map(|(_, after)| after.state(&edited))
                {
                    Some(cursor::State::Index(at) | cursor::State::Selection { end: at, .. }) => at,
                    None => edited.len(),
                };
                let (text, at) = self.numbers.tidied(&typed, at);
                match self.numbers.read(&text) {
                    Reading::Refused => {
                        self.field.set_value(&shown.to_string());
                        if let (Some(caret), Some(input)) =
                            (caret, input_mut::<Renderer::Paragraph>(field))
                        {
                            put_back(input, caret, &shown);
                        }
                    }
                    reading => {
                        self.field.set_value(&text);
                        if text != typed
                            && let Some(input) = input_mut::<Renderer::Paragraph>(field)
                        {
                            input.move_cursor_to(at);
                        }
                        state.draft = Some(text);
                        // WinUI's box and GTK's read their text as it is
                        // taken (E64, GN-89.29).
                        if let Reading::Number(number) = reading
                            && number != self.value
                            && !self.look.late()
                        {
                            state.last = self.numbers.text(number);
                            self.value = number;
                            shell.publish((self.on_change)(number));
                        }
                    }
                }
                shell.invalidate_layout();
                shell.request_redraw();
            }
            let enter = matches!(
                event,
                Event::Keyboard(keyboard::Event::KeyPressed {
                    key: keyboard::Key::Named(keyboard::key::Named::Enter),
                    ..
                })
            );
            if (self.look.qt || self.look.gtk)
                && enter
                && !captured
                && self.enabled
                && is_focused::<Renderer::Paragraph>(field)
            {
                let typed = state.draft.is_some();
                self.take(state, shell);
                // GTK's caret stands before the number its text was read as
                // (GN-89.30).
                if self.look.qt {
                    select_all::<Renderer::Paragraph>(field);
                } else if typed {
                    caret_before::<Renderer::Paragraph>(field);
                }
                shell.request_redraw();
            }
            self.follow(event, over, state, field, shell);
        }
        let focused = is_focused::<Renderer::Paragraph>(field);
        if self.look.win {
            self.enter_by_press(event, focused, state, field);
        }
        if self.look.late() && state.focused && !focused {
            self.take(state, shell);
        }
        let left = matches!(event, Event::Window(window::Event::Unfocused));
        if self.look.qt && state.focused && (!focused || left) {
            self.take(state, shell);
        }
        state.focused = focused;

        let shown = self.button_states(state.empty, state.held, over);
        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            state.shown = Some(shown);
            self.look
                .arrows
                .frame(&mut state.arrows, shown, *now, shell);
        } else if state.shown.is_some_and(|last| last != shown) {
            shell.request_redraw();
        }
    }

    /// The text field, then the step buttons' boxes and the arrows over it,
    /// each arrow centred in its button.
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
        let (Some(field), Some(at), Some(state)) = (
            tree.children.first(),
            layout.children().next(),
            state_of::<State<Renderer::Paragraph>>(tree),
        ) else {
            return;
        };
        Widget::draw(
            &self.field,
            field,
            renderer,
            theme,
            style,
            at,
            cursor,
            viewport,
        );
        let buttons = self.column(renderer).buttons(layout.bounds());
        let shown = state
            .shown
            .unwrap_or_else(|| self.button_states(state.empty, None, None));
        let text = ink(self.field.text_color(theme));
        let arrows = &self.look.arrows;
        let (off, bounds) = (!self.enabled, layout.bounds());
        let fades = &state.arrows;
        let cornered = arrows.draw_boxes(renderer, buttons, fades, shown, off, bounds, *viewport);
        over_the_parts(renderer, cornered, *viewport, |renderer| {
            if arrows.has_glyphs() {
                arrows.draw(renderer, buttons, fades, shown, off, text, *viewport);
                return;
            }
            let size = Pixels(
                self.look
                    .arrow_size
                    .unwrap_or_else(|| self.text_size(renderer)),
            );
            let icons = [Renderer::SCROLL_UP_ICON, Renderer::SCROLL_DOWN_ICON];
            for (((icon, button), shown), fades) in icons.iter().zip(buttons).zip(shown).zip(fades)
            {
                let color = letter_color(arrows.paint(fades, shown, off, text), text);
                renderer.fill_text(
                    text::Text {
                        content: icon.to_string(),
                        bounds: button.size(),
                        size,
                        line_height: text::LineHeight::default(),
                        font: Renderer::ICON_FONT,
                        align_x: text::Alignment::Center,
                        align_y: alignment::Vertical::Center,
                        shaping: text::Shaping::Basic,
                        wrapping: text::Wrapping::None,
                    },
                    button.center(),
                    color,
                    *viewport,
                );
            }
        });
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let buttons = self.column(renderer).buttons(layout.bounds());
        if let Some(index) = button_at(buttons, cursor) {
            let empty =
                state_of::<State<Renderer::Paragraph>>(tree).is_some_and(|state| state.empty);
            return match self.steps(empty).get(index) {
                Some(true) => mouse::Interaction::Pointer,
                _ => mouse::Interaction::default(),
            };
        }
        match (tree.children.first(), layout.children().next()) {
            (Some(field), Some(at)) => {
                Widget::mouse_interaction(&self.field, field, at, cursor, viewport, renderer)
            }
            _ => mouse::Interaction::default(),
        }
    }
}

impl<'a, T, Message, Renderer> From<NumberField<'a, T, Message, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    T: FieldNumber + 'a,
    Message: 'a,
    Renderer: text::Renderer + svg::Renderer + 'a,
{
    /// The field, and round it while it holds the focus, the theme's ring,
    /// as round a [`TextField`].
    fn from(field: NumberField<'a, T, Message, Renderer>) -> Self {
        let (ring, key_ring) = field.field.rings();
        FocusRing::keyed(Element::new(field.built()), ring, key_ring).into()
    }
}
