//! The numbers a [`NumberField`](super::NumberField) goes through: its
//! range, its step, and how a number is written and read.

use std::fmt::Display;
use std::str::FromStr;

/// A number a [`NumberField`](super::NumberField) takes: Rust's integers
/// and floats.
pub trait FieldNumber: Counted {}

/// What a [`FieldNumber`] counts by; not for other crates to implement.
pub trait Counted: Copy + PartialOrd + Display + FromStr {
    const ZERO: Self;
    const ONE: Self;
    const LEAST: Self;
    const GREATEST: Self;

    fn is_finite(self) -> bool;

    /// `count` steps of `step` up or down from here, no further than the
    /// type goes; steps the type cannot hold together are its greatest.
    fn moved(self, step: Self, up: bool, count: u32) -> Self;
}

macro_rules! integers {
    ($($number:ty)*) => {$(
        impl FieldNumber for $number {}

        impl Counted for $number {
            const ZERO: Self = 0;
            const ONE: Self = 1;
            const LEAST: Self = Self::MIN;
            const GREATEST: Self = Self::MAX;

            fn is_finite(self) -> bool {
                true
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
            const LEAST: Self = Self::MIN;
            const GREATEST: Self = Self::MAX;

            fn is_finite(self) -> bool {
                <$number>::is_finite(self)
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
/// `decimals` digits after the point, as `T` writes itself where `None`.
pub(super) struct Numbers<T> {
    low: T,
    high: T,
    step: T,
    decimals: Option<usize>,
}

impl<T: FieldNumber> Numbers<T> {
    /// The range from one of `ends` to the other, each held to what `T` can
    /// count from and rounded to `decimals`.
    pub(super) fn new(ends: (T, T), step: T, decimals: Option<usize>) -> Self {
        let (a, b) = ends;
        let (low, high) = if b < a { (b, a) } else { (a, b) };
        let mut numbers = Self {
            low: T::LEAST,
            high: T::GREATEST,
            step,
            decimals,
        };
        numbers.low = numbers.clamped(numbers.rounded(low));
        numbers.high = numbers.clamped(numbers.rounded(high));
        numbers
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
        self.written(self.rounded(value))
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

    /// The number `text` writes, rounded; `None` where it writes none.
    pub(super) fn read(&self, text: &str) -> Option<T> {
        let number = text.trim().parse::<T>().ok().filter(|n| n.is_finite())?;
        Some(self.rounded(number))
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
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A step goes no further than the range's end, whatever the type holds.
    #[test]
    fn a_step_ends_at_the_range_and_never_overflows() {
        let all = Numbers::new((i8::MIN, i8::MAX), 100, None);
        assert_eq!(all.moved(100, true, 1), i8::MAX);
        assert_eq!(all.moved(-100, true, 1), 0);
        assert_eq!(all.moved(-100, false, 1), i8::MIN);
        assert_eq!(all.moved(100, false, 1), 0);
        assert_eq!(all.moved(i8::MAX, true, 1), i8::MAX);
        assert_eq!(all.moved(0, true, u32::MAX), i8::MAX);

        let bytes = Numbers::new((0_u8, 200), 3, None);
        assert_eq!(bytes.moved(2, false, 1), 0);
        assert_eq!(bytes.moved(199, true, 1), 200);
        assert_eq!(bytes.moved(10, true, 10), 40);
        assert_eq!(bytes.moved(10, true, u32::MAX), 200);

        let below = Numbers::new((-20, -5), 4, None);
        assert_eq!(below.moved(-7, true, 1), -5);
        assert_eq!(below.moved(-18, false, 1), -20);

        let wide = Numbers::new((f64::NEG_INFINITY, f64::INFINITY), 1.0, None);
        assert_eq!(wide.moved(1.0, true, 1), 2.0);
        assert_eq!(wide.moved(-1.0, false, 1), -2.0);
        assert_eq!(wide.moved(f64::MAX, true, 1), f64::MAX);
        let far = Numbers::new((-1.0, f64::INFINITY), f64::MAX, Some(1));
        assert_eq!(far.moved(1.0, true, 10), f64::MAX);
    }

    /// With decimals a number is the one it is written as; a step down to
    /// zero writes no sign.
    #[test]
    fn decimals_round_the_number_and_its_text() {
        let tenths = Numbers::new((-1.0_f64, 1.0), 0.1, Some(1));
        let mut value = 0.3;
        for want in ["0.2", "0.1", "0.0", "-0.1"] {
            value = tenths.moved(value, false, 1);
            assert_eq!(tenths.text(value), want);
        }
        assert_eq!(tenths.moved(0.0, true, 3), 0.3);
        assert_eq!(tenths.moved(-1.0, true, 10), 0.0);
        assert_eq!(tenths.read("0.26"), Some(0.3));
        assert_eq!(Numbers::new((0, 10), 1, Some(2)).text(7), "7");
        assert_eq!(Numbers::new((0.0, 10.0), 1.0, None).text(7.25), "7.25");
    }

    /// What is no finite number reads as none; a value that is none steps
    /// nowhere, as does a step of nothing.
    #[test]
    fn no_number_reads_as_none_and_steps_nowhere() {
        let numbers = Numbers::new((0.0_f64, 10.0), 1.0, None);
        for text in ["", "-", "1,5", "x", "inf", "NaN", "1e999"] {
            assert_eq!(numbers.read(text), None, "{text}");
        }
        assert_eq!(numbers.read(" 2.5 "), Some(2.5));
        assert!(!numbers.steps(f64::NAN, true) && !numbers.steps(f64::NAN, false));
        for step in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            let none = Numbers::new((0.0, 10.0), step, None);
            assert!(!none.steps(5.0, true), "{step}");
            assert_eq!(none.moved(5.0, true, 1), 5.0);
        }
    }

    /// The ends are taken in either order; a number outside comes to the
    /// nearer one.
    #[test]
    fn the_range_holds_a_number() {
        let numbers = Numbers::new((10, 0), 1, None);
        assert_eq!(numbers.ends(), [0, 10]);
        assert_eq!(numbers.clamped(12), 10);
        assert_eq!(numbers.clamped(-3), 0);
        assert!(numbers.holds(10) && !numbers.holds(11));
        assert_eq!(numbers.moved(40, false, 1), 10);
        assert_eq!(numbers.moved(-40, true, 1), 0);
    }
}
