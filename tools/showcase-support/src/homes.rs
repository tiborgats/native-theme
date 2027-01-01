//! The homes a theme states, walked from its serialised form
//! ([`crate::values::theme_json`]), by the names [`crate::values`] reads them
//! by: a ruled part's property under its query (`button.body(HOVER).fill`), a
//! static part's, a global's or a metric's by its path (`tooltip.panel.fill`,
//! `layout.widget_gap`), and a stroke, a side and a size each apart
//! (`.stroke.width`, `.padding.top`, `.min_size[0]`). And how a list names
//! many of them at once ([`names`]).

use std::collections::BTreeSet;

use serde_json::{Map, Value};

/// The tables of the serialised form that hold no home: the context the theme
/// was resolved for, and the application's own values.
const NO_HOMES: [&str; 3] = ["context", "custom_colors", "custom_metrics"];

/// The theme's own names, no value of its look.
const NAMES: [&str; 2] = ["name", "preset"];

/// The parts of the window's chrome a getter gives, whose homes are written
/// with the query `normal` (`values::home_value`).
const WINDOW_GETTERS: [&str; 4] = ["frame", "title_bar", "title", "tools_area"];

/// Every home `theme`, a resolved theme's serialised form, states.
///
/// A ruled part's property is a home per query that states it: the base's
/// `NONE`, and each rule's states and matchers as the rule spells them
/// ([`canonical`] makes two spellings of one home equal). A query a theme
/// states nothing for of its own is none, though it is answered.
#[must_use]
pub fn stated_homes(theme: &Value) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    for (table, fields) in theme.as_object().into_iter().flatten() {
        if NO_HOMES.contains(&table.as_str()) || NAMES.contains(&table.as_str()) {
            continue;
        }
        let Some(fields) = fields.as_object() else {
            if states(fields) {
                found.insert(table.clone());
            }
            continue;
        };
        for (name, value) in fields {
            match value.as_object() {
                Some(part) if part.contains_key("base") => {
                    add_ruled(&mut found, table, name, part);
                }
                Some(part) => {
                    let query = if table == "window" && WINDOW_GETTERS.contains(&name.as_str()) {
                        "(normal)"
                    } else {
                        ""
                    };
                    add(&mut found, &format!("{table}.{name}{query}"), part);
                }
                None if states(value) => {
                    found.insert(format!("{table}.{name}"));
                }
                None => {}
            }
        }
    }
    found
}

/// Whether `value` states anything: no null, no size of `"none"` and no empty
/// list.
fn states(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Array(items) => !items.is_empty(),
        _ => true,
    }
}

/// The homes of the ruled part `table.name`: its base's and its rules'.
fn add_ruled(found: &mut BTreeSet<String>, table: &str, name: &str, part: &Map<String, Value>) {
    if let Some(base) = part.get("base").and_then(Value::as_object) {
        add(found, &format!("{table}.{name}(NONE)"), base);
    }
    let rules = part.get("rules").and_then(Value::as_array);
    for rule in rules.into_iter().flatten().filter_map(Value::as_object) {
        if let Some(properties) = rule.get(name).and_then(Value::as_object) {
            let query = query_of(rule, name);
            add(found, &format!("{table}.{name}({query})"), properties);
        }
    }
}

/// The homes of `properties` at `place`.
fn add(found: &mut BTreeSet<String>, place: &str, properties: &Map<String, Value>) {
    for (property, value) in properties {
        match (property.as_str(), value) {
            (_, value) if !states(value) => {}
            ("stroke", _) => {
                found.insert(format!("{place}.stroke.width"));
                found.insert(format!("{place}.stroke.color"));
            }
            ("padding" | "margin", Value::Object(sides)) => {
                for (side, _) in sides.iter().filter(|(_, length)| states(length)) {
                    found.insert(format!("{place}.{property}.{side}"));
                }
            }
            ("min_size" | "max_size", Value::Array(lengths)) => {
                let stated = |length: &Value| states(length) && length.as_str() != Some("none");
                for (axis, _) in lengths.iter().enumerate().filter(|(_, l)| stated(l)) {
                    found.insert(format!("{place}.{property}[{axis}]"));
                }
            }
            _ => {
                found.insert(format!("{place}.{property}"));
            }
        }
    }
}

/// The query `rule` of the part `name` answers, as a home writes it: its
/// states in capitals, `NONE` for none, then its matchers, a name's value in
/// the model's spelling (`variant=InsetGrouped`). The states it forbids are no
/// part of it.
fn query_of(rule: &Map<String, Value>, name: &str) -> String {
    let required = rule.get("states").and_then(Value::as_array);
    let required: Vec<String> = required
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_uppercase)
        .collect();
    let mut query = if required.is_empty() {
        "NONE".to_owned()
    } else {
        required.join("|")
    };
    for (axis, value) in rule {
        if ["states", "not_states", name].contains(&axis.as_str()) {
            continue;
        }
        let value = value
            .as_str()
            .map_or_else(|| value.to_string(), capitalised);
        let separator = if query.contains(';') { ", " } else { "; " };
        query.push_str(&format!("{separator}{axis}={value}"));
    }
    query
}

/// A name of the serialised form as the model spells it (`inset_grouped`,
/// `InsetGrouped`).
fn capitalised(name: &str) -> String {
    name.split('_')
        .flat_map(|word| {
            let mut letters = word.chars();
            letters
                .next()
                .into_iter()
                .flat_map(char::to_uppercase)
                .chain(letters)
        })
        .collect()
}

/// `home` with the states and the matchers of its query in one order, so that
/// two spellings of one home are equal (`tab.tab(SELECTED|HOVER).fill`,
/// `tab.tab(HOVER|SELECTED).fill`); any other home as it is.
#[must_use]
pub fn canonical(home: &str) -> String {
    let Some((part, rest)) = home.split_once('(') else {
        return home.to_owned();
    };
    let Some((query, property)) = rest.split_once(')') else {
        return home.to_owned();
    };
    let (states, matchers) = match query.split_once("; ") {
        Some((states, matchers)) => (states, Some(matchers)),
        None => (query, None),
    };
    let sorted = |text: &str, separator: &str| {
        let mut pieces: Vec<&str> = text.split(separator).collect();
        pieces.sort_unstable();
        pieces.join(separator)
    };
    let matchers = matchers.map_or_else(String::new, |m| format!("; {}", sorted(m, ", ")));
    format!("{part}({}{matchers}){property}", sorted(states, "|"))
}

/// Whether `pattern` names `home`: it is the home, each `*` in it standing for
/// any text, none too (`badge.*`, `*.defined_size`,
/// `radio.indicator(*).focus`).
#[must_use]
pub fn names(pattern: &str, home: &str) -> bool {
    let Some((head, rest)) = pattern.split_once('*') else {
        return pattern == home;
    };
    let Some(mut left) = home.strip_prefix(head) else {
        return false;
    };
    let mut pieces: Vec<&str> = rest.split('*').collect();
    let tail = pieces.pop().unwrap_or_default();
    for piece in pieces {
        match left.split_once(piece) {
            Some((_, after)) => left = after,
            None => return false,
        }
    }
    left.ends_with(tail)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// Each form of a stated value is a home by the name `home_value` reads
    /// it by, and what states nothing is none: without the walk's handling of
    /// a form its home would be missing here, or stand under another name.
    #[test]
    fn each_form_of_a_stated_value_is_a_home() {
        let theme = json!({
            "name": "A theme",
            "preset": null,
            "context": { "scheme": "light" },
            "custom_colors": { "brand": "#112233" },
            "elevations": [],
            "layout": { "widget_gap": 6.0, "raster_rule": null },
            "window": {
                "frame": { "fill": "#ffffff" },
                "frame_maximized": { "fill": "#ffffff" },
            },
            "tooltip": {
                "panel": {
                    "stroke": { "width": 1.0, "color": "#000000" },
                    "padding": { "top": 2.0, "left": 4.0 },
                    "max_size": [300.0, "none"],
                },
            },
            "list": {
                "row": {
                    "base": { "fill": "#ffffff" },
                    "rules": [
                        {
                            "states": ["hover", "selected"],
                            "not_states": ["disabled"],
                            "variant": "inset_grouped",
                            "alternate": true,
                            "row": { "corners": 3.0 },
                        },
                        { "variant": "table", "row": { "min_size": ["none", 24.0] } },
                    ],
                },
            },
        });
        let want = [
            "layout.widget_gap",
            "list.row(HOVER|SELECTED; alternate=true, variant=InsetGrouped).corners",
            "list.row(NONE).fill",
            "list.row(NONE; variant=Table).min_size[1]",
            "tooltip.panel.max_size[0]",
            "tooltip.panel.padding.left",
            "tooltip.panel.padding.top",
            "tooltip.panel.stroke.color",
            "tooltip.panel.stroke.width",
            "window.frame(normal).fill",
            "window.frame_maximized.fill",
        ];
        let found: BTreeSet<String> = stated_homes(&theme).iter().map(|h| canonical(h)).collect();
        assert_eq!(found, BTreeSet::from(want.map(str::to_owned)));
    }

    /// Two spellings of one query are one home, whose other parts stay:
    /// without the order the row `tab.tab(SELECTED|HOVER)` would not hold the
    /// home a rule spells `HOVER|SELECTED`.
    #[test]
    fn two_spellings_of_one_query_are_one_home() {
        assert_eq!(
            canonical("tab.tab(SELECTED|HOVER; position=Last, variant=Document).stroke.width"),
            canonical("tab.tab(HOVER|SELECTED; variant=Document, position=Last).stroke.width")
        );
        assert_ne!(
            canonical("tab.tab(SELECTED).fill"),
            canonical("tab.tab(HOVER).fill")
        );
        assert_eq!(canonical("layout.widget_gap"), "layout.widget_gap");
        assert_eq!(
            canonical("list.row(NONE; alternate=true).fill"),
            "list.row(NONE; alternate=true).fill"
        );
    }

    /// A pattern names the homes its text and its `*`s cover, from the first
    /// letter to the last, and no other: without the check of an end
    /// `card.container(*).fill` would name `card.container(NONE).fill_x`.
    #[test]
    fn a_pattern_names_the_homes_it_covers() {
        for (pattern, home) in [
            ("elevations", "elevations"),
            ("badge.*", "badge.label(NONE).color"),
            ("*.origin", "calendar.origin"),
            ("radio.indicator(*).focus", "radio.indicator(FOCUSED).focus"),
            ("*.max_size[*]", "switch.thumb(NONE).max_size[0]"),
            (
                "*(*size=*",
                "button.body(NONE; variant=Flat, size=Mini).fill",
            ),
            ("focus_ring.inner_stroke*", "focus_ring.inner_stroke"),
        ] {
            assert!(names(pattern, home), "{pattern} names {home}");
        }
        for (pattern, home) in [
            ("elevations", "elevations.0"),
            ("badge.*", "tag.badge.x"),
            ("*.origin", "calendar.origins"),
            ("card.container(*).fill", "card.container(NONE).fill_x"),
            ("radio.indicator(*).focus", "radio.indicator(NONE).fill"),
            ("*(*size=*", "button.body(NONE; variant=Flat).min_size[0]"),
            ("a*a", "a"),
        ] {
            assert!(!names(pattern, home), "{pattern} does not name {home}");
        }
    }

    /// Every ruled part's home walked from a preset names a part and a query
    /// the values read, but for the window's, which its getters give: a part
    /// or a matcher spelled another way than `ruled_style` reads it would
    /// fail here.
    #[test]
    fn every_walked_home_of_a_ruled_part_has_its_part_and_query() -> Result<(), String> {
        for &preset in native_theme::Preset::ALL {
            for context in [
                native_theme::ThemeContext::light(),
                native_theme::ThemeContext::dark(),
            ] {
                let theme = native_theme::Theme::preset(preset).resolve(&context);
                let json = crate::values::theme_json(&theme)?;
                let homes = stated_homes(&json);
                assert!(!homes.is_empty(), "{preset:?} states no home");
                for home in homes.iter().filter(|h| !h.starts_with("window.")) {
                    let Some((head, rest)) = home.split_once('(') else {
                        continue;
                    };
                    let (query, _) = rest.split_once(')').ok_or("an open query")?;
                    let (widget, part) = head.split_once('.').ok_or("no part")?;
                    let styled = crate::values::ruled_style(&theme, widget, part, query)?;
                    assert!(styled.is_some(), "{preset:?}: {home}");
                }
            }
        }
        Ok(())
    }
}
