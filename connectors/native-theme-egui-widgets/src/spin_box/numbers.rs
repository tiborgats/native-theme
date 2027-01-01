//! What typed text is to a [`SpinBox`](super::SpinBox)'s range, as Qt's spin boxes judge it
//! (`QSpinBoxPrivate::validateAndInterpret`, `QDoubleSpinBoxPrivate::validateAndInterpret` and
//! `QAbstractSpinBoxPrivate::stripped`, qtbase v6.12.1, read for behaviour alone by the plan's
//! clean-room description; no code is taken from them).

/// How far from zero a range reaches where Qt's spin box reads typed text with group separators
/// in it.
const GROUPED_FROM: f64 = 1000.0;

/// What typed text is to the range.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Reading {
    /// A number of the range (Qt's `Acceptable`).
    Number(f64),
    /// No number of the range, which further typing can still make one (`Intermediate`): the
    /// field shows it and keeps its number.
    Unfinished,
    /// What no further typing makes a number of the range (`Invalid`): the field keeps the text
    /// and the caret it had.
    Refused,
}

/// The range of a field and how its text is read: whole numbers as `QSpinBox` reads them where
/// `decimals` is `None`, else as `QDoubleSpinBox` reads a number of that many decimals;
/// `separator` between the whole part and the decimals, `group` between groups of digits.
#[derive(Clone, Copy, Debug)]
pub(super) struct Numbers {
    pub(super) low: f64,
    pub(super) high: f64,
    pub(super) decimals: Option<usize>,
    pub(super) separator: char,
    pub(super) group: Option<char>,
}

impl Numbers {
    /// `text` as an edit left it with the caret at `caret` (in characters), as the field takes it
    /// before judging it ([`Self::read`]): its white space at both ends dropped, the caret moved
    /// back by what was dropped before it; and with decimals, where the separator was typed just
    /// before another (the caret between the two), the second removed, so that typing the
    /// separator on the separator steps over it. The text and the caret.
    pub(super) fn tidied(&self, text: &str, caret: usize) -> (String, usize) {
        let dropped = text.chars().take_while(|c| c.is_whitespace()).count();
        let chars: Vec<char> = text.trim().chars().collect();
        let caret = caret.saturating_sub(dropped).min(chars.len());
        let d = self.separator;
        let typed_on = self.decimals.is_some()
            && caret
                .checked_sub(1)
                .and_then(|first| chars.get(first..=caret))
                .is_some_and(|pair| pair == [d, d]);
        let kept = chars
            .into_iter()
            .enumerate()
            .filter(|(at, _)| !(typed_on && *at == caret))
            .map(|(_, c)| c);
        (kept.collect(), caret)
    }

    /// What `text` is to the range: a number of it, unfinished, or refused.
    pub(super) fn read(&self, text: &str) -> Reading {
        match self.decimals {
            None => self.read_whole(text),
            Some(decimals) => self.read_decimal(text, decimals),
        }
    }

    /// Whether the range reaches [`GROUPED_FROM`] from zero.
    fn grouped_range(&self) -> bool {
        self.high >= GROUPED_FROM || self.low <= -GROUPED_FROM
    }

    /// `text` without the group separators that stand between two digits before its decimal
    /// separator and its exponent, where the range reaches [`GROUPED_FROM`] from zero.
    pub(super) fn ungrouped(&self, text: &str) -> String {
        let Some(group) = self.group.filter(|_| self.grouped_range()) else {
            return text.to_owned();
        };
        let digit = |c: Option<char>| c.is_some_and(|c| c.is_ascii_digit());
        let mut read = String::with_capacity(text.len());
        let mut whole = true;
        let mut chars = text.chars().peekable();
        while let Some(c) = chars.next() {
            let between = digit(read.chars().next_back()) && digit(chars.peek().copied());
            if whole && c == group && between {
                continue;
            }
            whole &= c != self.separator && !matches!(c, 'e' | 'E');
            read.push(c);
        }
        read
    }

    fn read_whole(&self, text: &str) -> Reading {
        let open = self.low != self.high;
        let below = self.low < 0.0;
        let starts = (text == "-" && below) || (text == "+" && self.high >= 0.0);
        if open && (text.is_empty() || starts) {
            return Reading::Unfinished;
        }
        if text.starts_with('-') && !below {
            return Reading::Refused;
        }
        let number = whole(text).or_else(|| {
            let group = self
                .group
                .filter(|group| self.grouped_range() && text.contains(*group))
                .filter(|group| !doubled(text, *group))?;
            whole(&without(text, group))
        });
        match number {
            Some(number) => self.ranged(number),
            None => Reading::Refused,
        }
    }

    fn read_decimal(&self, text: &str, decimals: usize) -> Reading {
        let open = self.low != self.high;
        let d = self.separator;
        let sign = |c: char| (c == '+' && self.high >= 0.0) || (c == '-' && self.low <= 0.0);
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
                // every character after the separator counts, an exponent's too
                if after.chars().count() > decimals || after.chars().any(gap) {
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

    /// `text` read as a decimal number: an optional `+` or `-`, digits, and the separator with
    /// digits after it, a digit at least; then an exponent where one is written, `e` or `E`, an
    /// optional `+` or `-` and digits, as the clean-room description reads `1.234e1` as 12.34.
    fn decimal(&self, text: &str) -> Option<f64> {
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
        let power = match exponent {
            Some(exponent) => {
                let power = exponent.strip_prefix(['+', '-']).unwrap_or(exponent);
                if power.is_empty() || !digits(power) {
                    return None;
                }
                Some((exponent.starts_with('-'), power))
            }
            None => None,
        };
        let mut written = String::with_capacity(text.len());
        if negative {
            written.push('-');
        }
        written.push_str(whole);
        if part.is_some() {
            written.push('.');
            written.push_str(fraction);
        }
        if let Some((negative, power)) = power {
            written.push('e');
            if negative {
                written.push('-');
            }
            written.push_str(power);
        }
        written.parse::<f64>().ok().filter(|n| n.is_finite())
    }

    /// What `number`, read from typed text, is to the range: one of it; or refused where no
    /// further typing brings it in (beyond the end on its side of zero, or a range of one
    /// number); else unfinished.
    fn ranged(&self, number: f64) -> Reading {
        // no sign before a zero
        let number = if number == 0.0 { 0.0 } else { number };
        if number >= self.low && number <= self.high {
            Reading::Number(number)
        } else if self.low == self.high
            || (number >= 0.0 && number > self.high)
            || (number < 0.0 && number < self.low)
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

    fn numbers(low: f64, high: f64, decimals: Option<usize>) -> Numbers {
        Numbers {
            low,
            high,
            decimals,
            separator: '.',
            group: Some(','),
        }
    }

    /// A group separator is left out between two digits of the whole part alone. Were every one
    /// left out, "1.5,2" would begin with 1.52, and "1,x" would end in a number.
    #[test]
    fn group_separators_are_left_out_between_digits() {
        let wide = numbers(0.0, 1_000_000.0, Some(2));
        for (text, want) in [
            ("1,234", "1234"),
            (" -1,234,567.5 mm", " -1234567.5 mm"),
            ("1,23", "123"),
            ("1,x", "1,x"),
            ("1,,234", "1,,234"),
            (",234", ",234"),
            ("1.5,2", "1.5,2"),
            ("1e2,5", "1e2,5"),
        ] {
            assert_eq!(wide.ungrouped(text), want, "{text:?}");
        }
        assert_eq!(numbers(0.0, 999.0, None).ungrouped("1,234"), "1,234");
    }

    /// The signs alone, judged by the range: `-` alone at a least of exactly zero is refused
    /// for whole numbers and unfinished for decimals.
    #[test]
    fn a_sign_alone_is_judged_by_the_range() {
        assert_eq!(numbers(0.0, 10.0, None).read("+"), Reading::Unfinished);
        assert_eq!(numbers(-10.0, -1.0, None).read("+"), Reading::Refused);
        assert_eq!(numbers(0.0, 10.0, Some(1)).read("+"), Reading::Unfinished);
        assert_eq!(numbers(-10.0, -1.0, Some(1)).read("+"), Reading::Refused);
        assert_eq!(numbers(0.0, 10.0, None).read("-"), Reading::Refused);
        assert_eq!(numbers(0.0, 10.0, Some(1)).read("-"), Reading::Unfinished);
        assert_eq!(numbers(1.0, 10.0, Some(1)).read("-"), Reading::Refused);
        assert_eq!(numbers(4.0, 4.0, None).read(""), Reading::Refused);
        assert_eq!(numbers(4.0, 4.0, Some(1)).read(""), Reading::Refused);
    }

    /// A decimal is read with an exponent too, every character of which after the separator
    /// counts against the decimals; a whole number is not.
    #[test]
    fn a_decimal_is_read_with_an_exponent() {
        let floats = numbers(0.0, 1000.0, Some(2));
        assert_eq!(floats.read("1e2"), Reading::Number(100.0));
        assert_eq!(floats.read("1E+2"), Reading::Number(100.0));
        assert_eq!(floats.read("25e-1"), Reading::Number(2.5));
        assert_eq!(floats.read("1e"), Reading::Refused);
        assert_eq!(floats.read("1e+"), Reading::Refused);
        assert_eq!(floats.read("e2"), Reading::Refused);
        assert_eq!(floats.read("1e2e1"), Reading::Refused);
        assert_eq!(floats.read("1e9"), Reading::Refused);
        assert_eq!(floats.read("1.5e1"), Reading::Refused);
        assert_eq!(
            numbers(0.0, 1000.0, Some(3)).read("1.5e1"),
            Reading::Number(15.0)
        );
        assert_eq!(numbers(0.0, 1000.0, None).read("1e2"), Reading::Refused);
    }

    /// White space at either end is dropped with the caret; the separator typed on the
    /// separator steps over it, with decimals alone.
    #[test]
    fn white_space_is_dropped_and_the_separator_steps_over() {
        let floats = numbers(0.0, 10.0, Some(2));
        assert_eq!(floats.tidied(" 5", 1), ("5".to_owned(), 0));
        assert_eq!(floats.tidied("5 ", 2), ("5".to_owned(), 1));
        assert_eq!(floats.tidied("  5 ", 2), ("5".to_owned(), 0));
        assert_eq!(floats.tidied("1..5", 2), ("1.5".to_owned(), 2));
        assert_eq!(floats.tidied("1..5", 3), ("1..5".to_owned(), 3));
        assert_eq!(
            numbers(0.0, 10.0, None).tidied("1..5", 2),
            ("1..5".to_owned(), 2)
        );
    }
}
