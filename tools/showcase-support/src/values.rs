//! The pieces of a Widget Info value that read no model: the text shown for
//! what the theme leaves unstated ([`NOT_STATED`]), a value with its swatch
//! ([`LeafValue`]) and a number of the theme's JSON as printed. A home's
//! value, in the text the three showcases agreed (the list's header, "The
//! Widget Info format"), is [`crate::next::values::home_value`]'s.

use native_theme::next::Color;

/// What Widget Info shows for a value the theme leaves unstated.
pub const NOT_STATED: &str = "not stated";

/// A leaf's value: its text, and its colour where it is one, which the
/// showcase draws as the row's swatch in its own colour type. `C` is the
/// model's colour type: `native_theme::next::Color` in
/// [`crate::next::values`].
#[derive(Clone, Debug, PartialEq)]
pub struct LeafValue<C = Color> {
    /// The value's text.
    pub text: String,
    /// The colour, where the value is one.
    pub colour: Option<C>,
}

impl<C> LeafValue<C> {
    pub(crate) fn text(text: String) -> Self {
        Self { text, colour: None }
    }
}

/// A number of the theme's JSON, printed: an unsigned integer as itself (a
/// `u32` above 2^24 would print rounded as an `f32`), any other number as the
/// f32 the theme holds.
pub(crate) fn number(value: Option<&serde_json::Value>) -> String {
    let Some(value) = value else {
        return NOT_STATED.to_string();
    };
    match value.as_u64() {
        Some(whole) => whole.to_string(),
        None => value
            .as_f64()
            .map_or_else(|| NOT_STATED.to_string(), |v| format!("{}", v as f32)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A `u32` prints whole: the largest caret time-out reads as itself, not
    /// as the `f32` it would round to; any other number as the `f32` it is,
    /// and a missing one or one that is no number as not stated.
    #[test]
    fn a_number_prints_as_the_theme_holds_it() {
        let whole = serde_json::json!(4294967295_u32);
        assert_eq!(number(Some(&whole)), "4294967295");
        let fraction = serde_json::json!(1.5);
        assert_eq!(number(Some(&fraction)), "1.5");
        let text = serde_json::json!("12");
        assert_eq!(number(Some(&text)), NOT_STATED);
        assert_eq!(number(None), NOT_STATED);
    }
}
