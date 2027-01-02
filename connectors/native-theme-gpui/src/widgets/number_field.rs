//! [`NumberFieldState`]: a number field's number, its range, and the text
//! typed into it judged as KDE's spin boxes judge it, drawn by
//! [`TextField::number_field`](super::TextField::number_field).

use std::cell::RefCell;
use std::ops::{Range, RangeInclusive};
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    App, AppContext as _, Context, Entity, EventEmitter, FocusHandle, Focusable, KeyDownEvent,
    Modifiers, ScrollDelta, ScrollEvent, Subscription, Task, Window,
};
use gpui_base::input::{MaskPattern, NumberStep};
use gpui_component::input::{InputEvent, InputState};

use super::interaction::Toolkit;

/// How many lines of gpui's wheel event a notch of the wheel is: gpui's
/// Linux platform sends 3 a notch (gpui_platform_linux, `SCROLL_LINES`:
/// Wayland's `value120` over 120 times 3, X11's 3), and Windows the lines
/// its wheel setting gives, 3 unless the user changed it
/// (gpui_platform_windows events.rs, `wheel_scroll_amount`).
pub(super) const NOTCH_LINES: f32 = 3.0;

/// How far from zero a range reaches, the larger of its two ends' distances,
/// where Qt's spin boxes read typed text with group separators in it
/// (kde-more.md K827, K1082: from max(|min|, |max|) 1000 on).
const GROUPED_FROM: f64 = 1000.0;

/// Where the theme states `input.interaction`, the steps of Page Up and Page
/// Down, and of a step of an arrow, of Up or Down or of a notch of the wheel
/// while the platform's step modifier is held (Control, Command on macOS),
/// as Qt's spin boxes count them (kde-more.md K243).
const LONG: u32 = 10;

/// By how much Page Up and Page Down move the number under WinUI 3's rules
/// where [`NumberFieldState::large_step`] sets nothing (windows.md E62,
/// `LargeChange`'s default).
const LARGE: f64 = 10.0;

/// How many steps of GNOME's spin button are of one before they grow, its
/// arrow held (gnome-rows.md GN-84.11) and its Up or Down key held
/// (GN-84.12).
const ONES_HELD: u32 = 8;
const ONES_KEYED: u32 = 6;

/// What GNOME's spin button reads a text as that begins with no number, an
/// empty one too, before it is put into the range (gnome-rows.md GN-89.30,
/// measured).
const GTK_NO_NUMBER: f64 = 0.0;

/// The steps of the step `at`, counted from 0, of GNOME's spin button held:
/// one in each of the first `ones`, two in each of the next six, and so on
/// to ten (gnome-rows.md GN-84.11, GN-84.12).
fn grown(at: u32, ones: u32) -> u32 {
    match at.checked_sub(ones).and_then(|past| past.checked_div(6)) {
        Some(sixes) => sixes.saturating_add(2).min(10),
        None => 1,
    }
}

/// The whole notches `event` turned up (above zero) or down, with `turned`,
/// the part of one kept from before; the new part is kept there. A notch
/// sideways is none, and neither is a touchpad's scroll by pixels.
pub(super) fn whole_notches(turned: &mut f32, event: &ScrollEvent) -> i32 {
    let notches = match event.delta {
        ScrollDelta::Lines(delta) => delta.y / NOTCH_LINES,
        ScrollDelta::Pixels(_) => 0.0,
        // GPUI Fast's Windows wheel set to a screen at a time sends a
        // notch as one page (gpui-fast-windows `page_wheel.rs`,
        // `scroll_delta`).
        #[cfg(feature = "gpui-fast")]
        ScrollDelta::Pages(delta) => delta.y,
    };
    if notches.is_finite() {
        *turned += notches;
    }
    let whole = turned.trunc();
    *turned -= whole;
    whole as i32
}

/// What a [`NumberFieldState`] tells: its number, changed by typing, a step
/// or the wheel.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum NumberFieldEvent {
    /// The new number; `None`, no number, where the field was emptied, as
    /// WinUI 3's may be (windows.md E64).
    Change(Option<f64>),
}

/// What a [`NumberFieldState`] was given that it cannot take, which
/// [`NumberFieldState::fault`] reports.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum NumberFieldFault {
    /// A number that is not finite, given as the value: the field keeps the
    /// number it had, and shows none where it had none.
    Value(f64),
    /// A range with an end that is not finite: the field keeps the range it
    /// had, and where it had none it holds no number and refuses every text.
    Range(f64, f64),
    /// A step that is not finite: the field keeps the step it had.
    Step(f64),
    /// A decimal or group separator that is a digit, a sign or an
    /// exponent's `e` or `E`, or a decimal one that is white space: the
    /// field keeps the separator it had.
    Separator(char),
}

/// A number field's number in its range, KDE's spin box, drawn by
/// [`TextField::number_field`](super::TextField::number_field) over its
/// [`input`](Self::input).
///
/// A number is a whole one, typed text judged as Qt's `QSpinBox` judges
/// it, unless [`decimals`](Self::decimals) gives it digits after the
/// separator, judged then as `QDoubleSpinBox` does. Each edit of the text
/// is:
///
/// - **refused**, where no further typing makes it a number of the range (a
///   letter, a space inside, a `-` where the range has no number below zero
///   (in decimals none at or below it), a `+` where it has none at or above
///   it, a number beyond the range's end on its side of zero, a character
///   past the decimals): the text and the caret stay as they were;
/// - **unfinished**, where further typing can still make one: the text
///   stays, the number does not change;
/// - **a number** of the range: it is the number at once
///   ([`NumberFieldEvent::Change`]).
///
/// A decimal number is read with an exponent too (`1e2`, pasted, is 100;
/// typed key by key, `1e` is refused), as `QLocale::toDouble` reads one
/// (its documentation).
/// White space typed at either end is dropped, and the decimal separator
/// typed on the separator steps over it. The group separator
/// ([`group_separator`](Self::group_separator)) is read where the range
/// reaches 1000 from zero. Enter, the loss of the focus and a step put the
/// number's text back for unfinished text (Qt's `CorrectToPreviousValue`).
///
/// A step, of an arrow, of Up or Down or of a notch of the wheel where the
/// theme states `input.wheel_steps` true, moves the number by
/// [`step`](Self::step), no further than the range's end, gives the field
/// the focus and selects the number; Page Up and Page Down are ten steps,
/// and where `input.interaction` is Qt's so is a step with Control (Command
/// on macOS) held, which adds none elsewhere. Where it is GNOME's, no key
/// steps with Control or Shift held, and a notch or an arrow steps once
/// with them (gnome-rows.md GN-83.21), and an arrow or Up or Down held steps
/// further the longer it is held (GN-84.11, GN-84.12); Control with Page Up
/// and Page Down gives the range's largest and smallest value, the middle
/// button on an arrow ten steps at its press and the secondary one the
/// range's end at its release (GN-89.28); a step leaves nothing selected and
/// the caret before the number (GN-89.27); any text may be typed, and it is
/// read by Enter, by a step and as the focus leaves: the number it begins
/// with counts, else 0, brought into the range (GN-89.29, GN-89.30). Where it
/// is WinUI 3's
/// (windows.md E62 to E66), any text may be typed, and it is read by Enter at
/// the key's release, by a step and as the focus leaves: brought into the
/// range, a text that is no number replaced by the number's, and an empty
/// one no number ([`value`](Self::value) `None`); Escape at its release
/// brings back the number's text, and both keys go no further; Page Up and
/// Page Down move the number by [`large_step`](Self::large_step), Control
/// changes no step, a step leaves the caret at the end and nothing selected,
/// every focus selects the text, the wheel steps once an event and only with
/// the focus, and a held arrow rests while the pointer is off it. An arrow
/// steps at the press and, held, again after `timings.spin_repeat_delay_ms`
/// and then every `timings.spin_repeat_interval_ms`, once where the theme
/// leaves either unstated; the hold ends where the pointer moves off both arrows, the
/// button comes up anywhere, or the field is disabled or no longer drawn,
/// and the pointer moved straight onto the other arrow steps the other way
/// at once and repeats from there (kde-more.md K243). A press on an arrow
/// at its end of the range gives the field the focus. A part of a
/// notch steps by none: it puts the number's text back for unfinished text
/// and selects it; the parts add up to a notch. A focus that follows a key,
/// Tab's, selects the number; a press in the text does not. An arrow is
/// drawn disabled where the number stands at its end of the range, judged
/// by the number the field holds, not by its text. Escape is the window's:
/// the field keeps its number, its text, its selection and the focus, and
/// in a dialog the first press closes it, as Qt's spin box ignores Escape
/// (kde-more.md K270). A typed number is taken as it is typed, so the
/// dialog's close keeps it.
///
/// A number, range or step that is not finite, a separator that is a
/// digit, a sign, `e` or `E`, and a decimal one that is white space, is
/// refused and reported by
/// [`fault`](Self::fault); a field never shows such a number.
pub struct NumberFieldState {
    input: Entity<InputState>,
    judge: Rc<RefCell<Judge>>,
    /// The number, NaN where the field holds none: it was given none that
    /// is finite.
    value: f64,
    /// The value [`new`](Self::new) was given, which each setting after it
    /// rounds and brings into the range again; NaN once the user emptied
    /// the field.
    asked: f64,
    /// What Page Up and Page Down move the number by under WinUI 3's rules.
    large: f64,
    /// The part of a notch the wheel turned since its last whole notch.
    wheel: f32,
    /// The steps gpui-base asked for in the event being handled, up above
    /// zero ([`step_asked`](Self::step_asked)).
    asked_steps: i64,
    /// Whether the text and the input's range are written again from the
    /// number at the next frame: a setting changed.
    stale: bool,
    /// The arrow pressed while the button stays down: up or not.
    held: Option<bool>,
    /// The held arrow's repeat.
    repeat: Option<Task<()>>,
    /// The steps the held arrow made before the one it makes now, and those
    /// the held Up or Down key did ([`grown`]).
    made: u32,
    keyed: u32,
    /// A step of WinUI 3's or of GNOME's gives the field the focus, which
    /// selects nothing then.
    stepped: bool,
    /// Alive while the window's last frame drew the field's arrows: a hold
    /// whose field is gone ends.
    drawn: std::rc::Weak<()>,
    /// The text and the selection before the deletion being made.
    before_edit: Option<(String, Range<usize>)>,
    /// What a setting refused.
    refused: Option<NumberFieldFault>,
    _subscriptions: Vec<Subscription>,
}

/// What the input's validator reads: the numbers, and the text the field
/// shows, which an edit starts from.
struct Judge {
    numbers: Numbers,
    shown: String,
    /// Whether any text may be typed, read only once it is taken
    /// ([`NumberFieldState::reads_late`]).
    free: bool,
}

impl Judge {
    /// Whether the input lets `text` stand after an edit: what is not
    /// refused, with its white space at both ends dropped, or the shown
    /// text with the decimal separator typed beside its own, which the
    /// field then steps over or refuses ([`NumberFieldState::typed`]).
    /// White space added at an end alone is refused here, so the input
    /// keeps its text, caret and history as they were.
    fn allows(&self, text: &str) -> bool {
        if self.free {
            return true;
        }
        let trimmed = text.trim();
        if trimmed == self.shown && text != self.shown {
            return false;
        }
        self.numbers.read(trimmed) != Reading::Refused || self.typed_beside(trimmed)
    }

    fn typed_beside(&self, text: &str) -> bool {
        if self.numbers.decimals.is_none() {
            return false;
        }
        let d = self.numbers.separator;
        let pair: String = [d, d].iter().collect();
        text.match_indices(pair.as_str()).any(|(at, _)| {
            let after = at.saturating_add(d.len_utf8());
            match (text.get(..at), text.get(after..)) {
                (Some(before), Some(rest)) => {
                    before.len().saturating_add(rest.len()) == self.shown.len()
                        && self.shown.starts_with(before)
                        && self.shown.ends_with(rest)
                }
                _ => false,
            }
        })
    }
}

impl EventEmitter<NumberFieldEvent> for NumberFieldState {}

impl Focusable for NumberFieldState {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.input.focus_handle(cx)
    }
}

impl NumberFieldState {
    /// A field showing `value` in `range`, a whole number, its step 1, its
    /// decimal separator `.` and its group separator `,`. A value outside
    /// the range is brought to its nearer end; the range's ends may come in
    /// either order. A value or an end that is not finite is refused
    /// ([`fault`](Self::fault)): the field then shows no number until one
    /// is typed or set, and with such an end it holds none at all.
    pub fn new(
        value: f64,
        range: RangeInclusive<f64>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let numbers = Numbers {
            range: range.into_inner(),
            step: 1.0,
            decimals: None,
            separator: '.',
            group: ',',
        };
        let (low, high) = numbers.range;
        let refused = if !(low.is_finite() && high.is_finite()) {
            Some(NumberFieldFault::Range(low, high))
        } else if !value.is_finite() {
            Some(NumberFieldFault::Value(value))
        } else {
            None
        };
        let asked = value;
        let value = numbers.fitted(asked);
        let shown = numbers.text(value);
        let judge = Rc::new(RefCell::new(Judge {
            numbers,
            shown: shown.clone(),
            free: false,
        }));
        let validator = judge.clone();
        let input = cx.new(|cx| {
            let mut input = InputState::new(window, cx)
                .default_value(shown)
                .validate(move |text, _| validator.try_borrow().is_ok_and(|j| j.allows(text)));
            input.set_mask_pattern(MaskPattern::None, window, cx);
            input
        });
        let subscriptions = vec![cx.subscribe_in(&input, window, Self::on_input)];
        Self {
            input,
            judge,
            value,
            asked,
            large: LARGE,
            wheel: 0.0,
            asked_steps: 0,
            stale: true,
            held: None,
            repeat: None,
            made: 0,
            keyed: 0,
            stepped: false,
            drawn: std::rc::Weak::new(),
            before_edit: None,
            refused,
            _subscriptions: subscriptions,
        }
    }

    /// The step, above zero; a field with another takes typed numbers
    /// alone. One that is not finite is refused ([`fault`](Self::fault)).
    #[must_use]
    pub fn step(mut self, step: f64) -> Self {
        if !step.is_finite() {
            self.refused = Some(NumberFieldFault::Step(step));
            return self;
        }
        self.with(|n| n.step = step)
    }

    /// What Page Up and Page Down move the number by where the theme states
    /// `input.interaction` `WinUiTextBox`, WinUI's `LargeChange` (windows.md
    /// E62): an amount of its own, 10 unless set, whatever
    /// [`step`](Self::step) is. Under the other models a page is ten steps.
    /// Above zero; with another the two keys move nothing, and one that is
    /// not finite is refused ([`fault`](Self::fault)).
    #[must_use]
    pub fn large_step(mut self, step: f64) -> Self {
        if step.is_finite() {
            self.large = step;
        } else {
            self.refused = Some(NumberFieldFault::Step(step));
        }
        self
    }

    /// How many digits stand after the separator, as
    /// `QDoubleSpinBox::decimals` says (its documentation): the number is
    /// rounded to them and a digit typed past them is refused, typed text
    /// judged by [`NumberFieldState`]'s rules (K1078: KDE's spin box refuses a
    /// typed digit past them and a pasted text with more, rounding neither).
    #[must_use]
    pub fn decimals(self, decimals: u8) -> Self {
        self.with(|n| n.decimals = Some(decimals.into()))
    }

    /// The character between a number's whole part and its decimals, shown
    /// and read: the application's locale's, such as `,` for Hungarian,
    /// which the theme does not carry (KDE's Qt writes a number in the
    /// widget's `QLocale`). Unset, `.`. A digit, a sign, `e`, `E` or white
    /// space is refused ([`fault`](Self::fault)), the separator before it
    /// kept.
    #[must_use]
    pub fn decimal_separator(mut self, separator: char) -> Self {
        if !separates_decimals(separator) {
            self.refused = Some(NumberFieldFault::Separator(separator));
            return self;
        }
        self.with(|n| n.separator = separator)
    }

    /// The character between groups of a number's digits that typed text
    /// may hold, read where the range reaches 1000 from zero, as Qt's spin
    /// boxes read it: the application's locale's, which the theme does not
    /// carry (KDE's Qt reads it from the widget's `QLocale`). It is never
    /// shown, and the same character as the decimal separator is none.
    /// Unset, `,`, the C locale's, as `.` is its decimal one. White space
    /// groups too, such as U+00A0 or U+202F. A digit, a sign, `e` or `E` is
    /// refused ([`fault`](Self::fault)).
    #[must_use]
    pub fn group_separator(mut self, group: char) -> Self {
        if !separates(group) {
            self.refused = Some(NumberFieldFault::Separator(group));
            return self;
        }
        self.with(|n| n.group = group)
    }

    /// What the field last refused of what it was given: a number, range or
    /// step that is not finite, a separator that is a digit, a sign, `e` or
    /// `E`, or a decimal one that is white space. `None` where it took
    /// everything.
    pub fn fault(&self) -> Option<NumberFieldFault> {
        self.refused
    }

    /// Sets the range, the ends in either order, and brings the number into
    /// it. A range with an end that is not finite is refused
    /// ([`fault`](Self::fault)) and the field keeps its own.
    pub fn set_range(
        &mut self,
        range: RangeInclusive<f64>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (low, high) = range.into_inner();
        if !(low.is_finite() && high.is_finite()) {
            self.refused = Some(NumberFieldFault::Range(low, high));
            return;
        }
        if let Ok(mut judge) = self.judge.try_borrow_mut() {
            judge.numbers.range = (low, high);
        }
        self.stale = true;
        let held = if self.value.is_finite() {
            self.value
        } else {
            self.asked
        };
        let value = self.numbers().fitted(held);
        self.set(value, false, window, cx);
    }

    /// Sets the step, as [`step`](Self::step) does.
    pub fn set_step(&mut self, step: f64, cx: &mut Context<Self>) {
        if !step.is_finite() {
            self.refused = Some(NumberFieldFault::Step(step));
            return;
        }
        if let Ok(mut judge) = self.judge.try_borrow_mut() {
            judge.numbers.step = step;
        }
        self.stale = true;
        cx.notify();
    }

    fn with(mut self, set: impl FnOnce(&mut Numbers)) -> Self {
        if let Ok(mut judge) = self.judge.try_borrow_mut() {
            set(&mut judge.numbers);
            self.value = judge.numbers.fitted(self.asked);
        }
        self.stale = true;
        self
    }

    /// The number; `None` where the field holds none: it was given none, as
    /// [`new`](Self::new) says, or was emptied under WinUI 3's rules
    /// (windows.md E64).
    pub fn value(&self) -> Option<f64> {
        self.value.is_finite().then_some(self.value)
    }

    /// Sets the number, brought into the range, and shows it. One that is
    /// not finite is refused ([`fault`](Self::fault)): the field keeps its
    /// number.
    pub fn set_value(&mut self, value: f64, window: &mut Window, cx: &mut Context<Self>) {
        if !value.is_finite() {
            self.refused = Some(NumberFieldFault::Value(value));
            return;
        }
        let value = self.numbers().fitted(value);
        self.set(value, false, window, cx);
    }

    /// The text field the number is typed into.
    pub fn input(&self) -> &Entity<InputState> {
        &self.input
    }

    fn numbers(&self) -> Numbers {
        self.judge
            .try_borrow()
            .map_or_else(|_| Numbers::default(), |j| j.numbers.clone())
    }

    fn shown(&self) -> String {
        self.judge
            .try_borrow()
            .map(|j| j.shown.clone())
            .unwrap_or_default()
    }

    /// Whether a step up, and a step down, cannot move the number: it
    /// stands at that end of the range, or the field holds no number.
    pub(crate) fn at_ends(&self) -> (bool, bool) {
        let numbers = self.numbers();
        let (low, high) = numbers.ends();
        let none = !(self.value.is_finite() && numbers.finite());
        (none || self.value >= high, none || self.value <= low)
    }

    /// Writes the text and the input's range from the number where a
    /// setting changed since the last frame. The input holds the range and
    /// the step for screen readers; the field's own arrows are judged by
    /// the number ([`at_ends`](Self::at_ends)), and gpui-base, which reads
    /// the number from the text with `.`, draws none.
    pub(crate) fn sync(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let free = Self::reads_late(cx);
        if let Ok(mut judge) = self.judge.try_borrow_mut() {
            judge.free = free;
        }
        if !self.stale {
            return;
        }
        self.stale = false;
        let numbers = self.numbers();
        let (low, high) = numbers.ends();
        let finite = numbers.finite();
        let step = numbers.step;
        self.input.update(cx, |input, cx| {
            input.set_min(finite.then_some(low), window, cx);
            input.set_max(finite.then_some(high), window, cx);
            input.set_step(NumberStep::from(step), window, cx);
        });
        self.set(self.value, false, window, cx);
    }

    /// Whether the field is WinUI 3's number box (`input.interaction`
    /// `WinUiTextBox`).
    fn winui(cx: &App) -> bool {
        Toolkit::installed(cx, Toolkit::input) == Some(Toolkit::WinUi)
    }

    /// Whether the field is GNOME's spin button (`input.interaction`
    /// `GtkEntry`).
    fn gtk(cx: &App) -> bool {
        Toolkit::installed(cx, Toolkit::input) == Some(Toolkit::Gtk)
    }

    /// Whether any text may be typed, read only once it is taken, by Enter,
    /// a step or the focus leaving: WinUI 3's number box (windows.md E64)
    /// and GNOME's spin button (gnome-rows.md GN-89.29).
    fn reads_late(cx: &App) -> bool {
        Self::winui(cx) || Self::gtk(cx)
    }

    /// Reads the text as WinUI 3's number box does (windows.md E64) and
    /// GNOME's spin button (gnome-rows.md GN-89.29, GN-89.30): a
    /// number, brought into the range, is the field's; in the one an empty
    /// text is no number and any other gives way to the number's, in the
    /// other the number the text begins with counts, else 0
    /// ([`Numbers::leading`], [`GTK_NO_NUMBER`]).
    fn take_text(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.input.read(cx).value().to_string();
        let text = text.trim();
        if Self::gtk(cx) {
            // A field that holds no number, its value refused, keeps none
            // until one is typed.
            let numbers = self.numbers();
            let value = match numbers.leading(text) {
                Some(number) => number,
                None if text.is_empty() && !self.value.is_finite() => self.value,
                None => numbers.fitted(GTK_NO_NUMBER),
            };
            self.set(value, false, window, cx);
            return;
        }
        if text.is_empty() {
            let told = self.value.is_finite();
            self.value = f64::NAN;
            self.asked = f64::NAN;
            self.set(f64::NAN, false, window, cx);
            if told {
                cx.emit(NumberFieldEvent::Change(None));
            }
            return;
        }
        let value = self.numbers().any(text).unwrap_or(self.value);
        self.set(value, false, window, cx);
    }

    /// The caret before the number, where it stands once GNOME's spin button
    /// has read the text (gnome-rows.md GN-89.30).
    fn caret_to_start(&self, cx: &mut Context<Self>) {
        self.input
            .update(cx, |input, cx| input.set_selected_range(0..0, cx));
    }

    /// WinUI 3's Enter and Escape, at their release (windows.md E64):
    /// whether `key` was one.
    pub(crate) fn key_up(
        &mut self,
        key: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        match key {
            "enter" => self.take_text(window, cx),
            "escape" => self.set(self.value, false, window, cx),
            _ => return false,
        }
        let end = self.input.read(cx).value().len();
        self.input
            .update(cx, |input, cx| input.set_selected_range(end..end, cx));
        true
    }

    /// Shows `value`, selected where `select`, and tells it where it is
    /// another number.
    fn set(&mut self, value: f64, select: bool, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.numbers().text(value);
        let shown = self.input.read(cx).value().to_string();
        if let Ok(mut judge) = self.judge.try_borrow_mut() {
            judge.shown = text.clone();
        }
        let length = text.len();
        self.input.update(cx, |input, cx| {
            if shown != text {
                input.set_value(text, window, cx);
            }
            if select {
                input.set_selected_range(0..length, cx);
            }
        });
        if value != self.value && value.is_finite() {
            self.value = value;
            cx.emit(NumberFieldEvent::Change(Some(value)));
        }
        cx.notify();
    }

    /// Puts `text` in the field with `selection` selected, each end before
    /// the character it falls in, as an edit the input's history keeps.
    fn show(&self, text: &str, selection: Range<usize>, window: &mut Window, cx: &mut App) {
        let selection =
            text.floor_char_boundary(selection.start)..text.floor_char_boundary(selection.end);
        let text = text.to_string();
        self.input.update(cx, |input, cx| {
            input.replace_all(text, window, cx);
            input.set_selected_range(selection, cx);
        });
    }

    /// A deletion is about to edit the text: its text and selection are
    /// kept, for a refused one to put back.
    pub(crate) fn edit_starts(&mut self, cx: &App) {
        let input = self.input.read(cx);
        self.before_edit = Some((input.value().to_string(), input.selected_range()));
    }

    /// The deletion [`edit_starts`](Self::edit_starts) saw is over: where
    /// the input's validator refused it, so the text stands as it was, the
    /// selection from before it comes back, which the deletion had moved
    /// over what it would take.
    pub(crate) fn edit_ended(&mut self, cx: &mut Context<Self>) {
        let Some((was, selection)) = self.before_edit.take() else {
            return;
        };
        let input = self.input.read(cx);
        if input.value() == was.as_str() && input.selected_range() != selection {
            self.input
                .update(cx, |input, cx| input.set_selected_range(selection, cx));
        }
    }

    fn on_input(
        &mut self,
        _: &Entity<InputState>,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if Self::reads_late(cx) {
            let winui = Self::winui(cx);
            match event {
                InputEvent::Change => {
                    let text = self.input.read(cx).value().to_string();
                    if let Ok(mut judge) = self.judge.try_borrow_mut() {
                        judge.shown = text;
                    }
                }
                // WinUI 3's Enter reads the text at its release
                // ([`Self::key_up`]).
                InputEvent::PressEnter { .. } if winui => {}
                InputEvent::PressEnter { .. } => {
                    self.take_text(window, cx);
                    self.caret_to_start(cx);
                }
                InputEvent::Blur => {
                    self.stepped = false;
                    // A text the reading leaves as it was keeps its selection,
                    // which a menu that took the focus copies or cuts.
                    let typed = self.input.read(cx).value();
                    self.take_text(window, cx);
                    if !winui && self.input.read(cx).value() != typed {
                        self.caret_to_start(cx);
                    }
                }
                InputEvent::Focus if std::mem::take(&mut self.stepped) => {}
                // GNOME's selects at a focus by Tab alone (gnome-rows.md
                // GN-89.29).
                InputEvent::Focus if winui || window.last_input_was_keyboard() => {
                    let length = self.input.read(cx).value().len();
                    self.input
                        .update(cx, |input, cx| input.set_selected_range(0..length, cx));
                }
                InputEvent::Focus => {}
            }
            return;
        }
        match event {
            InputEvent::Change => self.typed(window, cx),
            InputEvent::PressEnter { .. } => self.set(self.taken(cx), true, window, cx),
            InputEvent::Blur => self.set(self.taken(cx), false, window, cx),
            // Qt's spin box selects its number on a focus by Tab, not by a
            // press in the text (kde-more.md K243).
            InputEvent::Focus if window.last_input_was_keyboard() => {
                let length = self.input.read(cx).value().len();
                self.input
                    .update(cx, |input, cx| input.set_selected_range(0..length, cx));
            }
            InputEvent::Focus => {}
        }
    }

    /// Judges the text an edit left: its white space at both ends dropped,
    /// the caret moved back by what was dropped before it; the decimal
    /// separator typed just before the separator (the caret between the
    /// two) stepped over; then refused, the text and the caret put back,
    /// or kept, and where it is a number of the range, taken.
    fn typed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (text, cursor) = {
            let input = self.input.read(cx);
            (input.value().to_string(), input.cursor())
        };
        let (numbers, shown) = (self.numbers(), self.shown());
        if text == shown {
            return;
        }
        let lead = text.len().saturating_sub(text.trim_start().len());
        let trimmed = text.trim();
        let caret = cursor.saturating_sub(lead).min(trimmed.len());
        let d = numbers.separator;
        let tidied = match (trimmed.get(..caret), trimmed.get(caret..)) {
            (Some(before), Some(after))
                if numbers.decimals.is_some() && before.ends_with(d) && after.starts_with(d) =>
            {
                let mut tidied = before.to_string();
                tidied.push_str(after.get(d.len_utf8()..).unwrap_or_default());
                tidied
            }
            _ => trimmed.to_string(),
        };
        match numbers.read(&tidied) {
            Reading::Refused => {
                // The caret where it stood before the edit: before what an
                // edit that lengthened the text typed, after what one that
                // shortened it took away, where Backspace leaves it.
                let caret = if text.len() < shown.len() {
                    let kept: usize = shown
                        .chars()
                        .zip(text.chars())
                        .take_while(|(a, b)| a == b)
                        .map(|(a, _)| a.len_utf8())
                        .sum();
                    kept.saturating_add(shown.len().saturating_sub(text.len()))
                } else {
                    cursor.saturating_sub(text.len().saturating_sub(shown.len()))
                };
                self.show(&shown, caret..caret, window, cx);
            }
            reading => {
                if tidied != text {
                    self.show(&tidied, caret..caret, window, cx);
                }
                if let Ok(mut judge) = self.judge.try_borrow_mut() {
                    judge.shown = tidied;
                }
                if let Reading::Number(number) = reading
                    && number != self.value
                {
                    self.value = number;
                    cx.emit(NumberFieldEvent::Change(Some(number)));
                }
            }
        }
        cx.notify();
    }

    /// The number the text leaves: its own where it is one of the range,
    /// else the last one; and whether it was one.
    fn read(&self, cx: &App) -> (f64, bool) {
        let text = self.input.read(cx).value();
        match self.numbers().read(text.trim()) {
            Reading::Number(number) => (number, true),
            Reading::Unfinished | Reading::Refused => (self.value, false),
        }
    }

    fn taken(&self, cx: &App) -> f64 {
        self.read(cx).0
    }

    /// Moves the number `count` steps up or down, no further than the
    /// range's end, gives the field the focus and selects the number;
    /// after unfinished text the number's text comes back and it does not
    /// step, as Qt's `stepBy` does. `count` 0 steps by none.
    pub(crate) fn step_by(
        &mut self,
        up: bool,
        count: u32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if Self::reads_late(cx) {
            self.read_and_step(|numbers, value| numbers.moved(value, up, count), window, cx);
            return;
        }
        let (value, held) = self.read(cx);
        let value = if held {
            self.numbers().moved(value, up, count)
        } else {
            value
        };
        self.input.update(cx, |input, cx| input.focus(window, cx));
        self.set(value, true, window, cx);
    }

    /// Takes `count` steps up or down that gpui-base's `NumberInput` asks
    /// for, once the event it handles is over and as one move: it asks for
    /// each of a page key's ten steps apart (gpui-base `number_input.rs`,
    /// `Stepper::step`), which would tell ten changes and, after unfinished
    /// text, step nine times from the number that came back.
    pub(crate) fn step_asked(
        &mut self,
        up: bool,
        count: u32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let first = self.asked_steps == 0;
        let count = i64::from(count);
        let count = if up { count } else { count.saturating_neg() };
        self.asked_steps = self.asked_steps.saturating_add(count);
        if first {
            cx.defer_in(window, |this, window, cx| {
                let steps = std::mem::take(&mut this.asked_steps);
                let count = u32::try_from(steps.unsigned_abs()).unwrap_or(u32::MAX);
                this.step_by(steps > 0, count, window, cx);
            });
        }
    }

    /// A step of WinUI 3's number box and of GNOME's spin button, `moved`
    /// from the number the typed text reads as (windows.md E62, gnome-rows.md
    /// GN-89.29): the field has the focus, nothing selected and the caret at
    /// the text's end in the one (E63), before the number in the other
    /// (GN-89.27).
    fn read_and_step(
        &mut self,
        moved: impl FnOnce(&Numbers, f64) -> f64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.take_text(window, cx);
        if !self.input.focus_handle(cx).is_focused(window) {
            self.stepped = true;
            self.input.update(cx, |input, cx| input.focus(window, cx));
        }
        let value = moved(&self.numbers(), self.value);
        self.set(value, false, window, cx);
        let caret = if Self::gtk(cx) {
            0
        } else {
            self.input.read(cx).value().len()
        };
        self.input
            .update(cx, |input, cx| input.set_selected_range(caret..caret, cx));
    }

    /// The range's largest value, or its smallest where not `up`: GNOME's
    /// Control with Page Up or Page Down, and the secondary button let go on
    /// an arrow (gnome-rows.md GN-89.28).
    pub(crate) fn go_to_end(&mut self, up: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.read_and_step(
            |numbers, _| {
                let (low, high) = numbers.ends();
                numbers.fitted(if up { high } else { low })
            },
            window,
            cx,
        );
    }

    /// A press on the up arrow, or the down one where not `up`: a step at
    /// once, and the held arrow's repeat ([`repeat_from`](Self::repeat_from)).
    pub(crate) fn press(&mut self, up: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.held = Some(up);
        self.repeat_from(up, window, cx);
    }

    /// The steps of the held arrow's next step: [`steps_with`](Self::steps_with)'s,
    /// under GNOME's rules [`grown`].
    fn held_steps(&mut self, window: &Window, cx: &App) -> u32 {
        let at = self.made;
        self.made = at.saturating_add(1);
        if Toolkit::installed(cx, Toolkit::input) == Some(Toolkit::Gtk) {
            grown(at, ONES_HELD)
        } else {
            Self::steps_with(&window.modifiers(), cx)
        }
    }

    /// The button came up, or the field was disabled: the held arrow, if
    /// any, stops.
    pub(crate) fn release(&mut self) {
        self.held = None;
        self.repeat = None;
    }

    /// The frame being drawn draws the field's arrows, `token` alive while
    /// it is the window's: a hold ends where no frame draws them.
    pub(crate) fn drawn_with(&mut self, token: &Rc<()>) {
        self.drawn = Rc::downgrade(token);
    }

    /// A press on an arrow that stands at its end of the range: the field
    /// takes the focus and nothing steps (kde-more.md K243).
    pub(crate) fn focus_field(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.input.update(cx, |input, cx| input.focus(window, cx));
    }

    /// The pointer moved while an arrow is held, now over the up arrow
    /// (`Some(true)`), the down one (`Some(false)`) or neither: straight
    /// onto the other arrow it steps that way at once and repeats from
    /// there; off both the hold ends, so coming back onto either arrow does
    /// nothing (design run 15, Q8). Qt's spin box does so once it repeats;
    /// before its first repeat it judges no move and goes on repeating
    /// (kde-more.md K243), a difference `limits.md` names. WinUI 3's held
    /// arrow rests while the pointer is off it and repeats again once it is
    /// back, after the delay (windows.md E65: it stops while the pointer is
    /// off the button).
    pub(crate) fn pointer_over(
        &mut self,
        over: Option<bool>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if Self::winui(cx) {
            if let Some(held) = self.held {
                if over != Some(held) {
                    self.repeat = None;
                } else if self.repeat.is_none() {
                    self.repeat(held, window, cx);
                }
            }
            return;
        }
        match (self.held, over) {
            (Some(held), Some(up)) if held != up => {
                self.held = Some(up);
                self.repeat_from(up, window, cx);
            }
            (Some(_), None) => self.release(),
            _ => {}
        }
    }

    /// A step of the held arrow now, and again after
    /// `timings.spin_repeat_delay_ms` and then every
    /// `timings.spin_repeat_interval_ms` while it is held, until the number
    /// stands at the range's end, where the hold ends; no repeat where the
    /// theme leaves either unstated.
    fn repeat_from(&mut self, up: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.made = 0;
        let count = self.held_steps(window, cx);
        self.step_by(up, count, window, cx);
        self.repeat(up, window, cx);
    }

    /// The held arrow's steps after its first ([`repeat_from`](Self::repeat_from)).
    fn repeat(&mut self, up: bool, window: &mut Window, cx: &mut Context<Self>) {
        let timings = super::ThemeSource::of(cx).and_then(|super::ThemeSource::Next(r)| {
            r.timings
                .spin_repeat_delay_ms
                .zip(r.timings.spin_repeat_interval_ms)
        });
        self.repeat = timings.map(|(delay, interval)| {
            let (delay, interval) = (
                Duration::from_millis(delay.into()),
                Duration::from_millis(interval.into()),
            );
            cx.spawn_in(window, async move |this, cx| {
                let mut wait = delay;
                loop {
                    cx.background_executor().timer(wait).await;
                    wait = interval;
                    let going = this.update_in(cx, |this, window, cx| {
                        let (high, low) = this.at_ends();
                        if this.drawn.upgrade().is_none() {
                            this.release();
                            return false;
                        }
                        if this.held != Some(up) {
                            return false;
                        }
                        // At the range's end the hold ends, as Qt's
                        // repeat stops there (kde-more.md K243).
                        if (up && high) || (!up && low) {
                            this.release();
                            return false;
                        }
                        let count = this.held_steps(window, cx);
                        this.step_by(up, count, window, cx);
                        true
                    });
                    if !matches!(going, Ok(true)) {
                        break;
                    }
                }
            })
        });
    }

    /// [`LONG`] steps up, or down where not `up`: the step modifier with Up
    /// or Down, bound in the field's text field (`keys::SpinLongUp`), and the
    /// middle button on GNOME's arrow (gnome-rows.md GN-89.28).
    pub(crate) fn long_step(&mut self, up: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.step_by(up, LONG, window, cx);
    }

    /// The steps of one step while `modifiers` are held: [`LONG`] with the
    /// platform's step modifier where the theme states a field as Qt's, else
    /// one: GNOME's wheel steps alike with Ctrl or Shift held (gnome-rows.md
    /// GN-83.21), and WinUI 3's keys do (windows.md E62).
    pub(crate) fn steps_with(modifiers: &Modifiers, cx: &App) -> u32 {
        if modifiers.secondary(cx) && super::text_field::line_edit(cx) {
            LONG
        } else {
            1
        }
    }

    /// Takes a key the field steps by where the theme states whose field it
    /// is: Page Up and Page Down [`LONG`] steps, Up and Down [`LONG`] with
    /// Qt's step modifier; whether it was one of them. What gpui-base's
    /// `NumberInput` binds under Qt's rules, the page keys alone and the
    /// arrows alone, goes to it first ([`step_asked`](Self::step_asked)).
    /// Under GNOME's rules with no modifier alone (gnome-rows.md GN-83.21,
    /// GN-89.28), Up and Down held [`grown`] (GN-84.12), but for Control with
    /// Page Up and Page Down, which go to the range's ends
    /// ([`go_to_end`](Self::go_to_end)); under WinUI 3's with Control or without,
    /// Page Up and Page Down by [`large_step`](Self::large_step) (windows.md
    /// E62; Shift and Alt were not read).
    pub(crate) fn key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let stroke = &event.keystroke;
        let m = stroke.modifiers;
        let up_key = matches!(stroke.key.as_str(), "up" | "pageup");
        match Toolkit::installed(cx, Toolkit::input) {
            Some(Toolkit::Gtk)
                if m.secondary(cx)
                    && m.number_of_modifiers() == 1
                    && matches!(stroke.key.as_str(), "pageup" | "pagedown") =>
            {
                self.go_to_end(up_key, window, cx);
                return true;
            }
            Some(Toolkit::Gtk) if m.modified() => return false,
            Some(Toolkit::Gtk) if matches!(stroke.key.as_str(), "up" | "down") => {
                self.keyed = if event.is_held {
                    self.keyed.saturating_add(1)
                } else {
                    0
                };
                self.step_by(up_key, grown(self.keyed, ONES_KEYED), window, cx);
                return true;
            }
            Some(Toolkit::WinUi) => {
                if m.alt || m.shift || m.platform || m.function {
                    return false;
                }
                match stroke.key.as_str() {
                    "up" | "down" => self.step_by(up_key, 1, window, cx),
                    "pageup" | "pagedown" => {
                        let step = self.large;
                        let page = move |numbers: &Numbers, value: f64| {
                            let numbers = Numbers {
                                step,
                                ..numbers.clone()
                            };
                            numbers.moved(value, up_key, 1)
                        };
                        self.read_and_step(page, window, cx);
                    }
                    _ => return false,
                }
                return true;
            }
            _ => {}
        }
        let long = Self::steps_with(&stroke.modifiers, cx) == LONG;
        let up = match stroke.key.as_str() {
            "pageup" => true,
            "pagedown" => false,
            "up" if long => true,
            "down" if long => false,
            _ => return false,
        };
        self.step_by(up, LONG, window, cx);
        true
    }

    /// Takes the wheel's `event` over the field: its notches step, [`LONG`]
    /// steps each with the step modifier, a part of one adds up with those
    /// before and the rest kept, the steps the whole notches cut towards
    /// zero ([`NOTCH_LINES`]); a notch sideways is none, and a touchpad's
    /// scroll by pixels never steps (kde-more.md K1081: the angle delta
    /// alone steps, `trunc(r / 120)` of its kept sum; a pixel delta alone
    /// none). WinUI 3's steps once an event, whatever its size, and only
    /// with the focus (windows.md E66). Whether the field took it.
    pub(crate) fn wheel(
        &mut self,
        event: &ScrollEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if Self::winui(cx) {
            let turned = match event.delta {
                ScrollDelta::Lines(delta) => delta.y,
                ScrollDelta::Pixels(delta) => f32::from(delta.y),
                #[cfg(feature = "gpui-fast")]
                ScrollDelta::Pages(delta) => delta.y,
            };
            let takes = self.input.focus_handle(cx).is_focused(window);
            if takes && turned != 0.0 {
                self.step_by(turned > 0.0, 1, window, cx);
            }
            return takes;
        }
        let whole = whole_notches(&mut self.wheel, event);
        // A part of a notch is no step, which alone reads GNOME's text.
        if whole == 0 && Self::gtk(cx) {
            return true;
        }
        let count = whole
            .unsigned_abs()
            .saturating_mul(Self::steps_with(&event.modifiers, cx));
        self.step_by(whole > 0, count, window, cx);
        true
    }
}

/// A range of numbers gone through by a step, written with `decimals`
/// digits after `separator`, whole where `None`, and read with `group`
/// between groups of digits.
#[derive(Clone, Debug, PartialEq)]
struct Numbers {
    range: (f64, f64),
    step: f64,
    /// Digits after the separator: `None` for whole numbers, Qt's
    /// `QSpinBox`; some for `QDoubleSpinBox`'s.
    decimals: Option<usize>,
    separator: char,
    group: char,
}

impl Default for Numbers {
    fn default() -> Self {
        Self {
            range: (0.0, 0.0),
            step: 1.0,
            decimals: None,
            separator: '.',
            group: ',',
        }
    }
}

/// What typed text is to the range, as Qt's validator judges it.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Reading {
    /// A number of the range (Qt's `Acceptable`).
    Number(f64),
    /// No number of the range, which further typing can still make one
    /// (`Intermediate`).
    Unfinished,
    /// What no further typing makes a number of the range (`Invalid`).
    Refused,
}

impl Numbers {
    /// The range's ends, the lower first, each rounded as a number is.
    fn ends(&self) -> (f64, f64) {
        let (a, b) = self.range;
        let (low, high) = if b < a { (b, a) } else { (a, b) };
        (self.rounded(low), self.rounded(high))
    }

    /// The group separator, none where it is the decimal one.
    fn group(&self) -> Option<char> {
        (self.group != self.separator).then_some(self.group)
    }

    /// `value` rounded to its decimals, a whole number to the nearest; no
    /// sign before a zero.
    fn rounded(&self, value: f64) -> f64 {
        let rounded = match self.decimals {
            Some(digits) => format!("{value:.digits$}").parse::<f64>().unwrap_or(value),
            None => value.round(),
        };
        if rounded == 0.0 { 0.0 } else { rounded }
    }

    /// Whether both ends of the range are finite numbers.
    fn finite(&self) -> bool {
        let (low, high) = self.range;
        low.is_finite() && high.is_finite()
    }

    /// `value` rounded and brought into the range; NaN, no number, where it
    /// or an end of the range is not finite.
    fn fitted(&self, value: f64) -> f64 {
        if !(value.is_finite() && self.finite()) {
            return f64::NAN;
        }
        self.clamped(self.rounded(value))
    }

    /// `value` as the field shows it: nothing where it is not finite.
    fn text(&self, value: f64) -> String {
        if !value.is_finite() {
            return String::new();
        }
        let rounded = self.rounded(value);
        let written = match self.decimals {
            Some(digits) => format!("{rounded:.digits$}"),
            None => format!("{rounded}"),
        };
        if self.separator == '.' {
            written
        } else {
            written.replace('.', self.separator.encode_utf8(&mut [0; 4]))
        }
    }

    fn clamped(&self, value: f64) -> f64 {
        let (low, high) = self.ends();
        if value < low {
            low
        } else if value > high {
            high
        } else {
            value
        }
    }

    fn holds(&self, value: f64) -> bool {
        let (low, high) = self.ends();
        value >= low && value <= high
    }

    /// `value` moved by `count` steps up or down, no further than the
    /// range's end; `value` where the step is no number above zero.
    fn moved(&self, value: f64, up: bool, count: u32) -> f64 {
        if !(self.step > 0.0 && self.step.is_finite()) {
            return value;
        }
        let by = self.step * f64::from(count);
        self.fitted(if up { value + by } else { value - by })
    }

    /// Whether the range reaches [`GROUPED_FROM`] from zero: the larger of
    /// its ends' distances from zero (kde-more.md K1082).
    fn grouped_range(&self) -> bool {
        let (low, high) = self.ends();
        low.abs().max(high.abs()) >= GROUPED_FROM
    }

    /// The number `text` is, brought into the range, its group separators
    /// left out; `None` where it is none.
    fn any(&self, text: &str) -> Option<f64> {
        let plain = self.group().map(|group| without(text, group));
        let number = self.decimal(text).or_else(|| self.decimal(&plain?))?;
        Some(self.fitted(number))
    }

    /// The number `text` leaves in GNOME's spin button, brought into the
    /// range (gnome-rows.md GN-89.30): its own where it is one as a whole
    /// ([`any`](Self::any)), else the one it [begins](Self::begun) with;
    /// `None` where it begins with none.
    fn leading(&self, text: &str) -> Option<f64> {
        let text = text.trim();
        self.any(text)
            .or_else(|| self.begun(text).map(|number| self.fitted(number)))
    }

    /// The number `text` begins with: a sign and digits, with decimals the
    /// separator and the digits after it too; `None` where it begins with
    /// none.
    fn begun(&self, text: &str) -> Option<f64> {
        let digits = |s: &str| s.chars().take_while(char::is_ascii_digit).count();
        let rest = text.strip_prefix(['+', '-']).unwrap_or(text);
        let sign = text.len().saturating_sub(rest.len());
        let whole = digits(rest);
        let end = sign.saturating_add(whole);
        let part = rest.get(whole..)?.strip_prefix(self.separator);
        let end = match part.filter(|_| self.decimals.is_some()) {
            Some(part) => end
                .saturating_add(self.separator.len_utf8())
                .saturating_add(digits(part)),
            None => end,
        };
        self.decimal(text.get(..end)?)
    }

    /// What `text`, typed, is to the range, as Qt's spin box's validator
    /// judges it.
    fn read(&self, text: &str) -> Reading {
        if !self.finite() {
            return Reading::Refused;
        }
        if self.decimals.is_some() {
            self.read_decimal(text)
        } else {
            self.read_whole(text)
        }
    }

    /// As `QSpinBox` judges it.
    fn read_whole(&self, text: &str) -> Reading {
        let (low, high) = self.ends();
        let open = low != high;
        let starts = (text == "-" && low < 0.0) || (text == "+" && high >= 0.0);
        if open && (text.is_empty() || starts) {
            return Reading::Unfinished;
        }
        if text.starts_with('-') && low >= 0.0 {
            return Reading::Refused;
        }
        let number = whole(text).or_else(|| {
            let group = self
                .group()
                .filter(|g| self.grouped_range() && text.contains(*g) && !doubled(text, *g))?;
            whole(&without(text, group))
        });
        number.map_or(Reading::Refused, |number| self.ranged(number))
    }

    /// As `QDoubleSpinBox` judges it.
    fn read_decimal(&self, text: &str) -> Reading {
        let (low, high) = self.ends();
        let open = low != high;
        let d = self.separator;
        let sign = |c: char| (c == '+' && high >= 0.0) || (c == '-' && low <= 0.0);
        let mut chars = text.chars();
        match (chars.next(), chars.next(), chars.next()) {
            (None, ..) => {
                return if open {
                    Reading::Unfinished
                } else {
                    Reading::Refused
                };
            }
            (Some(c), None, _) if c == d || sign(c) => return Reading::Unfinished,
            (Some(s), Some(c), None) if sign(s) && c == d => return Reading::Unfinished,
            _ => {}
        }
        let group = self.group();
        let is_group = |c: char| Some(c) == group;
        if text.starts_with(is_group) {
            return Reading::Refused;
        }
        let gap = |c: char| c.is_whitespace() || is_group(c);
        match text.split_once(d) {
            Some((_, after)) => {
                // Every character after it counts, an exponent's too.
                let digits = after.chars().count();
                if self.decimals.is_some_and(|most| digits > most) || after.chars().any(gap) {
                    return Reading::Refused;
                }
            }
            None => {
                let mut back = text.chars().rev();
                if let (Some(last), Some(before)) = (back.next(), back.next())
                    && gap(last)
                    && gap(before)
                {
                    return Reading::Refused;
                }
            }
        }
        let number = match self.decimal(text) {
            Some(number) => number,
            None => {
                let Some(g) = group.filter(|g| text.contains(*g)) else {
                    return Reading::Refused;
                };
                if !self.grouped_range() || doubled(text, g) {
                    return Reading::Refused;
                }
                match self.decimal(&without(text, g)) {
                    Some(number) => number,
                    None => return Reading::Refused,
                }
            }
        };
        self.ranged(number)
    }

    /// `text` read as a decimal number: an optional `+` or `-`, digits,
    /// and the separator with digits after it, a digit at least; then an
    /// exponent where given, `e` or `E`, an optional sign and digits, as
    /// `QLocale::toDouble` reads `1.234e1` as 12.34 (its documentation).
    fn decimal(&self, text: &str) -> Option<f64> {
        let negative = text.starts_with('-');
        let rest = text.strip_prefix(['+', '-']).unwrap_or(text);
        let (rest, exponent) = match rest.split_once(['e', 'E']) {
            Some((rest, exponent)) => (rest, Some(exponent)),
            None => (rest, None),
        };
        let exponent = match exponent {
            Some(exponent) => {
                let digits = exponent.strip_prefix(['+', '-']).unwrap_or(exponent);
                if digits.is_empty() || !digits.chars().all(|c| c.is_ascii_digit()) {
                    return None;
                }
                Some(exponent)
            }
            None => None,
        };
        let (whole, part) = match rest.split_once(self.separator) {
            Some((whole, part)) => (whole, Some(part)),
            None => (rest, None),
        };
        let digits = |s: &str| s.chars().all(|c| c.is_ascii_digit());
        let fraction = part.unwrap_or_default();
        if !digits(whole) || !digits(fraction) || (whole.is_empty() && fraction.is_empty()) {
            return None;
        }
        let mut written = String::with_capacity(text.len().saturating_add(1));
        if negative {
            written.push('-');
        }
        written.push_str(whole);
        if part.is_some() {
            written.push('.');
            written.push_str(fraction);
        }
        if let Some(exponent) = exponent {
            written.push('e');
            written.push_str(exponent);
        }
        written.parse::<f64>().ok().filter(|n| n.is_finite())
    }

    /// What `number`, read from typed text, is to the range: one of it; or
    /// refused where no further typing brings it in (beyond the end on its
    /// side of zero, or a range of one number); else unfinished.
    fn ranged(&self, number: f64) -> Reading {
        let number = if number == 0.0 { 0.0 } else { number };
        let (low, high) = self.ends();
        if self.holds(number) {
            Reading::Number(number)
        } else if low >= high || (number >= 0.0 && number > high) || (number < 0.0 && number < low)
        {
            Reading::Refused
        } else {
            Reading::Unfinished
        }
    }
}

/// Whether `c` can stand between a number's parts: no digit, no sign and no
/// exponent's letter, which typed text would be read as.
fn separates(c: char) -> bool {
    !(c.is_ascii_digit() || matches!(c, '+' | '-' | 'e' | 'E'))
}

/// Whether `c` can be the decimal separator: one that [`separates`], and no
/// white space, which the field drops at either end of its text, so a
/// separator typed last would go. White space may group digits (U+00A0,
/// U+202F).
fn separates_decimals(c: char) -> bool {
    separates(c) && !c.is_whitespace()
}

/// `text` read as a whole number: an optional `+` or `-`, then digits.
fn whole(text: &str) -> Option<f64> {
    let digits = text.strip_prefix(['+', '-']).unwrap_or(text);
    if digits.is_empty() || !digits.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    text.parse::<f64>().ok().filter(|n| n.is_finite())
}

/// Whether `group` stands twice in a row in `text`.
fn doubled(text: &str, group: char) -> bool {
    text.chars()
        .zip(text.chars().skip(1))
        .any(|pair| pair == (group, group))
}

/// `text` with every `group` taken out.
fn without(text: &str, group: char) -> String {
    text.chars().filter(|c| *c != group).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn whole_in(low: f64, high: f64) -> Numbers {
        Numbers {
            range: (low, high),
            ..Numbers::default()
        }
    }

    fn decimal_in(low: f64, high: f64, decimals: usize) -> Numbers {
        Numbers {
            range: (low, high),
            decimals: Some(decimals),
            ..Numbers::default()
        }
    }

    /// GN-89.30: the number a text begins with, none where it begins with
    /// none. Read as a whole alone, as Qt's, `427x` would be none.
    #[test]
    fn gnomes_text_counts_as_the_number_it_begins_with() {
        let whole = whole_in(-50.0, 2000.0);
        for (text, want) in [
            ("", None),
            ("x", None),
            ("x7", None),
            ("-", None),
            (" 7", Some(7.0)),
            ("427x", Some(427.0)),
            ("427x9", Some(427.0)),
            ("-42x", Some(-42.0)),
            ("-427x", Some(-50.0)),
            // A number as a whole, by the field's own parser.
            ("1,000", Some(1000.0)),
        ] {
            assert_eq!(whole.leading(text), want, "{text:?}");
        }
        let decimal = decimal_in(-50.0, 50.0, 2);
        assert_eq!(decimal.leading("-4.25"), Some(-4.25));
        assert_eq!(decimal.leading("-4.25x"), Some(-4.25));
    }

    #[test]
    fn a_sign_alone_is_unfinished_where_the_range_has_its_side() {
        assert_eq!(whole_in(0.0, 10.0).read("+"), Reading::Unfinished);
        assert_eq!(whole_in(-10.0, -1.0).read("+"), Reading::Refused);
        assert_eq!(decimal_in(-10.0, -1.0, 1).read("+"), Reading::Refused);
        assert_eq!(decimal_in(0.0, 10.0, 1).read("+"), Reading::Unfinished);
        // `-` alone at `min == 0`: refused for whole numbers, unfinished for
        // decimals.
        assert_eq!(whole_in(0.0, 10.0).read("-"), Reading::Refused);
        assert_eq!(decimal_in(0.0, 10.0, 1).read("-"), Reading::Unfinished);
        assert_eq!(whole_in(-10.0, 10.0).read("-"), Reading::Unfinished);
        assert_eq!(whole_in(0.0, 10.0).read("-0"), Reading::Refused);
    }

    #[test]
    fn empty_text_is_unfinished_unless_the_range_is_one_number() {
        assert_eq!(whole_in(0.0, 10.0).read(""), Reading::Unfinished);
        assert_eq!(decimal_in(0.0, 10.0, 2).read(""), Reading::Unfinished);
        assert_eq!(whole_in(5.0, 5.0).read(""), Reading::Refused);
        assert_eq!(decimal_in(5.0, 5.0, 2).read(""), Reading::Refused);
        assert_eq!(whole_in(5.0, 5.0).read("5"), Reading::Number(5.0));
        assert_eq!(whole_in(5.0, 5.0).read("4"), Reading::Refused);
    }

    #[test]
    fn a_number_beyond_the_end_on_its_side_of_zero_is_refused() {
        let n = whole_in(10.0, 100.0);
        assert_eq!(n.read("5"), Reading::Unfinished);
        assert_eq!(n.read("500"), Reading::Refused);
        assert_eq!(n.read("50"), Reading::Number(50.0));
        let n = whole_in(-100.0, -10.0);
        assert_eq!(n.read("-5"), Reading::Unfinished);
        assert_eq!(n.read("-500"), Reading::Refused);
        let n = decimal_in(10.0, 100.0, 1);
        assert_eq!(n.read("5"), Reading::Unfinished);
        assert_eq!(n.read("500"), Reading::Refused);
    }

    /// White space groups digits, as U+00A0 does in Hungarian and French
    /// numbers: `1 000,5` with `,` between the whole part and the decimals.
    #[test]
    fn a_no_break_space_groups_digits() {
        let n = Numbers {
            separator: ',',
            group: '\u{a0}',
            ..decimal_in(0.0, 5000.0, 1)
        };
        assert_eq!(n.read("1\u{a0}000,5"), Reading::Number(1000.5));
        let narrow = Numbers {
            group: '\u{202f}',
            ..n
        };
        assert_eq!(narrow.read("1\u{202f}000,5"), Reading::Number(1000.5));
    }

    /// The separators refused, as the other connectors refuse them: a
    /// digit, a sign, `e` or `E` for either, white space for the decimal
    /// one alone, the separator before it kept.
    #[test]
    fn the_separators_refuse_what_a_number_holds() {
        for c in ['0', '9', '+', '-', 'e', 'E'] {
            assert!(!separates(c) && !separates_decimals(c), "{c:?}");
        }
        for c in [' ', '\u{a0}', '\u{202f}', '\t'] {
            assert!(separates(c) && !separates_decimals(c), "{c:?}");
        }
        for c in ['.', ',', '\u{66b}'] {
            assert!(separates(c) && separates_decimals(c), "{c:?}");
        }
    }

    #[test]
    fn group_separators_are_read_where_the_range_reaches_1000() {
        assert_eq!(whole_in(0.0, 5000.0).read("1,000"), Reading::Number(1000.0));
        assert_eq!(whole_in(0.0, 999.0).read("1,000"), Reading::Refused);
        assert_eq!(
            whole_in(-5000.0, 0.0).read("-1,000"),
            Reading::Number(-1000.0)
        );
        assert_eq!(whole_in(0.0, 5000.0).read("1,,000"), Reading::Refused);
        assert_eq!(
            decimal_in(0.0, 5000.0, 2).read("1,000"),
            Reading::Number(1000.0)
        );
        assert_eq!(decimal_in(0.0, 999.0, 2).read("1,000"), Reading::Refused);
        assert_eq!(decimal_in(0.0, 5000.0, 2).read("1,,000"), Reading::Refused);
        assert_eq!(decimal_in(0.0, 5000.0, 2).read(",5"), Reading::Refused);
        // After the separator no group separator and no space stands.
        assert_eq!(decimal_in(0.0, 5000.0, 3).read("1.0,0"), Reading::Refused);
        assert_eq!(decimal_in(0.0, 5000.0, 3).read("1. 5"), Reading::Refused);
        // Without the separator, the text ends in no two gaps.
        assert_eq!(decimal_in(0.0, 5000.0, 2).read("1, "), Reading::Refused);
        // A group separator that is the decimal one is none.
        let n = Numbers {
            group: '.',
            ..whole_in(0.0, 5000.0)
        };
        assert_eq!(n.read("1.000"), Reading::Refused);
    }

    #[test]
    fn digits_past_the_decimals_are_refused() {
        assert_eq!(decimal_in(0.0, 10.0, 1).read("0.25"), Reading::Refused);
        assert_eq!(decimal_in(0.0, 10.0, 2).read("0.25"), Reading::Number(0.25));
        assert_eq!(decimal_in(0.0, 10.0, 2).read("."), Reading::Unfinished);
        assert_eq!(decimal_in(0.0, 10.0, 2).read("+."), Reading::Unfinished);
        assert_eq!(decimal_in(0.0, 10.0, 2).read("1."), Reading::Number(1.0));
        assert_eq!(whole_in(0.0, 10.0).read("1.0"), Reading::Refused);
    }

    /// Decimal rule 7: a decimal is read with an exponent too; typed key by
    /// key, `1e` is refused; every character after the separator counts
    /// against the decimals.
    #[test]
    fn a_decimal_is_read_with_an_exponent() {
        let n = decimal_in(0.0, 1000.0, 2);
        assert_eq!(n.read("1e2"), Reading::Number(100.0));
        assert_eq!(n.read("1E+2"), Reading::Number(100.0));
        assert_eq!(n.read("1e"), Reading::Refused);
        assert_eq!(n.read("1e+"), Reading::Refused);
        assert_eq!(n.read("5e-1"), Reading::Number(0.5));
        assert_eq!(n.read("1e4"), Reading::Refused, "10000 is past 1000");
        assert_eq!(
            decimal_in(0.0, 100.0, 5).read("1.234e1"),
            Reading::Number(12.34)
        );
        assert_eq!(
            n.read("1.2e1"),
            Reading::Refused,
            "three characters after it"
        );
        assert_eq!(whole_in(0.0, 1000.0).read("1e2"), Reading::Refused);
    }

    #[test]
    fn a_number_is_written_with_its_separator_and_decimals() {
        let n = Numbers {
            separator: ',',
            group: '.',
            ..decimal_in(0.0, 10.0, 2)
        };
        assert_eq!(n.text(0.3), "0,30");
        assert_eq!(n.read("0,3"), Reading::Number(0.3));
        assert_eq!(whole_in(-5.0, 5.0).text(-0.0), "0");
        assert_eq!(whole_in(-5.0, 5.0).text(3.0), "3");
        assert_eq!(decimal_in(-5.0, 5.0, 1).text(-0.01), "0.0");
    }

    #[test]
    fn a_step_goes_no_further_than_the_range() {
        let n = whole_in(0.0, 10.0);
        assert_eq!(n.moved(9.0, true, 1), 10.0);
        assert_eq!(n.moved(9.0, true, 5), 10.0);
        assert_eq!(n.moved(1.0, false, 5), 0.0);
        assert_eq!(n.moved(5.0, true, 0), 5.0);
        let n = Numbers {
            step: 0.1,
            ..decimal_in(0.0, 1.0, 1)
        };
        assert_eq!(n.moved(0.2, true, 1), 0.3);
    }

    #[test]
    fn the_separator_typed_beside_its_own_is_let_through_to_be_judged() {
        let judge = Judge {
            numbers: decimal_in(0.0, 10.0, 2),
            shown: "1.5".into(),
            free: false,
        };
        assert!(judge.allows("1..5"));
        assert!(!judge.allows("1..55"));
        assert!(judge.allows(" 5"));
        assert!(judge.allows("5 "));
        let judge = Judge {
            numbers: whole_in(0.0, 10.0),
            shown: "1".into(),
            free: false,
        };
        assert!(!judge.allows("1.."));
    }
}
