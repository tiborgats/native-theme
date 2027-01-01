//! The colour homes a resolved theme states, read from its serialised form
//! (`values::theme_json`), and a patch that states another colour in the
//! place of each.

use native_theme::{ResolvedTheme, ThemePatch};
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, BTreeSet};

/// The properties that hold a part's colours, by their names in the
/// serialised form and as a home names the colour there. Any other property
/// that holds one is named as it is.
const PROPERTIES: [(&str, &str); 5] = [
    ("fill", "fill"),
    ("color", "color"),
    ("stroke", "stroke.color"),
    ("focus", "focus.stroke.color"),
    ("shadows", "shadows.color"),
];

/// The fields of the window's chrome that a home reads by a getter at
/// `WindowState::default()`, the query written `normal`.
const WINDOW_GETTERS: [&str; 3] = ["frame", "title_bar", "title"];

/// A home of a ruled part, `<widget>.<part>(<states>; <matcher>).<property>`,
/// taken apart, so that two spellings of one are equal.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Query<'a> {
    part: &'a str,
    /// The state flags; none for `NONE`.
    states: BTreeSet<&'a str>,
    /// What follows the states, empty where nothing does.
    matcher: &'a str,
    property: &'a str,
}

impl<'a> Query<'a> {
    /// `home` taken apart; `None` where it is no ruled part's.
    pub(super) fn of(home: &'a str) -> Option<Self> {
        let (part, rest) = home.split_once('(')?;
        let (query, property) = rest.split_once(").")?;
        let (states, matcher) = query.split_once(';').unwrap_or((query, ""));
        Some(Self {
            part,
            states: states.split('|').filter(|flag| *flag != "NONE").collect(),
            matcher: matcher.trim(),
            property,
        })
    }

    /// Whether a rule of this query answers `other` too: the same part's, of
    /// some of its states and of its matcher or none.
    pub(super) fn answers(&self, other: &Self) -> bool {
        self.part == other.part
            && self.states.is_subset(&other.states)
            && (self.matcher.is_empty() || self.matcher == other.matcher)
    }

    pub(super) fn property(&self) -> &'a str {
        self.property
    }

    /// How much it asks for: the number of states, then whether it has a
    /// matcher.
    pub(super) fn rank(&self) -> (usize, bool) {
        (self.states.len(), !self.matcher.is_empty())
    }
}

/// Where a theme states a home's colours.
#[derive(Clone, Debug, Default)]
pub(super) struct Place {
    /// The colours, in the serialised form's order: a per-side stroke's four,
    /// a gradient's stops, and of two rules of one query both rules'.
    pub(super) colours: Vec<String>,
    /// A patch, as its file writes it, that states the property as the theme
    /// does.
    patch: Value,
    /// The property in `patch`, as a JSON pointer.
    at: String,
}

impl Place {
    /// `r` with `colour` in the place of each colour stated here; `None`
    /// where no patch states the property.
    pub(super) fn painted(&self, r: &ResolvedTheme, colour: &str) -> Option<ResolvedTheme> {
        let mut patch = self.patch.clone();
        let property = patch.pointer_mut(&self.at)?;
        *property = recoloured(property.take(), colour);
        let patch: ThemePatch = serde_json::from_value(patch).ok()?;
        let mut painted = r.clone();
        painted.apply_patch(&patch);
        Some(painted)
    }
}

fn is_colour(text: &str) -> bool {
    text.parse::<native_theme::Color>().is_ok()
}

/// The colours in `value`, in its order.
fn colours_in(value: &Value) -> Vec<String> {
    match value {
        Value::String(text) if is_colour(text) => vec![text.clone()],
        Value::Array(items) => items.iter().flat_map(colours_in).collect(),
        Value::Object(fields) => fields.values().flat_map(colours_in).collect(),
        _ => Vec::new(),
    }
}

/// `value` with each colour in it `colour`.
fn recoloured(value: Value, colour: &str) -> Value {
    match value {
        Value::String(text) if is_colour(&text) => Value::String(colour.to_owned()),
        Value::Array(items) => (items.into_iter())
            .map(|item| recoloured(item, colour))
            .collect(),
        Value::Object(fields) => (fields.into_iter())
            .map(|(name, field)| (name, recoloured(field, colour)))
            .collect(),
        other => other,
    }
}

/// Every colour home `theme`, a resolved theme's serialised form, states a
/// colour at, by the home's name.
///
/// A ruled part's property is a home per query that states it: the base's
/// `NONE` and each rule's states and matcher. Its patch is that rule once
/// more, after every other, so it answers last; of a rule that asks for no
/// state, without the states another rule states the property for, so it
/// answers where the theme's own does. A field that is no ruled part is a
/// home per property that holds a colour where it has one of [`PROPERTIES`],
/// else one home whole (`list.selected_edge_fills`).
pub(super) fn places(theme: &Value) -> BTreeMap<String, Place> {
    let mut found = BTreeMap::new();
    for (table, fields) in theme.as_object().into_iter().flatten() {
        match table.as_str() {
            // The context the theme was resolved for, no part of it.
            "context" => {}
            // Its two strokes are one home's; no patch states them.
            "focus_ring" => add(
                &mut found,
                "focus_ring.stroke.color".to_owned(),
                fields,
                (Value::Null, String::new()),
            ),
            _ => {
                for (name, value) in fields.as_object().into_iter().flatten() {
                    if value.get("base").is_some() {
                        add_ruled(&mut found, table, name, value);
                    } else {
                        add_field(&mut found, table, name, value);
                    }
                }
            }
        }
    }
    found
}

/// `home` in `found` with the colours of `value`, where it holds one.
fn add(
    found: &mut BTreeMap<String, Place>,
    home: String,
    value: &Value,
    (patch, at): (Value, String),
) {
    let colours = colours_in(value);
    if !colours.is_empty() {
        let place = found.entry(home).or_default();
        place.colours.extend(colours);
        place.patch = patch;
        place.at = at;
    }
}

/// The name a home gives the colour of `property`.
fn colour_of(property: &str) -> &str {
    (PROPERTIES.iter())
        .find(|(name, _)| *name == property)
        .map_or(property, |(_, colour)| *colour)
}

/// The homes of `table.name`, which has no rules.
fn add_field(found: &mut BTreeMap<String, Place>, table: &str, name: &str, value: &Value) {
    let query = if table == "window" && WINDOW_GETTERS.contains(&name) {
        "(normal)"
    } else {
        ""
    };
    let home = format!("{table}.{name}{query}");
    let patch = json!({ "widgets": { table: { name: value } } });
    let at = format!("/widgets/{table}/{name}");
    let parted = value.as_object().filter(|fields| {
        // A surface's or a role's slots.
        table == "colors" || PROPERTIES.iter().any(|(key, _)| fields.contains_key(*key))
    });
    match parted {
        Some(fields) => {
            for (key, field) in fields {
                let home = format!("{home}.{}", colour_of(key));
                add(found, home, field, (patch.clone(), format!("{at}/{key}")));
            }
        }
        None => add(found, home, value, (patch, at)),
    }
}

/// The homes of the ruled part `table.name`.
fn add_ruled(found: &mut BTreeMap<String, Place>, table: &str, name: &str, part: &Value) {
    let base = part.get("base").map(|base| (Map::new(), base));
    let rules = part.get("rules").and_then(Value::as_array);
    let rules = rules.into_iter().flatten().filter_map(|rule| {
        let mut selector = rule.as_object()?.clone();
        selector.remove(name);
        selector.remove("not_states");
        Some((selector, rule.get(name)?))
    });
    let stated: Vec<(Map<String, Value>, &Value)> = base.into_iter().chain(rules).collect();
    for (selector, properties) in &stated {
        for (key, property) in properties.as_object().into_iter().flatten() {
            let mut rule = selector.clone();
            if states_of(selector).is_empty() {
                let elsewhere: BTreeSet<&str> = (stated.iter())
                    .filter(|(_, properties)| properties.get(key).is_some())
                    .flat_map(|(selector, _)| states_of(selector))
                    .collect();
                rule.insert("not_states".to_owned(), json!(elsewhere));
            }
            rule.insert(name.to_owned(), json!({ key: property }));
            let home = format!("{table}.{name}({}).{}", query_of(selector), colour_of(key));
            let patch = json!({ "widgets": { table: { "rules": [rule] } } });
            let at = format!("/widgets/{table}/rules/0/{name}/{key}");
            add(found, home, property, (patch, at));
        }
    }
}

/// The states a rule's `selector` asks for.
fn states_of(selector: &Map<String, Value>) -> Vec<&str> {
    let states = selector.get("states").and_then(Value::as_array);
    (states.into_iter().flatten())
        .filter_map(Value::as_str)
        .collect()
}

/// The query of a rule's `selector` as a home writes it.
fn query_of(selector: &Map<String, Value>) -> String {
    let states = states_of(selector);
    let mut query = if states.is_empty() {
        "NONE".to_owned()
    } else {
        states.join("|").to_uppercase()
    };
    for (axis, value) in selector.iter().filter(|(axis, _)| *axis != "states") {
        let value = value
            .as_str()
            .map_or_else(|| value.to_string(), capitalised);
        query.push_str(&format!("; {axis}={value}"));
    }
    query
}

/// A snake-case `name` as the model's enums write theirs.
fn capitalised(name: &str) -> String {
    name.split('_')
        .flat_map(|word| {
            let mut letters = word.chars();
            let first = letters.next().map(|letter| letter.to_ascii_uppercase());
            first.into_iter().chain(letters)
        })
        .collect()
}

/// Each form a theme states a colour in gives its home: a ruled part's base
/// and rules, a matcher's, a stroke's per side, a field's own properties, one
/// with none of [`PROPERTIES`], a role, a surface's slot, a window part; and
/// the context gives none.
#[test]
fn each_form_of_a_stated_colour_is_a_home() {
    let theme = json!({
        "name": "a theme",
        "context": { "accent": "#010101" },
        "focus_ring": { "stroke": { "width": 1.0, "color": "#020202" } },
        "colors": { "link": "#030303", "window": { "background": "#040404" } },
        "window": { "frame": { "fill": "#050505" }, "frame_maximized": { "fill": "#060606" } },
        "list": { "selected_edge_fills": [{ "focused": "#070707", "unfocused": "#080808" }] },
        "progress_bar": { "stripes": { "color": "#090909", "disabled_color": "#0a0a0a" } },
        "button": {
            "body": {
                "base": { "fill": "#0b0b0b", "ripple": { "color": "#0c0c0c" }, "opacity": 1.0 },
                "rules": [
                    { "states": ["hover", "checked"], "body": { "fill": "#0d0d0d" } },
                    {
                        "variant": "other_month",
                        "not_states": ["disabled"],
                        "body": {
                            "stroke": {
                                "top": { "width": 1.0, "paint": "#0e0e0e" },
                                "left": { "width": 1.0, "paint": "#0f0f0f" }
                            }
                        }
                    }
                ]
            }
        }
    });
    let places = places(&theme);
    let found: BTreeMap<&str, BTreeSet<&str>> = (places.iter())
        .map(|(home, place)| {
            let colours = place.colours.iter().map(String::as_str);
            (home.as_str(), colours.collect())
        })
        .collect();
    let want: BTreeMap<&str, BTreeSet<&str>> = [
        ("focus_ring.stroke.color", vec!["#020202"]),
        ("colors.link", vec!["#030303"]),
        ("colors.window.background", vec!["#040404"]),
        ("window.frame(normal).fill", vec!["#050505"]),
        ("window.frame_maximized.fill", vec!["#060606"]),
        ("list.selected_edge_fills", vec!["#070707", "#080808"]),
        ("progress_bar.stripes.color", vec!["#090909"]),
        ("progress_bar.stripes.disabled_color", vec!["#0a0a0a"]),
        ("button.body(NONE).fill", vec!["#0b0b0b"]),
        ("button.body(NONE).ripple", vec!["#0c0c0c"]),
        ("button.body(HOVER|CHECKED).fill", vec!["#0d0d0d"]),
        (
            "button.body(NONE; variant=OtherMonth).stroke.color",
            vec!["#0e0e0e", "#0f0f0f"],
        ),
    ]
    .into_iter()
    .map(|(home, colours)| (home, colours.into_iter().collect()))
    .collect();
    assert_eq!(found, want);
}

/// A place's patch states the property as the theme does in another colour,
/// and nothing else: a fill at rest leaves the pressed one, which a rule of
/// its own states.
#[test]
fn a_place_is_painted_in_another_colour() -> Result<(), String> {
    use native_theme::{ButtonRule, Color, Paint, PartPatch, Preset, Theme, WidgetState};

    let pressed = Paint::solid(Color::rgb(0.25, 0.5, 0.75));
    let rule = ButtonRule::new()
        .states(WidgetState::PRESSED)
        .body(PartPatch::new().fill(pressed.clone()));
    let r = Theme::preset(Preset::Ios13)
        .with_patch(ThemePatch::new().button(rule))
        .resolve(&native_theme::ThemeContext::light());
    let json = native_theme_showcase_support::values::theme_json(&r)?;
    let places = places(&json);
    let place = places.get("button.body(NONE).fill");
    let place = place.ok_or("the button states no fill")?;
    let painted = place.painted(&r, "#13579b").ok_or("no patch states it")?;
    let want = Color::from_hex("#13579b").map_err(|e| e.to_string())?;
    let fill = |state: WidgetState| painted.button.body(state).fill;
    assert_eq!(fill(WidgetState::NONE), Paint::solid(want));
    assert_eq!(fill(WidgetState::PRESSED), pressed);
    Ok(())
}
