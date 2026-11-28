//! A listed element's Widget Info, in the list's form (the header of
//! `docs/showcase-elements.toml`, "The Widget Info format"): the title, a
//! "Theme" row per home with its value and how the toolkit applies it, then
//! "Not themeable" where the toolkit draws what the theme states nothing
//! for; and the text Copy copies. Each showcase draws the panel from it in
//! its own toolkit, in the panel's typography; [`crate::next::info`] makes it
//! from the 0.8.0 resolved theme.

use native_theme::next::Color;

/// One row of the "Theme" section. `C` is the model's colour type:
/// `native_theme::next::Color` in [`crate::next::info`].
#[derive(Clone, Debug, PartialEq)]
pub struct InfoRow<C = Color> {
    /// The home as the list writes it.
    pub leaf: String,
    /// Its value ([`crate::next::values::home_value`]).
    pub value: String,
    /// The value's colour, for the row's swatch, where it is one.
    pub colour: Option<C>,
    /// How this toolkit applies the home: the muted line under the row.
    pub how: String,
}

impl<C> InfoRow<C> {
    /// The row's two lines as the panel shows them and Copy copies them:
    /// `<home> <value>`, then its route indented two spaces.
    #[must_use]
    pub fn lines(&self) -> [String; 2] {
        [
            format!("{} {}", self.leaf, self.value),
            format!("  {}", self.how),
        ]
    }
}

/// A listed element's Widget Info, its colours of type `C` as
/// [`InfoRow`]'s.
#[derive(Clone, Debug, PartialEq)]
pub struct ListedInfo<C = Color> {
    /// The element's name and the state shown
    /// ([`crate::elements::ShowcaseElement::title`]).
    pub title: String,
    /// A row per home of the element, in the list's order.
    pub rows: Vec<InfoRow<C>>,
    /// The "Not themeable" lines, none where the section is not shown.
    pub not_themeable: Vec<String>,
}

impl<C> ListedInfo<C> {
    /// The text Copy copies, the panel's text: the title, a blank line,
    /// `Theme`, then per row `<home> <value>` and under it the route indented
    /// two spaces; then, where there are any, a blank line, `Not themeable`
    /// and its lines.
    #[must_use]
    pub fn copy_text(&self) -> String {
        let mut text = format!("{}\n\nTheme\n", self.title);
        for row in &self.rows {
            for line in row.lines() {
                text.push_str(&line);
                text.push('\n');
            }
        }
        if !self.not_themeable.is_empty() {
            text.push_str("\nNot themeable\n");
            for line in &self.not_themeable {
                text.push_str(line);
                text.push('\n');
            }
        }
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A row of `home`, its value `value` and the route `gpui: <home>`.
    fn row(home: &str, value: &str) -> InfoRow {
        InfoRow {
            leaf: home.to_string(),
            value: value.to_string(),
            colour: None,
            how: format!("gpui: {home}"),
        }
    }

    /// Copy's text: the title, a blank line, `Theme`, each row with its
    /// route indented under it, then `Not themeable` and its lines after a
    /// blank line where there are any.
    #[test]
    fn copy_text_holds_the_panels_lines() {
        let rows = vec![
            row("button.body(NONE).fill", "#336699"),
            row("layout.widget_gap", "not stated"),
        ];
        let info = ListedInfo {
            title: "Button".to_string(),
            rows: rows.clone(),
            not_themeable: vec!["focus ring: upstream's ring".to_string()],
        };
        assert_eq!(
            info.copy_text(),
            "Button\n\nTheme\nbutton.body(NONE).fill #336699\n  gpui: button.body(NONE).fill\n\
             layout.widget_gap not stated\n  gpui: layout.widget_gap\n\nNot themeable\n\
             focus ring: upstream's ring\n"
        );
        assert_eq!(
            info.rows.first().map(InfoRow::lines),
            Some([
                "button.body(NONE).fill #336699".to_string(),
                "  gpui: button.body(NONE).fill".to_string(),
            ]),
            "a row's lines are not the ones Copy copies"
        );
        let bare = ListedInfo {
            title: "Button · Hovered".to_string(),
            rows,
            not_themeable: Vec::new(),
        };
        assert!(bare.copy_text().starts_with("Button · Hovered\n\nTheme\n"));
        assert!(!bare.copy_text().contains("Not themeable"));
        assert!(bare.copy_text().ends_with("  gpui: layout.widget_gap\n"));
    }
}
