//! [`NumberFieldState`]: a number field's number, its range, and the text
//! typed into it judged as KDE's spin boxes judge it, drawn by
//! [`TextField::number_field`](super::TextField::number_field).

use std::cell::RefCell;
use std::ops::RangeInclusive;
use std::rc::Rc;

use gpui::{
    App, AppContext as _, Context, Entity, EventEmitter, FocusHandle, Focusable, ScrollDelta,
    ScrollEvent, Subscription, Window,
};
use gpui_base::input::{MaskPattern, NumberStep};
use gpui_component::input::{InputEvent, InputState};

/// How many lines of gpui's wheel event a notch of the wheel is: gpui's
/// Linux platform sends 3 a notch (gpui_platform_linux, `SCROLL_LINES`:
/// Wayland's `value120` over 120 times 3, X11's 3), and Windows the lines
/// its wheel setting gives, 3 unless the user changed it
/// (gpui_platform_windows events.rs, `wheel_scroll_amount`).
const NOTCH_LINES: f32 = 3.0;

/// How many logical pixels of a touchpad's scroll are one notch: Qt counts
/// 12 of a notch's 120 parts for each (qtwayland v6.12.1
/// `qwaylandinputdevice.cpp`, as the iced connector reads it).
const NOTCH_PIXELS: f32 = 10.0;

/// How far from zero a range reaches where Qt's spin boxes read typed text
/// with group separators in it (`QSpinBoxPrivate::validateAndInterpret`,
/// `QDoubleSpinBoxPrivate::validateAndInterpret`, qtbase v6.12.1, read for
/// behaviour alone).
const GROUPED_FROM: f64 = 1000.0;

/// What a [`NumberFieldState`] tells: its number, changed by typing, a step
/// or the wheel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NumberFieldEvent {
    /// The new number.
    Change(f64),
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
/// typed key by key, `1e` is refused), as `QLocale::toDouble` reads one.
/// White space typed at either end is dropped, and the decimal separator
/// typed on the separator steps over it. The group separator
/// ([`group_separator`](Self::group_separator)) is read where the range
/// reaches 1000 from zero. Enter, the loss of the focus and a step put the
/// number's text back for unfinished text (Qt's `CorrectToPreviousValue`).
///
/// A step, of an arrow, of Up or Down or of a notch of the wheel where the
/// theme states `input.wheel_steps` true, moves the number by
/// [`step`](Self::step), no further than the range's end, gives the field
/// the focus and selects the number. A part of a notch steps by none: it
/// puts the number's text back for unfinished text and selects it; the
/// parts add up to a notch. Escape is the window's: the field keeps its
/// text and the focus.
pub struct NumberFieldState {
    input: Entity<InputState>,
    judge: Rc<RefCell<Judge>>,
    value: f64,
    /// The value [`new`](Self::new) was given, which each setting after it
    /// rounds and brings into the range again.
    asked: f64,
    /// The part of a notch the wheel turned since its last whole notch.
    wheel: f32,
    /// Whether the text and the input's range are written again from the
    /// number at the next frame: a setting changed.
    stale: bool,
    _subscriptions: Vec<Subscription>,
}

/// What the input's validator reads: the numbers, and the text the field
/// shows, which an edit starts from.
struct Judge {
    numbers: Numbers,
    shown: String,
}

impl Judge {
    /// Whether the input lets `text` stand after an edit: what is not
    /// refused, with its white space at both ends dropped, or the shown
    /// text with the decimal separator typed beside its own, which the
    /// field then steps over or refuses ([`NumberFieldState::typed`]).
    fn allows(&self, text: &str) -> bool {
        let text = text.trim();
        self.numbers.read(text) != Reading::Refused || self.typed_beside(text)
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
    /// either order.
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
        let asked = value;
        let value = numbers.fitted(asked);
        let shown = numbers.text(value);
        let judge = Rc::new(RefCell::new(Judge {
            numbers,
            shown: shown.clone(),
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
            wheel: 0.0,
            stale: true,
            _subscriptions: subscriptions,
        }
    }

    /// The step, above zero; a field with another takes typed numbers
    /// alone.
    #[must_use]
    pub fn step(self, step: f64) -> Self {
        self.with(|n| n.step = step)
    }

    /// How many digits stand after the separator, as
    /// `QDoubleSpinBox::decimals` says: the number is rounded to them, a
    /// digit typed past them is refused, and typed text is judged as a
    /// `QDoubleSpinBox` judges it.
    #[must_use]
    pub fn decimals(self, decimals: u8) -> Self {
        self.with(|n| n.decimals = Some(decimals.into()))
    }

    /// The character between a number's whole part and its decimals, shown
    /// and read: the application's locale's, such as `,` for Hungarian,
    /// which the theme does not carry (KDE's Qt writes a number in the
    /// widget's `QLocale`). It is no digit and no sign. Unset, `.`. With
    /// another than `.` gpui-base cannot read a decimal number's text, so
    /// the step arrows are not drawn disabled at the range's ends.
    #[must_use]
    pub fn decimal_separator(self, separator: char) -> Self {
        self.with(|n| n.separator = separator)
    }

    /// The character between groups of a number's digits that typed text
    /// may hold, read where the range reaches 1000 from zero, as Qt's spin
    /// boxes read it: the application's locale's, which the theme does not
    /// carry (KDE's Qt reads it from the widget's `QLocale`). It is never
    /// shown, and the same character as the decimal separator is none.
    /// Unset, `,`, the C locale's, as `.` is its decimal one.
    #[must_use]
    pub fn group_separator(self, group: char) -> Self {
        self.with(|n| n.group = group)
    }

    fn with(mut self, set: impl FnOnce(&mut Numbers)) -> Self {
        if let Ok(mut judge) = self.judge.try_borrow_mut() {
            set(&mut judge.numbers);
            self.value = judge.numbers.fitted(self.asked);
        }
        self.stale = true;
        self
    }

    /// The number.
    pub fn value(&self) -> f64 {
        self.value
    }

    /// Sets the number, brought into the range, and shows it.
    pub fn set_value(&mut self, value: f64, window: &mut Window, cx: &mut Context<Self>) {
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

    /// Writes the text and the input's range from the number where a
    /// setting changed since the last frame. The input holds the range and
    /// the step for gpui-base's step arrows and screen readers, which read
    /// the number from its text with `.`: where a decimal number is written
    /// with another separator, it holds no range.
    pub(crate) fn sync(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.stale {
            return;
        }
        self.stale = false;
        let numbers = self.numbers();
        let (low, high) = numbers.ends();
        let readable = numbers.decimals.is_none() || numbers.separator == '.';
        let step = numbers.step;
        self.input.update(cx, |input, cx| {
            input.set_min(readable.then_some(low), window, cx);
            input.set_max(readable.then_some(high), window, cx);
            input.set_step(NumberStep::from(step), window, cx);
        });
        self.set(self.value, false, window, cx);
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
            cx.emit(NumberFieldEvent::Change(value));
        }
        cx.notify();
    }

    /// Puts `text` in the field with the caret at `caret`, or before the
    /// character it falls in.
    fn show(&self, text: &str, caret: usize, window: &mut Window, cx: &mut App) {
        let caret = text.floor_char_boundary(caret);
        let text = text.to_string();
        self.input.update(cx, |input, cx| {
            input.set_value(text, window, cx);
            input.set_selected_range(caret..caret, cx);
        });
    }

    fn on_input(
        &mut self,
        _: &Entity<InputState>,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            InputEvent::Change => self.typed(window, cx),
            InputEvent::PressEnter { .. } => self.set(self.taken(cx), true, window, cx),
            InputEvent::Blur => self.set(self.taken(cx), false, window, cx),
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
                // edit that lengthened the text typed.
                let typed = text.len().saturating_sub(shown.len());
                self.show(&shown, cursor.saturating_sub(typed), window, cx);
            }
            reading => {
                if tidied != text {
                    self.show(&tidied, caret, window, cx);
                }
                if let Ok(mut judge) = self.judge.try_borrow_mut() {
                    judge.shown = tidied;
                }
                if let Reading::Number(number) = reading
                    && number != self.value
                {
                    self.value = number;
                    cx.emit(NumberFieldEvent::Change(number));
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
        let (value, held) = self.read(cx);
        let value = if held {
            self.numbers().moved(value, up, count)
        } else {
            value
        };
        self.input.update(cx, |input, cx| input.focus(window, cx));
        self.set(value, true, window, cx);
    }

    /// Takes the wheel's `event` over the field: its notches step, a part
    /// of one adds up with those before ([`NOTCH_LINES`], [`NOTCH_PIXELS`]);
    /// a notch sideways is none.
    pub(crate) fn wheel(
        &mut self,
        event: &ScrollEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let notches = match event.delta {
            ScrollDelta::Lines(delta) => delta.y / NOTCH_LINES,
            ScrollDelta::Pixels(delta) => f32::from(delta.y) / NOTCH_PIXELS,
            // GPUI Fast's Windows wheel set to a screen at a time sends a
            // notch as one page (gpui-fast-windows `page_wheel.rs`,
            // `scroll_delta`).
            #[cfg(feature = "gpui-fast")]
            ScrollDelta::Pages(delta) => delta.y,
        };
        if notches.is_finite() {
            self.wheel += notches;
        }
        let whole = self.wheel.trunc();
        self.wheel -= whole;
        self.step_by(whole > 0.0, whole.abs() as u32, window, cx);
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

    /// `value` rounded and brought into the range.
    fn fitted(&self, value: f64) -> f64 {
        self.clamped(self.rounded(value))
    }

    /// `value` as the field shows it.
    fn text(&self, value: f64) -> String {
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

    /// Whether the range reaches [`GROUPED_FROM`] from zero.
    fn grouped_range(&self) -> bool {
        let (low, high) = self.ends();
        high >= GROUPED_FROM || low <= -GROUPED_FROM
    }

    /// What `text`, typed, is to the range, as Qt's spin box's validator
    /// judges it.
    fn read(&self, text: &str) -> Reading {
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
        };
        assert!(judge.allows("1..5"));
        assert!(!judge.allows("1..55"));
        assert!(judge.allows(" 5"));
        assert!(judge.allows("5 "));
        let judge = Judge {
            numbers: whole_in(0.0, 10.0),
            shown: "1".into(),
        };
        assert!(!judge.allows("1.."));
    }
}
