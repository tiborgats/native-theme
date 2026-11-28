//! A listed element's Widget Info on the 0.8.0 model, a
//! row per home of the element (the list's `homes`), its value read from the
//! 0.8.0 resolved theme ([`crate::next::values::home_value`]) and its swatch
//! in `native_theme::next::Color`. The rows and the Copy text are
//! [`crate::info`]'s types.

use native_theme::next::{Color, ResolvedTheme};

use crate::elements::ShowcaseElement;
use crate::info::{InfoRow, ListedInfo};
use crate::next::values::{StatedFont, home_value};

/// The Widget Info of `element` under the 0.8.0 resolved theme `theme`,
/// whose serialised form is `json` (`next::values::theme_json`): a row per
/// home of the element, `<home> <value>`, every text style's family as
/// `family` labels what the toolkit draws ([`home_value`]), and a home of no
/// known name shown as the error that says so; `route` is the toolkit's
/// "how" line for a home, and `not_themeable` the widget's own lines.
pub fn listed_info(
    element: &ShowcaseElement,
    theme: &ResolvedTheme,
    json: &serde_json::Value,
    family: impl Fn(&str, &StatedFont) -> String,
    route: impl Fn(&str) -> String,
    not_themeable: Vec<String>,
) -> ListedInfo<Color> {
    let rows = element
        .homes
        .iter()
        .map(|home| {
            let (value, colour) = match home_value(home, theme, json, &family) {
                Ok(value) => (value.text, value.colour),
                Err(error) => (format!("error: {error}"), None),
            };
            InfoRow {
                leaf: home.clone(),
                value,
                colour,
                how: route(home),
            }
        })
        .collect();
    ListedInfo {
        title: element.title(),
        rows,
        not_themeable,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::collections::BTreeSet;
    use std::str::FromStr as _;

    use native_theme::next::{Preset, Theme, ThemeContext};

    use crate::next::values::theme_json;

    type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

    /// A lookup that names every family as stated.
    fn as_stated(_: &str, font: &StatedFont) -> String {
        font.family.clone()
    }

    fn element(homes: &[&str], states: &[&str]) -> ShowcaseElement {
        ShowcaseElement {
            id: "basic.buttons.default".into(),
            name: "Button".into(),
            parent: "window".into(),
            homes: homes.iter().map(|home| (*home).to_string()).collect(),
            states: states.iter().map(|state| (*state).to_string()).collect(),
            part: false,
            when: None,
        }
    }

    /// kde-breeze, resolved for the light scheme's default context, and its
    /// JSON.
    fn kde_breeze_light() -> Result<(ResolvedTheme, serde_json::Value)> {
        let theme = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
        let json = theme_json(&theme)?;
        Ok((theme, json))
    }

    /// A row per home in the list's order, its value, swatch and route, a
    /// home of no known name shown as its error; the title with the state;
    /// Copy's text in the list's form.
    #[test]
    fn the_rows_follow_the_lists_homes() -> Result {
        let (theme, json) = kde_breeze_light()?;
        let homes = [
            "button.body(NONE).fill",
            "button.body(NONE).corners",
            "layout.widget_gap",
            "button.no_such_part(NONE).fill",
        ];
        let info = listed_info(
            &element(&homes, &["Normal"]),
            &theme,
            &json,
            as_stated,
            |home| format!("route of {home}"),
            vec!["focus ring: upstream's ring".to_string()],
        );
        assert_eq!(info.title, "Button · Normal");
        let rows: Vec<(&str, &str, &str)> = info
            .rows
            .iter()
            .map(|row| (row.leaf.as_str(), row.value.as_str(), row.how.as_str()))
            .collect();
        let unknown = "error: `button.no_such_part(NONE).fill` is no home of the model";
        assert_eq!(
            rows,
            [
                (
                    "button.body(NONE).fill",
                    "#fcfcfc",
                    "route of button.body(NONE).fill"
                ),
                (
                    "button.body(NONE).corners",
                    "5 px",
                    "route of button.body(NONE).corners"
                ),
                ("layout.widget_gap", "6 px", "route of layout.widget_gap"),
                (
                    "button.no_such_part(NONE).fill",
                    unknown,
                    "route of button.no_such_part(NONE).fill"
                ),
            ]
        );
        let colours: Vec<Option<Color>> = info.rows.iter().map(|row| row.colour).collect();
        assert_eq!(
            colours,
            [Some(Color::from_str("#fcfcfc")?), None, None, None]
        );
        assert_eq!(
            info.copy_text(),
            format!(
                "Button · Normal\n\nTheme\nbutton.body(NONE).fill #fcfcfc\n  route of button.body(NONE).fill\n\
                 button.body(NONE).corners 5 px\n  route of button.body(NONE).corners\n\
                 layout.widget_gap 6 px\n  route of layout.widget_gap\n\
                 button.no_such_part(NONE).fill {unknown}\n  route of button.no_such_part(NONE).fill\n\n\
                 Not themeable\nfocus ring: upstream's ring\n"
            )
        );
        Ok(())
    }

    /// Every home of every element of the list evaluates without error on
    /// each bundled preset and scheme.
    #[test]
    fn every_listed_home_evaluates() -> Result {
        let list = crate::elements::showcase_elements()?;
        let mut errors = BTreeSet::new();
        for &preset in Preset::ALL {
            for context in [ThemeContext::light(), ThemeContext::dark()] {
                let theme = Theme::preset(preset).resolve(&context);
                let json = theme_json(&theme)?;
                for home in list.iter().flat_map(|element| &element.homes) {
                    if let Err(error) = home_value(home, &theme, &json, &as_stated) {
                        errors.insert(format!("{preset:?}: {error}"));
                    }
                }
            }
        }
        assert!(errors.is_empty(), "homes that do not evaluate: {errors:#?}");
        Ok(())
    }

    /// Each of the list's `model_only_homes` is named once and is listed by
    /// an element, so no entry is stale.
    #[test]
    fn the_model_only_homes_are_named_once_and_listed() -> Result {
        let listed: BTreeSet<String> = crate::elements::showcase_elements()?
            .into_iter()
            .flat_map(|element| element.homes)
            .collect();
        let mut seen = BTreeSet::new();
        let mut faults = Vec::new();
        for entry in crate::elements::model_only_homes()? {
            if !seen.insert(entry.home.clone()) {
                faults.push(format!("{}: named twice", entry.home));
            }
            if !listed.contains(&entry.home) {
                faults.push(format!("{}: no element lists it", entry.home));
            }
        }
        assert!(!seen.is_empty(), "the list names no model-only home");
        assert!(faults.is_empty(), "{faults:#?}");
        Ok(())
    }
}
