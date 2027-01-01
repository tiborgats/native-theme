//! The numbers a [`NumberField`](super::NumberField) goes through: its
//! range, its step, and how a number is written and read, typed text
//! judged as Qt's spin boxes judge it: a letter after a number refused
//! ("4x" keeps "4", K336), the group separators (kde-more.md K827, K1082,
//! K1083) and a digit past the decimals (K1078) are measured; the signs, an
//! exponent and an unfinished text were read in Qt's code, not measured
//! (the `(KDE K243)` entry).

use std::fmt::Display;
use std::str::FromStr;

/// A number a [`NumberField`](super::NumberField) takes: Rust's integers
/// and floats.
pub trait FieldNumber: Counted {}

/// What a [`FieldNumber`] counts by; not for other crates to implement.
pub trait Counted: Copy + PartialOrd + Display + FromStr {
    const ZERO: Self;
    const ONE: Self;
    /// WinUI's `LargeChange` where the application sets none (windows.md
    /// E62).
    const TEN: Self;
    const LEAST: Self;
    const GREATEST: Self;
    /// Whether the type holds whole numbers alone, so that no decimal
    /// separator is typed.
    const WHOLE: bool;

    fn is_finite(self) -> bool;

    /// Whether this is [`GROUPED_FROM`] or more, and whether it is
    /// -[`GROUPED_FROM`] or less.
    fn past_grouped(self) -> (bool, bool);

    /// `count` steps of `step` up or down from here, no further than the
    /// type goes; steps the type cannot hold together are its greatest.
    fn moved(self, step: Self, up: bool, count: u32) -> Self;
}

/// How far from zero a range reaches where Qt's spin box reads typed text
/// with group separators in it (kde-more.md K1082).
pub(super) const GROUPED_FROM: i16 = 1000;

macro_rules! integers {
    ($($number:ty)*) => {$(
        impl FieldNumber for $number {}

        impl Counted for $number {
            const ZERO: Self = 0;
            const ONE: Self = 1;
            const TEN: Self = 10;
            const LEAST: Self = Self::MIN;
            const GREATEST: Self = Self::MAX;
            const WHOLE: bool = true;

            fn is_finite(self) -> bool {
                true
            }

            fn past_grouped(self) -> (bool, bool) {
                (
                    Self::try_from(GROUPED_FROM).is_ok_and(|from| self >= from),
                    Self::try_from(-GROUPED_FROM).is_ok_and(|from| self <= from),
                )
            }

            fn moved(self, step: Self, up: bool, count: u32) -> Self {
                let by = Self::try_from(count)
                    .map_or(Self::MAX, |count| step.saturating_mul(count));
                if up {
                    self.saturating_add(by)
                } else {
                    self.saturating_sub(by)
                }
            }
        }
    )*};
}

macro_rules! floats {
    ($($number:ty)*) => {$(
        impl FieldNumber for $number {}

        impl Counted for $number {
            const ZERO: Self = 0.0;
            const ONE: Self = 1.0;
            const TEN: Self = 10.0;
            const LEAST: Self = Self::MIN;
            const GREATEST: Self = Self::MAX;
            const WHOLE: bool = false;

            fn is_finite(self) -> bool {
                <$number>::is_finite(self)
            }

            fn past_grouped(self) -> (bool, bool) {
                let from = <$number>::from(GROUPED_FROM);
                (self >= from, self <= -from)
            }

            fn moved(self, step: Self, up: bool, count: u32) -> Self {
                let by = step * count as Self;
                if up { self + by } else { self - by }
            }
        }
    )*};
}

integers!(i8 i16 i32 i64 i128 isize u8 u16 u32 u64 u128 usize);
floats!(f32 f64);

/// A range of `T` gone through by a step, its numbers written with
/// `decimals` digits after `separator`, as `T` writes itself where `None`,
/// and read with `group` between groups of digits where it has one.
pub(super) struct Numbers<T> {
    low: T,
    high: T,
    step: T,
    decimals: Option<usize>,
    separator: char,
    group: Option<char>,
    /// Whether typed text is judged as Qt's spin box judges it; else as
    /// iced_aw's `NumberInput` does ([`Self::read`]).
    qt: bool,
    /// Whether any text may stand in the field until it is taken, as
    /// WinUI's number box has it ([`Self::read_whenever`]).
    late: bool,
}

/// What typed text is to the range, as Qt's validator judges it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Reading<T> {
    /// A number of the range (Qt's `Acceptable`).
    Number(T),
    /// No number of the range, which further typing can still make one
    /// (`Intermediate`). Judged as iced_aw's: the empty text, or a `-`
    /// alone, which stands for zero.
    Unfinished,
    /// What no further typing makes a number of the range (`Invalid`): the
    /// field keeps the text it had.
    Refused,
}

impl<T: FieldNumber> Numbers<T> {
    /// The range from one of `ends` to the other, each held to what `T` can
    /// count from and rounded to `decimals`, written and read with
    /// `separator` between the whole number and its decimals.
    pub(super) fn new(ends: (T, T), step: T, decimals: Option<usize>, separator: char) -> Self {
        let (a, b) = ends;
        let (low, high) = if b < a { (b, a) } else { (a, b) };
        let mut numbers = Self {
            low: T::LEAST,
            high: T::GREATEST,
            step,
            decimals,
            separator,
            group: None,
            qt: true,
            late: false,
        };
        numbers.low = numbers.clamped(numbers.rounded(low));
        numbers.high = numbers.clamped(numbers.rounded(high));
        numbers
    }

    /// These numbers read with `group` between groups of digits; none
    /// where it is the decimal separator.
    pub(super) fn grouped(mut self, group: char) -> Self {
        self.group = (group != self.separator).then_some(group);
        self
    }

    /// These numbers' typed text judged as Qt's spin box judges it where
    /// `qt`, else as iced_aw's `NumberInput` does.
    pub(super) fn judged_as_qt(mut self, qt: bool) -> Self {
        self.qt = qt;
        self
    }

    /// These numbers' typed text read as WinUI's number box reads it where
    /// `late`, whatever [`Self::judged_as_qt`] says.
    pub(super) fn read_late(mut self, late: bool) -> Self {
        self.late = late;
        self
    }

    /// Whether typed text is judged as Qt's spin box judges it.
    pub(super) fn is_qt(&self) -> bool {
        self.qt
    }

    /// The range's ends, the lower one first.
    pub(super) fn ends(&self) -> [T; 2] {
        [self.low, self.high]
    }

    fn written(&self, value: T) -> String {
        match self.decimals {
            Some(decimals) => format!("{value:.decimals$}"),
            None => value.to_string(),
        }
    }

    /// `value` rounded to the decimals it is written with.
    fn rounded(&self, value: T) -> T {
        if self.decimals.is_none() {
            return value;
        }
        match self.written(value).parse::<T>() {
            // No sign before a zero.
            Ok(rounded) if rounded == T::ZERO => T::ZERO,
            Ok(rounded) => rounded,
            Err(_) => value,
        }
    }

    /// `value` as the field shows it.
    pub(super) fn text(&self, value: T) -> String {
        let written = self.written(self.rounded(value));
        if self.separator == '.' {
            written
        } else {
            written.replace('.', self.separator.encode_utf8(&mut [0; 4]))
        }
    }

    /// `value` brought into the range.
    pub(super) fn clamped(&self, value: T) -> T {
        if value < self.low {
            self.low
        } else if value > self.high {
            self.high
        } else {
            value
        }
    }

    /// `text` as an edit left it with the caret at `caret` (in graphemes, as
    /// iced's `text_input::Value` counts), as the field takes it before
    /// judging it ([`Self::read`]): its white space at both ends dropped, the
    /// caret moved back by what was dropped before it; and in a float, where
    /// the separator was typed just before another (the caret between the
    /// two), the second removed, so typing the separator on the separator
    /// steps over it. The text and the caret, in graphemes. Judged as
    /// iced_aw's, the text and the caret as the edit left them.
    pub(super) fn tidied(&self, text: &str, caret: usize) -> (String, usize) {
        use unicode_segmentation::UnicodeSegmentation as _;
        if !self.qt {
            return (text.to_owned(), caret);
        }
        let all: Vec<&str> = text.graphemes(true).collect();
        let blank = |grapheme: &&&str| grapheme.chars().all(char::is_whitespace);
        let dropped = all.iter().take_while(blank).count();
        let rest = all.get(dropped..).unwrap_or_default();
        let end = rest
            .len()
            .saturating_sub(rest.iter().rev().take_while(blank).count());
        let kept = rest.get(..end).unwrap_or_default();
        let caret = caret.saturating_sub(dropped).min(kept.len());
        let mut d = [0; 4];
        let d: &str = self.separator.encode_utf8(&mut d);
        let typed_on = !T::WHOLE
            && caret
                .checked_sub(1)
                .and_then(|first| kept.get(first..=caret))
                .is_some_and(|pair| pair == [d, d]);
        let kept = kept
            .iter()
            .enumerate()
            .filter(|(at, _)| !(typed_on && *at == caret))
            .map(|(_, grapheme)| *grapheme);
        (kept.collect(), caret)
    }

    /// What `text`, typed, is to the range, as Qt's spin box's validator
    /// judges it: a number of the range, unfinished (further typing can
    /// still make one), or refused. Whole numbers as `QSpinBox`'s, floats as
    /// `QDoubleSpinBox`'s; the group separator is read where the range
    /// reaches [`GROUPED_FROM`] from zero. Where these numbers are not
    /// judged as Qt's ([`Self::judged_as_qt`]), as iced_aw's `NumberInput`
    /// judges an edit ([`Self::read_parsed`]); read late, as WinUI's number
    /// box takes one ([`Self::read_whenever`]).
    pub(super) fn read(&self, text: &str) -> Reading<T> {
        if self.late {
            self.read_whenever(text)
        } else if !self.qt {
            self.read_parsed(text)
        } else if T::WHOLE {
            self.read_whole(text)
        } else {
            self.read_decimal(text)
        }
    }

    /// `text` judged as iced_aw's `NumberInput` judges the text an edit
    /// leaves (iced_aw 0.14.1 `src/widget/number_input.rs`, `update`'s
    /// `check_value`): a number of the range where `T::from_str` reads one;
    /// else the empty text, and `-` where the range holds a number below
    /// zero, taken as zero ([`Reading::Unfinished`]); else refused. The
    /// text is read with the field's separator in the place of `.`, a `.`
    /// in it refused where that is another, and more characters after the
    /// separator than the decimals are refused; the group separator is not
    /// read.
    fn read_parsed(&self, text: &str) -> Reading<T> {
        if text.is_empty() || (text == "-" && self.low < T::ZERO) {
            return Reading::Unfinished;
        }
        let d = self.separator;
        if d != '.' && text.contains('.') {
            return Reading::Refused;
        }
        if let Some((_, after)) = text.split_once(d)
            && self
                .decimals
                .is_some_and(|most| after.chars().count() > most)
        {
            return Reading::Refused;
        }
        let read = if d == '.' {
            text.parse::<T>()
        } else {
            text.replace(d, ".").parse::<T>()
        };
        match read {
            Ok(number) if number.is_finite() && self.holds(number) => {
                // No sign before a zero.
                Reading::Number(if number == T::ZERO { T::ZERO } else { number })
            }
            _ => Reading::Refused,
        }
    }

    /// `text` as WinUI's number box takes it (windows.md E62, E64): a number
    /// where `T::from_str` reads one with the field's separator in the place
    /// of `.`, brought into the range and rounded to the decimals; any other
    /// text is none, and none is refused as it is typed.
    fn read_whenever(&self, text: &str) -> Reading<T> {
        let text = text.trim();
        let d = self.separator;
        if d != '.' && text.contains('.') {
            return Reading::Unfinished;
        }
        match text.replace(d, ".").parse::<T>() {
            Ok(number) if number.is_finite() => {
                let number = self.clamped(self.rounded(self.clamped(number)));
                // No sign before a zero.
                Reading::Number(if number == T::ZERO { T::ZERO } else { number })
            }
            // A whole number the type itself has no room for.
            Err(_) if T::WHOLE && all_digits(text) => Reading::Number(if text.starts_with('-') {
                self.low
            } else {
                self.high
            }),
            _ => Reading::Unfinished,
        }
    }

    /// The number GTK's spin button takes of a `text` that is none as a whole
    /// (gnome-rows.md GN-89.30): the one it begins with, the blanks before it
    /// skipped, else zero, brought into the range. That a float's goes on
    /// over the separator, and ends before an exponent, was not measured.
    pub(super) fn begun(&self, text: &str) -> T {
        let text = text.trim_start();
        let whole = past_digits(text.strip_prefix(['+', '-']).unwrap_or(text));
        let rest = whole
            .strip_prefix(self.separator)
            .filter(|_| !T::WHOLE)
            .map_or(whole, past_digits);
        match self.read_whenever(text.strip_suffix(rest).unwrap_or(text)) {
            Reading::Number(number) => number,
            _ => self.clamped(T::ZERO),
        }
    }

    /// Whether the range reaches [`GROUPED_FROM`] from zero.
    fn grouped_range(&self) -> bool {
        self.high.past_grouped().0 || self.low.past_grouped().1
    }

    fn read_whole(&self, text: &str) -> Reading<T> {
        let open = self.low < self.high;
        let below = self.low < T::ZERO;
        let starts = (text == "-" && below) || (text == "+" && self.high >= T::ZERO);
        if open && (text.is_empty() || starts) {
            return Reading::Unfinished;
        }
        if text.starts_with('-') && !below {
            return Reading::Refused;
        }
        let number = whole::<T>(text).or_else(|| {
            let group = self
                .group
                .filter(|group| self.grouped_range() && text.contains(*group))
                .filter(|group| !doubled(text, *group))?;
            whole::<T>(&without(text, group))
        });
        match number {
            Some(number) => self.ranged(number),
            None => Reading::Refused,
        }
    }

    fn read_decimal(&self, text: &str) -> Reading<T> {
        let open = self.low < self.high;
        let d = self.separator;
        let sign =
            |c: char| (c == '+' && self.high >= T::ZERO) || (c == '-' && self.low <= T::ZERO);
        let chars: Vec<char> = text.chars().collect();
        match chars.as_slice() {
            [] if open => return Reading::Unfinished,
            [] => return Reading::Refused,
            [c] if *c == d || sign(*c) => return Reading::Unfinished,
            [s, c] if sign(*s) && *c == d => return Reading::Unfinished,
            _ => {}
        }
        let group = |c: char| Some(c) == self.group;
        if chars.first().is_some_and(|c| group(*c)) {
            return Reading::Refused;
        }
        let gap = |c: char| c.is_whitespace() || group(c);
        match text.split_once(d) {
            Some((_, after)) => {
                let count = after.chars().count();
                if self.decimals.is_some_and(|most| count > most) || after.chars().any(gap) {
                    return Reading::Refused;
                }
            }
            None => {
                let mut back = chars.iter().rev();
                if let (Some(last), Some(before)) = (back.next(), back.next())
                    && gap(*last)
                    && gap(*before)
                {
                    return Reading::Refused;
                }
            }
        }
        let number = match self.decimal(text) {
            Some(number) => number,
            None => {
                let Some(g) = self.group.filter(|g| text.contains(*g)) else {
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

    /// `text` read as a decimal number, as KDE's spin box reads one (not
    /// measured: the `(KDE K243)` entry, item 1): an
    /// optional `+` or `-`, digits, and the separator with digits
    /// after it, a digit at least; then an exponent where one is written,
    /// `e` or `E`, an optional sign and a digit at least.
    fn decimal(&self, text: &str) -> Option<T> {
        let (negative, rest) = match text.strip_prefix(['+', '-']) {
            Some(rest) => (text.starts_with('-'), rest),
            None => (false, text),
        };
        let (rest, exponent) = match rest.split_once(['e', 'E']) {
            Some((rest, exponent)) => (rest, Some(exponent)),
            None => (rest, None),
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
        let power = exponent.map(|exponent| exponent.strip_prefix(['+', '-']).unwrap_or(exponent));
        if power.is_some_and(|power| power.is_empty() || !digits(power)) {
            return None;
        }
        let mut written = String::with_capacity(text.len());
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
        written.parse::<T>().ok().filter(|n| n.is_finite())
    }

    /// What `number`, read from typed text, is to the range: one of it; or
    /// refused where no further typing brings it in (beyond the end on its
    /// side of zero, or a range of one number); else unfinished.
    fn ranged(&self, number: T) -> Reading<T> {
        // No sign before a zero.
        let number = if number == T::ZERO { T::ZERO } else { number };
        if self.holds(number) {
            Reading::Number(number)
        } else if self.low >= self.high
            || (number >= T::ZERO && number > self.high)
            || (number < T::ZERO && number < self.low)
        {
            Reading::Refused
        } else {
            Reading::Unfinished
        }
    }

    /// Whether `value` lies in the range.
    pub(super) fn holds(&self, value: T) -> bool {
        value >= self.low && value <= self.high
    }

    /// Whether a step from `value`, up or down, changes it.
    pub(super) fn steps(&self, value: T, up: bool) -> bool {
        self.step > T::ZERO
            && self.step.is_finite()
            && if up {
                value < self.high
            } else {
                value > self.low
            }
    }

    /// `value` moved by `count` steps, up or down, no further than the
    /// range's end; `value` where it cannot step there ([`Self::steps`]).
    pub(super) fn moved(&self, value: T, up: bool, count: u32) -> T {
        if !self.steps(value, up) {
            return value;
        }
        let moved = self.clamped(value.moved(self.step, up, count));
        self.clamped(self.rounded(moved))
    }

    /// `value` moved up or down by the number `by`, whatever the step, as
    /// [`Self::moved`] moves it by steps; `value` where `by` is none above
    /// zero.
    pub(super) fn moved_by(&self, value: T, up: bool, by: T) -> T {
        if !self.steps(value, up) || by <= T::ZERO || !by.is_finite() {
            return value;
        }
        let moved = self.clamped(value.moved(by, up, 1));
        self.clamped(self.rounded(moved))
    }
}

/// `text` from its first character that is no digit on.
fn past_digits(text: &str) -> &str {
    text.trim_start_matches(|c: char| c.is_ascii_digit())
}

/// Whether `text` is an optional `+` or `-`, then digits.
fn all_digits(text: &str) -> bool {
    let digits = text.strip_prefix(['+', '-']).unwrap_or(text);
    !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit())
}

/// `text` read as a whole number ([`all_digits`]).
fn whole<T: FieldNumber>(text: &str) -> Option<T> {
    if !all_digits(text) {
        return None;
    }
    text.parse::<T>().ok()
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

    /// A step goes no further than the range's end, whatever the type holds.
    #[test]
    fn a_step_ends_at_the_range_and_never_overflows() {
        let all = Numbers::new((i8::MIN, i8::MAX), 100, None, '.');
        assert_eq!(all.moved(100, true, 1), i8::MAX);
        assert_eq!(all.moved(-100, true, 1), 0);
        assert_eq!(all.moved(-100, false, 1), i8::MIN);
        assert_eq!(all.moved(100, false, 1), 0);
        assert_eq!(all.moved(i8::MAX, true, 1), i8::MAX);
        assert_eq!(all.moved(0, true, u32::MAX), i8::MAX);

        let bytes = Numbers::new((0_u8, 200), 3, None, '.');
        assert_eq!(bytes.moved(2, false, 1), 0);
        assert_eq!(bytes.moved(199, true, 1), 200);
        assert_eq!(bytes.moved(10, true, 10), 40);
        assert_eq!(bytes.moved(10, true, u32::MAX), 200);

        let below = Numbers::new((-20, -5), 4, None, '.');
        assert_eq!(below.moved(-7, true, 1), -5);
        assert_eq!(below.moved(-18, false, 1), -20);

        let wide = Numbers::new((f64::NEG_INFINITY, f64::INFINITY), 1.0, None, '.');
        assert_eq!(wide.moved(1.0, true, 1), 2.0);
        assert_eq!(wide.moved(-1.0, false, 1), -2.0);
        assert_eq!(wide.moved(f64::MAX, true, 1), f64::MAX);
        let far = Numbers::new((-1.0, f64::INFINITY), f64::MAX, Some(1), '.');
        assert_eq!(far.moved(1.0, true, 10), f64::MAX);
    }

    /// E62, E64: read late, a number beyond the range is its end, one with
    /// more decimals is rounded and no other text is refused; the page keys'
    /// ten is a number, not ten steps. Judged as an edit, 250, 2.57 and x
    /// would be refused.
    #[test]
    fn a_text_read_late_is_brought_into_the_range() {
        let tenths = Numbers::new((0.0_f64, 100.0), 0.5, Some(1), ',').read_late(true);
        for (text, want) in [
            ("250", Reading::Number(100.0)),
            ("-3", Reading::Number(0.0)),
            (" 2,57 ", Reading::Number(2.6)),
            ("2.5", Reading::Unfinished),
            ("x", Reading::Unfinished),
            ("", Reading::Unfinished),
            ("inf", Reading::Unfinished),
        ] {
            assert_eq!(tenths.read(text), want, "{text:?}");
        }
        assert_eq!(tenths.moved_by(50.0, true, 10.0), 60.0);
        assert_eq!(tenths.moved_by(5.0, false, 10.0), 0.0);
        for none in [0.0, -10.0, f64::NAN, f64::INFINITY] {
            assert_eq!(tenths.moved_by(50.0, true, none), 50.0, "{none}");
        }
        let bytes = Numbers::new((5_u8, 200), 1, None, '.').read_late(true);
        for (text, want) in [("300", 200), ("-3", 5), ("7", 7)] {
            assert_eq!(bytes.read(text), Reading::Number(want), "{text:?}");
        }
    }

    /// GN-89.30: a text that is no number as a whole is the one it begins
    /// with, else zero, in the range; a float's own separator is read, no
    /// exponent is.
    #[test]
    fn a_text_begins_with_a_number_or_is_zero() {
        let whole = Numbers::new((-50, 1000), 1, None, '.').read_late(true);
        for (text, want) in [
            ("", 0),
            ("x", 0),
            ("x7", 0),
            ("-", 0),
            ("427x", 427),
            ("427x9", 427),
            (" 7x", 7),
            ("-7x", -7),
            ("2.5", 2),
            ("99999999999999999999x", 1000),
        ] {
            assert_eq!(whole.read(text), Reading::Unfinished, "{text:?}");
            assert_eq!(whole.begun(text), want, "{text:?}");
        }
        let tenths = Numbers::new((10.0_f64, 50.0), 0.5, Some(1), ',').read_late(true);
        for (text, want) in [("", 10.0), ("x", 10.0), ("12,5x", 12.5), ("12,5e1x", 12.5)] {
            assert_eq!(tenths.begun(text), want, "{text:?}");
        }
    }

    /// With decimals a number is the one it is written as; a step down to
    /// zero writes no sign.
    #[test]
    fn decimals_round_the_number_and_its_text() {
        let tenths = Numbers::new((-1.0_f64, 1.0), 0.1, Some(1), '.');
        let mut value = 0.3;
        for want in ["0.2", "0.1", "0.0", "-0.1"] {
            value = tenths.moved(value, false, 1);
            assert_eq!(tenths.text(value), want);
        }
        assert_eq!(tenths.moved(0.0, true, 3), 0.3);
        assert_eq!(tenths.moved(-1.0, true, 10), 0.0);
        assert_eq!(tenths.read("0.2"), Reading::Number(0.2));
        assert_eq!(tenths.read("0.26"), Reading::Refused);
        assert_eq!(Numbers::new((0, 10), 1, Some(2), '.').text(7), "7");
        assert_eq!(Numbers::new((0.0, 10.0), 1.0, None, '.').text(7.25), "7.25");
    }

    /// Qt's validator: what no typing makes a number of the range is
    /// refused, what typing still can is unfinished; a value that is none
    /// steps nowhere, as does a step of nothing.
    #[test]
    fn typed_text_is_judged_as_qt_judges_it() {
        let numbers = Numbers::new((0.0_f64, 10.0), 1.0, None, '.');
        for text in [
            "x", "inf", "NaN", "1e5", "1,5", " 2", "2 ", "1 2", "1.2.", "11", "1e999",
        ] {
            assert_eq!(numbers.read(text), Reading::Refused, "{text:?}");
        }
        for (text, number) in [
            ("2.5", 2.5),
            ("10", 10.0),
            ("0", 0.0),
            (".5", 0.5),
            ("3.", 3.0),
            ("+5", 5.0),
            ("-0", 0.0),
        ] {
            assert_eq!(numbers.read(text), Reading::Number(number), "{text:?}");
        }
        for text in ["", ".", "+", "-", "+.", "-."] {
            assert_eq!(numbers.read(text), Reading::Unfinished, "{text:?}");
        }

        let above = Numbers::new((10, 90), 1, None, '.');
        for (text, reading) in [
            ("5", Reading::Unfinished),
            ("50", Reading::Number(50)),
            ("500", Reading::Refused),
            ("-5", Reading::Refused),
            ("5.", Reading::Refused),
            ("99999999999999999999", Reading::Refused),
            ("+", Reading::Unfinished),
            ("-", Reading::Refused),
        ] {
            assert_eq!(above.read(text), reading, "{text:?}");
        }
        let below = Numbers::new((-90, -10), 1, None, '.');
        for (text, reading) in [
            ("-", Reading::Unfinished),
            ("-5", Reading::Unfinished),
            ("-50", Reading::Number(-50)),
            ("-500", Reading::Refused),
            ("5", Reading::Refused),
            ("-0", Reading::Refused),
            ("+", Reading::Refused),
        ] {
            assert_eq!(below.read(text), reading, "{text:?}");
        }
        let one = Numbers::new((4, 4), 1, None, '.');
        for (text, reading) in [
            ("", Reading::Refused),
            ("4", Reading::Number(4)),
            ("3", Reading::Refused),
        ] {
            assert_eq!(one.read(text), reading, "{text:?}");
        }

        assert!(!numbers.steps(f64::NAN, true) && !numbers.steps(f64::NAN, false));
        for step in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            let none = Numbers::new((0.0, 10.0), step, None, '.');
            assert!(!none.steps(5.0, true), "{step}");
            assert_eq!(none.moved(5.0, true, 1), 5.0);
        }
    }

    /// The signs alone: `+` is unfinished where the range has a number at or
    /// above zero and refused where it has none; `-` alone at a least of
    /// exactly zero is refused for whole numbers (`QSpinBox`) and unfinished
    /// for floats (`QDoubleSpinBox`, whose `-` stands where the least is at
    /// most zero).
    #[test]
    fn a_sign_alone_is_judged_by_the_range() {
        assert_eq!(
            Numbers::new((0, 10), 1, None, '.').read("+"),
            Reading::Unfinished
        );
        assert_eq!(
            Numbers::new((-10, -1), 1, None, '.').read("+"),
            Reading::Refused
        );
        let floats = Numbers::new((0.0_f64, 10.0), 1.0, None, '.');
        assert_eq!(floats.read("+"), Reading::Unfinished);
        assert_eq!(
            Numbers::new((-10.0_f64, -1.0), 1.0, None, '.').read("+"),
            Reading::Refused
        );
        assert_eq!(
            Numbers::new((0, 10), 1, None, '.').read("-"),
            Reading::Refused
        );
        assert_eq!(floats.read("-"), Reading::Unfinished);
        assert_eq!(
            Numbers::new((1.0_f64, 10.0), 1.0, None, '.').read("-"),
            Reading::Refused
        );
    }

    /// White space typed at either end is dropped from the text itself, the
    /// caret moving back by what was dropped before it; typing the decimal
    /// separator on the separator steps over it, in a float alone.
    #[test]
    fn white_space_is_dropped_and_the_separator_typed_on_itself_steps_over() {
        let floats = Numbers::new((0.0_f64, 10.0), 1.0, Some(2), '.');
        assert_eq!(floats.tidied(" 5", 1), ("5".to_owned(), 0));
        assert_eq!(floats.tidied("5 ", 2), ("5".to_owned(), 1));
        assert_eq!(floats.tidied("  5 ", 2), ("5".to_owned(), 0));
        assert_eq!(floats.read(&floats.tidied(" 5", 1).0), Reading::Number(5.0));
        let whole = Numbers::new((0, 10), 1, None, '.');
        assert_eq!(whole.tidied("5 ", 2), ("5".to_owned(), 1));
        // "1.5" with the caret after the point, a point typed: "1..5".
        assert_eq!(floats.tidied("1..5", 2), ("1.5".to_owned(), 2));
        assert_eq!(floats.tidied("1..5", 3), ("1..5".to_owned(), 3));
        let comma = Numbers::new((0.0_f64, 10.0), 1.0, Some(2), ',');
        assert_eq!(comma.tidied("1,,5", 2), ("1,5".to_owned(), 2));
        assert_eq!(whole.tidied("1..5", 2), ("1..5".to_owned(), 2));
    }

    /// A float reads an exponent, as `decimal` states (not measured: the
    /// `(KDE K243)` entry, item 1): a
    /// pasted `1e2` in a range holding 100 is 100, `1E+2` and `+1e2` too;
    /// typed key by key it is refused at `1e`, which no rule keeps
    /// unfinished, as are `1e+` and `e2`, and so is a number beyond the
    /// range (`1e5`). Every character after the decimal separator counts
    /// against the decimals: `1.5e2` (three) is refused with one or two, 150
    /// with three; `1.e2` (two) is refused with one, 100 with two;
    /// `2.5e-1` (four) is 0.25 with four. Whole numbers read none.
    #[test]
    fn a_float_reads_an_exponent() {
        let numbers = Numbers::new((0.0_f64, 1000.0), 1.0, Some(1), '.');
        for (text, number) in [("1e2", 100.0), ("1E+2", 100.0), ("+1e2", 100.0)] {
            assert_eq!(numbers.read(text), Reading::Number(number), "{text:?}");
        }
        for text in ["1e", "1e+", "e2", "1e2.5", "1e2e1", "1.5e2", "1e5", "1.e2"] {
            assert_eq!(numbers.read(text), Reading::Refused, "{text:?}");
        }
        let two = Numbers::new((0.0_f64, 1000.0), 1.0, Some(2), '.');
        assert_eq!(two.read("1.5e2"), Reading::Refused);
        assert_eq!(two.read("1.e2"), Reading::Number(100.0));
        let three = Numbers::new((0.0_f64, 1000.0), 1.0, Some(3), '.');
        assert_eq!(three.read("1.5e2"), Reading::Number(150.0));
        let four = Numbers::new((0.0_f64, 1000.0), 1.0, Some(4), '.');
        assert_eq!(four.read("2.5e-1"), Reading::Number(0.25));
        let whole = Numbers::new((0, 1000), 1, None, '.');
        assert_eq!(whole.read("1e2"), Reading::Refused);
    }

    /// The caret counts graphemes, as iced's text input does: "e" with a
    /// combining acute accent is one, so after " é5 " with the caret at its
    /// end (4) it stands after "é5" (2), and a separator typed on itself
    /// after "é" steps over it at grapheme 2.
    #[test]
    fn the_caret_counts_graphemes() {
        let floats = Numbers::new((0.0_f64, 10.0), 1.0, Some(2), '.');
        assert_eq!(floats.tidied(" e\u{301}5 ", 4), ("e\u{301}5".to_owned(), 2));
        assert_eq!(
            floats.tidied("e\u{301}..5", 2),
            ("e\u{301}.5".to_owned(), 2)
        );
    }

    /// The group separator is read where the range reaches 1000 from zero
    /// and refused where it does not, twice in a row, at a float's start,
    /// after its decimal separator and doubled at its end; a digit past the
    /// decimals is refused; a group separator that is the decimal one is
    /// none.
    #[test]
    fn group_separators_are_read_as_qt_reads_them() {
        let wide = Numbers::new((0, 5000), 1, None, '.').grouped(',');
        assert_eq!(wide.read("1,000"), Reading::Number(1000));
        assert_eq!(wide.read("1,,000"), Reading::Refused);
        let low = Numbers::new((-5000, 0), 1, None, '.').grouped(',');
        assert_eq!(low.read("-1,000"), Reading::Number(-1000));
        let narrow = Numbers::new((0, 999), 1, None, '.').grouped(',');
        assert_eq!(narrow.read("1,000"), Reading::Refused);
        assert_eq!(narrow.read("1,0"), Reading::Refused);

        let floats = Numbers::new((0.0_f64, 5000.0), 1.0, Some(1), '.').grouped(',');
        assert_eq!(floats.read("1,000"), Reading::Number(1000.0));
        assert_eq!(floats.read("1,000.5"), Reading::Number(1000.5));
        for text in ["1,,000", ",5", "1.5,0", "1.5 ", "12,,", "1 ,", "0.25"] {
            assert_eq!(floats.read(text), Reading::Refused, "{text:?}");
        }
        let small = Numbers::new((0.0_f64, 999.0), 1.0, Some(1), '.').grouped(',');
        assert_eq!(small.read("1,000"), Reading::Refused);
        assert_eq!(small.read("1,5"), Reading::Refused);

        let same = Numbers::new((0.0_f64, 5000.0), 1.0, Some(2), ',').grouped(',');
        assert_eq!(same.read("1,5"), Reading::Number(1.5));
        assert_eq!(same.read("1,,5"), Reading::Refused);
    }

    /// A number short of the range's least on its side of zero is
    /// unfinished, one beyond its greatest refused.
    #[test]
    fn a_number_short_of_the_range_is_unfinished() {
        let numbers = Numbers::new((10, 100), 1, None, '.');
        assert_eq!(numbers.read("5"), Reading::Unfinished);
        assert_eq!(numbers.read("500"), Reading::Refused);
        let floats = Numbers::new((10.0_f64, 100.0), 1.0, Some(1), '.');
        assert_eq!(floats.read("5"), Reading::Unfinished);
        assert_eq!(floats.read("500"), Reading::Refused);
    }

    /// A separator of the application's is written and read in place of the
    /// point, which is then refused.
    #[test]
    fn the_separator_is_the_one_given() {
        let comma = Numbers::new((-1.0_f64, 1.0), 0.1, Some(2), ',');
        assert_eq!(comma.text(0.3), "0,30");
        assert_eq!(comma.text(-0.25), "-0,25");
        assert_eq!(comma.read("0,25"), Reading::Number(0.25));
        assert_eq!(comma.read(","), Reading::Unfinished);
        assert_eq!(comma.read("0.25"), Reading::Refused);
        assert_eq!(comma.read("0,255"), Reading::Refused);
        let whole = Numbers::new((0, 10), 1, None, ',');
        assert_eq!(whole.read("5,"), Reading::Refused);
        assert_eq!(whole.text(5), "5");
    }

    /// The ends are taken in either order; a number outside comes to the
    /// nearer one.
    #[test]
    fn the_range_holds_a_number() {
        let numbers = Numbers::new((10, 0), 1, None, '.');
        assert_eq!(numbers.ends(), [0, 10]);
        assert_eq!(numbers.clamped(12), 10);
        assert_eq!(numbers.clamped(-3), 0);
        assert!(numbers.holds(10) && !numbers.holds(11));
        assert_eq!(numbers.moved(40, false, 1), 10);
        assert_eq!(numbers.moved(-40, true, 1), 0);
    }
}
