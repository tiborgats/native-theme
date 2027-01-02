//! §13 T2 on the 0.8.0 build: every row's declared sinks are exactly what stating its home
//! moves. A home is stated on a bundled preset by the routes the 0.8.0 model has for it
//! ([`Edit`]): a patch (0.8.0 spec §7) for a colour role, a widget's direct metric, a static
//! widget's part and a ruled widget's part under the home's query, the field itself for a global
//! the patch has no section for (layout, typography, icons, caret, timings, focus ring), and for
//! the window chrome, which neither reaches, the other preset's chrome whole. A splice counts only
//! where it states the home alone ([`guarded`]).

use std::collections::{BTreeMap, BTreeSet};

use egui::Theme;
use native_theme::{Preset, ResolvedTheme, TextStated, ThemeContext, ThemePatch};
use native_theme_showcase_support::homes::stated_homes;
use native_theme_showcase_support::patch::STATE_NAMES;

use super::{Combination, Styled, at_home, pair_of, ruled_home};
use crate::mapping_doc::{
    Holder, Holders, Manifest, Row, Sink, Verdict, below, preset_reads, surface_by_key,
};
use crate::mapping_tests::{built_from, covers, no_row_write, role_by_key, variant_by_key};
use crate::style_diff::{Change, Location, atlas_diff};
use crate::{Role, RoleVariant, Surface};

/// The preset pairs T2 splices between, in both schemes: the five platform presets pairwise,
/// and the two the 0.8.0 build bundles beside them (`Preset::ALL`), material-3 and ios-13, with
/// each other and with one platform preset each; and macos-golden-gate with the generation before
/// it, whose values it has but for what macOS 27 draws otherwise. The 0.7.2 pairs' community presets
/// (catppuccin-mocha, dracula, solarized) are palettes on the 0.8.0 model, no presets.
const PAIRS: [(&str, &str); 14] = [
    ("kde-breeze", "adwaita"),
    ("kde-breeze", "macos-monterey"),
    ("kde-breeze", "macos-tahoe"),
    ("kde-breeze", "windows-11"),
    ("adwaita", "macos-monterey"),
    ("adwaita", "macos-tahoe"),
    ("adwaita", "windows-11"),
    ("macos-monterey", "macos-tahoe"),
    ("macos-monterey", "windows-11"),
    ("macos-tahoe", "windows-11"),
    ("material-3", "ios-13"),
    ("kde-breeze", "material-3"),
    ("macos-tahoe", "ios-13"),
    ("macos-tahoe", "macos-golden-gate"),
];

const SCHEMES: [Theme; 2] = [Theme::Light, Theme::Dark];

/// The rows T2 cannot splice: window chrome homes every bundled preset states alike, which only
/// a probe could move, and no public route states a window part (`WindowChrome`'s parts are
/// private, and a patch has no window section, 0.8.0 spec §7). Each must stay unspliced.
const NO_ROUTE: [&str; 6] = [
    "window.frame(normal).padding.bottom",
    "window.frame(normal).padding.left",
    "window.frame(normal).padding.right",
    "window.frame(normal).padding.top",
    "window.title(normal).style",
    "window.title_bar(normal).stroke.color",
];

/// The globals no patch section states (`native_theme::ThemePatch`), set in place.
const GLOBALS: [&str; 7] = [
    "layout",
    "typography",
    "icons",
    "caret",
    "timings",
    "motion_tokens",
    "focus_ring",
];

/// Every property a part, a text style or an icon has a home for, as `at_home` reads them: the
/// siblings a splice of one of them must leave as they were.
const PROPERTIES: [&str; 26] = [
    "fill",
    "stroke.color",
    "stroke.width",
    "corners",
    "padding.top",
    "padding.right",
    "padding.bottom",
    "padding.left",
    "margin.top",
    "margin.right",
    "margin.bottom",
    "margin.left",
    "min_size[0]",
    "min_size[1]",
    "max_size[0]",
    "max_size[1]",
    "opacity",
    "shadows",
    "color",
    "size_px",
    "weight",
    "line_height",
    "family",
    "style",
    "size",
    "stroke_width",
];

/// One bundled preset in one scheme, as T2 splices into it: the four themes its atlas is built
/// from (light, light without the focus, dark, dark without the focus), its combination in the
/// scheme, and the row homes it states there.
struct Base {
    key: &'static str,
    themes: Box<[ResolvedTheme; 4]>,
    combo: Combination,
    stated: BTreeSet<String>,
}

impl Base {
    fn of(m: &Manifest, preset: Preset) -> Result<[Box<Self>; 2], String> {
        let theme = native_theme::Theme::preset(preset);
        let themes = Box::new(
            [
                ThemeContext::light(),
                ThemeContext::light().with_window_active(false),
                ThemeContext::dark(),
                ThemeContext::dark().with_window_active(false),
            ]
            .map(|ctx| theme.resolve(&ctx)),
        );
        let key = preset.as_str();
        let [light, dark] =
            pair_of(key, (*themes).clone().map(Box::new)).map_err(|e| e.to_string())?;
        let one = |combo: Combination| {
            Box::new(Self {
                key,
                themes: themes.clone(),
                stated: m
                    .rows
                    .keys()
                    .filter(|home| at_home(&combo, home).is_ok_and(|v| v != super::Native::Null))
                    .cloned()
                    .collect(),
                combo,
            })
        };
        Ok([one(light), one(dark)])
    }

    /// The indices of `self.combo`'s scheme in `themes`: active, then inactive.
    fn slots(&self) -> [usize; 2] {
        match self.combo.scheme {
            Theme::Light => [0, 1],
            Theme::Dark => [2, 3],
        }
    }

    /// `self` with `edit` made on both themes of its scheme, rebuilt.
    fn with(&self, edit: &Edit) -> Result<Combination, String> {
        let mut themes = self.themes.clone();
        for (n, slot) in self.slots().into_iter().enumerate() {
            let theme = themes
                .get_mut(slot)
                .ok_or_else(|| format!("no theme in slot {slot}"))?;
            edit.apply(theme, n == 1)?;
        }
        let [light, dark] =
            pair_of(self.key, (*themes).map(Box::new)).map_err(|e| e.to_string())?;
        Ok(match self.combo.scheme {
            Theme::Light => light,
            Theme::Dark => dark,
        })
    }
}

/// One home stated on a theme.
enum Edit {
    Patch(Box<ThemePatch>),
    /// A global field (`layout.widget_gap`, `focus_ring.stroke`) set to the value.
    Global(String, serde_json::Value),
    /// The window chrome of another theme, active and inactive.
    Window(Box<[ResolvedTheme; 2]>),
}

impl Edit {
    fn apply(&self, r: &mut ResolvedTheme, inactive: bool) -> Result<(), String> {
        match self {
            Self::Patch(patch) => r.apply_patch(patch),
            Self::Global(field, value) => set_global(r, field, value)?,
            Self::Window(from) => {
                let [active, unfocused] = &**from;
                r.window = if inactive { unfocused } else { active }.window.clone();
            }
        }
        Ok(())
    }
}

macro_rules! put {
    ($slot:expr, $v:expr) => {
        $slot = serde_json::from_value($v.clone()).map_err(|e| format!("{e}"))?
    };
}

/// `field` of `r`, a global no patch states, set to `v` (its serialised form).
fn set_global(r: &mut ResolvedTheme, field: &str, v: &serde_json::Value) -> Result<(), String> {
    match field {
        "caret.blink_on_ms" => put!(r.caret.blink_on_ms, v),
        "caret.blink_off_ms" => put!(r.caret.blink_off_ms, v),
        "caret.blink_timeout_ms" => put!(r.caret.blink_timeout_ms, v),
        "caret.width" => put!(r.caret.width, v),
        "typography.composition_underline" => put!(r.typography.composition_underline, v),
        "typography.rendering.hinting" => {
            r.typography.rendering.hinting = match v.as_str() {
                Some("none") => Some(native_theme::FontHinting::None),
                _ => return Err(format!("`{field}`: T2 states no {v}")),
            };
        }
        "typography.rendering.coverage" => {
            let level = |name: &str| {
                let n = v.get("direct_write")?.get(name)?.as_u64()?;
                u16::try_from(n).ok()
            };
            r.typography.rendering.coverage =
                match (v.as_str(), level("gamma_level"), level("contrast_level")) {
                    (Some("linear"), ..) => Some(native_theme::TextCoverage::Linear),
                    (_, Some(gamma_level), Some(contrast_level)) => {
                        Some(native_theme::TextCoverage::DirectWrite {
                            gamma_level,
                            contrast_level,
                        })
                    }
                    _ => return Err(format!("`{field}`: T2 states no {v}")),
                };
        }
        "focus_ring.offset" => put!(r.focus_ring.offset, v),
        "focus_ring.trigger" => put!(r.focus_ring.trigger, v),
        "focus_ring.stroke" => put!(r.focus_ring.stroke, v),
        "focus_ring.transition" => put!(r.focus_ring.transition, v),
        "focus_ring.exit_transition" => put!(r.focus_ring.exit_transition, v),
        "focus_ring.travel" => put!(r.focus_ring.travel, v),
        "icons.sizes.toolbar" => put!(r.icons.sizes.toolbar, v),
        "icons.sizes.small" => put!(r.icons.sizes.small, v),
        "icons.sizes.large" => put!(r.icons.sizes.large, v),
        "icons.sizes.dialog" => put!(r.icons.sizes.dialog, v),
        "icons.sizes.panel" => put!(r.icons.sizes.panel, v),
        "layout.widget_gap" => put!(r.layout.widget_gap, v),
        "layout.container_margin" => put!(r.layout.container_margin, v),
        "layout.window_margin" => put!(r.layout.window_margin, v),
        "layout.section_gap" => put!(r.layout.section_gap, v),
        "layout.corner_radius" => put!(r.layout.corner_radius, v),
        "layout.corner_radius_lg" => put!(r.layout.corner_radius_lg, v),
        "layout.border_width" => put!(r.layout.border_width, v),
        "layout.shadow_enabled" => put!(r.layout.shadow_enabled, v),
        "layout.overscroll" => put!(r.layout.overscroll, v),
        "layout.scroll_chaining" => put!(r.layout.scroll_chaining, v),
        "layout.scroll_edge_fade" => put!(r.layout.scroll_edge_fade, v),
        "timings.tooltip_show_ms" => put!(r.timings.tooltip_show_ms, v),
        "timings.tooltip_reshow_ms" => put!(r.timings.tooltip_reshow_ms, v),
        "motion_tokens.fast.duration_ms" => {
            let fast = r.motion_tokens.fast.as_mut();
            let fast = fast.ok_or_else(|| format!("`{field}`: the theme states no fast"))?;
            put!(fast.duration_ms, v)
        }
        "typography.line_height_multiplier" => put!(r.typography.line_height_multiplier, v),
        _ => {
            let Some(("typography", rest)) = field.split_once('.') else {
                return Err(format!("`{field}`: T2 sets no such global"));
            };
            let (role, property) = rest
                .split_once('.')
                .ok_or_else(|| format!("`{field}`: no text style's property"))?;
            let t = &mut r.typography;
            let text = match role {
                "body" => &mut t.body,
                "monospace" => &mut t.monospace,
                _ => match role {
                    "display" => &mut t.display,
                    "title1" => &mut t.title1,
                    "title2" => &mut t.title2,
                    "title3" => &mut t.title3,
                    "title4" => &mut t.title4,
                    "headline" => &mut t.headline,
                    "callout" => &mut t.callout,
                    "subheadline" => &mut t.subheadline,
                    "caption" => &mut t.caption,
                    _ => return Err(format!("`{field}`: no text style {role}")),
                }
                .as_mut()
                .ok_or_else(|| format!("`{field}`: the theme states no {role}"))?,
            };
            let bit = match property {
                "family" => {
                    let family: String =
                        serde_json::from_value(v.clone()).map_err(|e| format!("{e}"))?;
                    text.family = family.into();
                    TextStated::FAMILY
                }
                "color" => {
                    put!(text.color, v);
                    TextStated::COLOR
                }
                "size_px" => {
                    put!(text.size_px, v);
                    TextStated::SIZE_PX
                }
                "weight" => {
                    put!(text.weight, v);
                    TextStated::WEIGHT
                }
                "style" => {
                    put!(text.style, v);
                    TextStated::STYLE
                }
                "line_height" => {
                    put!(text.line_height, v);
                    TextStated::LINE_HEIGHT
                }
                _ => return Err(format!("`{field}`: T2 sets no such text property")),
            };
            text.stated |= bit;
        }
    }
    Ok(())
}

/// Where a home is stated: `route` says what writes it, `key` the entry it states whole (a
/// part's `stroke`, a widget's metric, a colour role, a global field), `entry` that entry's
/// serialised value on the theme (`None` where it states none), and `rest` the home's
/// component inside the entry (`.top`, `.color`, `[1]`, or empty). `variants` are a list part's
/// entries in the list variants whose entry is not the home's own (kde-breeze's table rows state
/// their padding), by the variant's name in a rule: a splice of one component states it in each,
/// so the other components stay each variant's own.
struct Located {
    route: Route,
    entry: Option<serde_json::Value>,
    key: String,
    rest: String,
    variants: Vec<(&'static str, serde_json::Value)>,
}

impl Located {
    /// The home's own serialised value, `None` where the theme states none.
    fn value(&self) -> Option<&serde_json::Value> {
        component(self.entry.as_ref()?, &self.rest)
    }
}

enum Route {
    /// `[[widgets.<widget>.rules]]`, its `part` table, under `query`.
    Rule {
        widget: String,
        part: String,
        query: String,
    },
    /// A TOML table, by its path (`["widgets", "tooltip", "panel"]`, `["colors", "window"]`).
    Table(Vec<String>),
    /// A global field: `key` is the field.
    Global,
    /// The window chrome.
    Window,
}

/// `prop` split at its first `.` or `[`: the entry and the component inside it.
fn split_prop(prop: &str) -> (String, String) {
    match prop.find(['.', '[']) {
        Some(i) => (prop[..i].to_owned(), prop[i..].to_owned()),
        None => (prop.to_owned(), String::new()),
    }
}

fn json_at<'a>(json: &'a serde_json::Value, path: &[&str]) -> &'a serde_json::Value {
    path.iter().fold(json, |cur, s| {
        cur.get(s).unwrap_or(&serde_json::Value::Null)
    })
}

fn locate(c: &Combination, home: &str) -> Result<Located, String> {
    if let Some([widget, part, query, prop]) = ruled_home(home) {
        let (styled, route) = if widget == "window" {
            let normal = native_theme::WindowState::default();
            let w = &c.resolved.window;
            let styled = match part {
                "frame" => Styled::Part(w.frame(normal)),
                "title_bar" => Styled::Part(w.title_bar(normal)),
                "tools_area" => Styled::Part(w.tools_area(normal)),
                "title" => Styled::Text(w.title(normal)),
                other => return Err(format!("`window.{other}` is no getter of `WindowChrome`")),
            };
            (styled, Route::Window)
        } else {
            let (styled, _) = native_theme_showcase_support::values::ruled_style(
                &c.resolved,
                widget,
                part,
                query,
            )?
            .ok_or_else(|| format!("`{widget}.{part}` is no ruled part"))?;
            let route = Route::Rule {
                widget: widget.to_owned(),
                part: part.to_owned(),
                query: query.to_owned(),
            };
            (styled, route)
        };
        let serialised = |styled: Styled| {
            match styled {
                Styled::Part(p) => serde_json::to_value(&p),
                Styled::Text(t) => serde_json::to_value(&t),
                Styled::Icon(i) => serde_json::to_value(&i),
            }
            .map_err(|e| e.to_string())
        };
        let whole = serialised(styled)?;
        let (key, rest) = split_prop(prop);
        let entry = whole.get(&key).cloned();
        let mut variants = Vec::new();
        if widget == "list" && !query.contains(';') && !rest.is_empty() {
            for (name, matcher) in [
                ("InsetGrouped", "inset_grouped"),
                ("Sidebar", "sidebar"),
                ("Table", "table"),
            ] {
                let at = format!("{query}; variant={name}");
                let Some((styled, _)) = native_theme_showcase_support::values::ruled_style(
                    &c.resolved,
                    widget,
                    part,
                    &at,
                )?
                else {
                    continue;
                };
                if let Some(own) = serialised(styled)?.get(&key)
                    && Some(own) != entry.as_ref()
                {
                    variants.push((matcher, own.clone()));
                }
            }
        }
        return Ok(Located {
            route,
            entry,
            key,
            rest,
            variants,
        });
    }
    let segments: Vec<&str> = home.split('.').collect();
    let first = *segments.first().ok_or("an empty home")?;
    if GLOBALS.contains(&first) {
        let field = if home.starts_with("focus_ring.stroke.") {
            "focus_ring.stroke"
        } else {
            home
        };
        let fs: Vec<&str> = field.split('.').collect();
        let entry = json_at(&c.json, &fs);
        return Ok(Located {
            route: Route::Global,
            entry: (!entry.is_null()).then(|| entry.clone()),
            key: field.to_owned(),
            rest: home[field.len()..].to_owned(),
            variants: Vec::new(),
        });
    }
    // a colour role (`colors.caret`, `colors.window.background`), a static widget's part
    // (`tooltip.panel.padding.top`) or a widget's direct metric (`button.disabled_opacity`,
    // `combo_box.row_padding.top`, a side of four the patch states whole)
    let sides = |v: &serde_json::Value| {
        v.is_null()
            || v.as_object().is_some_and(|o| {
                o.len() == 4
                    && ["top", "right", "bottom", "left"]
                        .iter()
                        .all(|s| o.contains_key(*s))
            })
    };
    let depth = if first == "colors" {
        segments.len() - 1
    } else if segments.len() == 3
        && ["top", "right", "bottom", "left"].contains(&segments[2])
        && sides(json_at(&c.json, &segments[..2]))
    {
        1
    } else if segments.len() >= 3 {
        2
    } else {
        1
    };
    let (table, prop) = segments.split_at(depth);
    let (key, rest) = split_prop(&prop.join("."));
    let mut path: Vec<String> = table.iter().map(|s| (*s).to_owned()).collect();
    if first != "colors" {
        path.insert(0, "widgets".to_owned());
    }
    Ok(Located {
        route: Route::Table(path),
        entry: json_at(&c.json, table).get(&key).cloned(),
        key,
        rest,
        variants: Vec::new(),
    })
}

/// The component `rest` of `entry`, `None` where the theme states none there.
fn component<'a>(entry: &'a serde_json::Value, rest: &str) -> Option<&'a serde_json::Value> {
    let mut cur = entry;
    let mut rest = rest;
    while !rest.is_empty() {
        if let Some(r) = rest.strip_prefix('.') {
            let end = r.find(['.', '[']).unwrap_or(r.len());
            cur = cur.get(&r[..end])?;
            rest = &r[end..];
        } else {
            let r = rest.strip_prefix('[')?;
            let (i, r) = r.split_once(']')?;
            cur = cur.get(i.parse::<usize>().ok()?)?;
            rest = r;
        }
    }
    (!cur.is_null() && cur.as_str() != Some("none")).then_some(cur)
}

/// `entry` with its component `rest` replaced by `value`: the entry a patch states whole. A size
/// pair the theme leaves unstated is `["none", "none"]`; any other entry must be stated.
fn merged(
    entry: Option<&serde_json::Value>,
    key: &str,
    rest: &str,
    value: &serde_json::Value,
) -> Result<serde_json::Value, String> {
    if rest.is_empty() {
        return Ok(value.clone());
    }
    let none_pair = serde_json::json!(["none", "none"]);
    let mut out = match entry {
        Some(e) if e.is_object() || e.is_array() => e.clone(),
        None if key == "min_size" || key == "max_size" => none_pair,
        _ => {
            return Err(format!(
                "`{key}` is not stated whole, so `{key}{rest}` cannot be"
            ));
        }
    };
    if let Some(field) = rest.strip_prefix('.') {
        let obj = out
            .as_object_mut()
            .ok_or_else(|| format!("`{key}` is no table"))?;
        obj.insert(field.to_owned(), value.clone());
    } else if let Some(i) = rest.strip_prefix('[').and_then(|r| r.strip_suffix(']')) {
        let i: usize = i.parse().map_err(|e| format!("{e}"))?;
        *out.get_mut(i)
            .ok_or_else(|| format!("`{key}` has no item {i}"))? = value.clone();
    } else {
        return Err(format!("`{key}{rest}`: no component T2 states"));
    }
    Ok(out)
}

pub(super) fn to_toml(v: &serde_json::Value) -> Result<toml::Value, String> {
    Ok(match v {
        serde_json::Value::Null => return Err("a null has no TOML form".to_owned()),
        serde_json::Value::Bool(b) => toml::Value::Boolean(*b),
        serde_json::Value::Number(n) => match n.as_i64() {
            Some(i) => toml::Value::Integer(i),
            None => toml::Value::Float(n.as_f64().ok_or("a number out of range")?),
        },
        serde_json::Value::String(s) => toml::Value::String(s.clone()),
        serde_json::Value::Array(a) => {
            toml::Value::Array(a.iter().map(to_toml).collect::<Result<_, _>>()?)
        }
        serde_json::Value::Object(o) => toml::Value::Table(
            o.iter()
                .map(|(k, v)| Ok((k.clone(), to_toml(v)?)))
                .collect::<Result<_, String>>()?,
        ),
    })
}

fn to_json(v: &toml::Value) -> serde_json::Value {
    match v {
        toml::Value::String(s) => serde_json::json!(s),
        toml::Value::Integer(i) => serde_json::json!(i),
        toml::Value::Float(f) => serde_json::json!(f),
        toml::Value::Boolean(b) => serde_json::json!(b),
        toml::Value::Datetime(d) => serde_json::json!(d.to_string()),
        toml::Value::Array(a) => serde_json::Value::Array(a.iter().map(to_json).collect()),
        toml::Value::Table(t) => {
            serde_json::Value::Object(t.iter().map(|(k, v)| (k.clone(), to_json(v))).collect())
        }
    }
}

/// The rule a patch appends to state `entry` of `part` under exactly `query`: its states
/// required, every other state forbidden (0.8.0 spec §6, step 3, `not_states`), and the matcher
/// after a `;` (`variant=Primary`, `alternate=true`, `orientation=Vertical`); a button's or a
/// list's home with none is the query's own (`ButtonVariant::Standard`, the rows that do not
/// alternate), which a rule names, so it leaves the other variants and rows as they were.
fn rule(
    widget: &str,
    query: &str,
    part: &str,
    key: &str,
    entry: toml::Value,
) -> Result<toml::Table, String> {
    let mut rule = toml::Table::new();
    let (states, matcher) = match query.split_once(';') {
        Some((states, matcher)) => (states.trim(), Some(matcher.trim())),
        None => (query.trim(), None),
    };
    match (matcher, widget) {
        (None, "button") => {
            rule.insert(
                "variant".to_owned(),
                toml::Value::String("standard".to_owned()),
            );
        }
        (None, "list") => {
            rule.insert("alternate".to_owned(), toml::Value::Boolean(false));
        }
        _ => {}
    }
    if let Some(matcher) = matcher {
        let (axis, value) = matcher
            .split_once('=')
            .ok_or_else(|| format!("`{query}`: a matcher without `=`"))?;
        let value = match value {
            "true" => toml::Value::Boolean(true),
            "false" => toml::Value::Boolean(false),
            other => toml::Value::String(other.to_lowercase()),
        };
        rule.insert(axis.to_owned(), value);
    }
    let named: Vec<String> = states
        .split('|')
        .filter(|s| *s != "NONE")
        .map(str::to_lowercase)
        .collect();
    // a query of `FOCUS_VISIBLE` holds `FOCUSED` too (`WidgetState::FOCUS_VISIBLE`)
    let implied = named
        .iter()
        .any(|n| n == "focus_visible")
        .then_some("focused");
    let forbidden: Vec<toml::Value> = STATE_NAMES
        .iter()
        .filter(|s| !named.iter().any(|n| n == *s) && Some(**s) != implied)
        .map(|s| toml::Value::String((*s).to_owned()))
        .collect();
    if !named.is_empty() {
        rule.insert(
            "states".to_owned(),
            toml::Value::Array(named.into_iter().map(toml::Value::String).collect()),
        );
    }
    rule.insert("not_states".to_owned(), toml::Value::Array(forbidden));
    let mut table = toml::Table::new();
    table.insert(key.to_owned(), entry);
    rule.insert(part.to_owned(), toml::Value::Table(table));
    Ok(rule)
}

/// The edit that states `value` as `home`'s component on `a`, located by `at`.
fn edit_for(from: Option<&Base>, at: &Located, value: &serde_json::Value) -> Result<Edit, String> {
    let entry = merged(at.entry.as_ref(), &at.key, &at.rest, value);
    let nest = |path: &[String], leaf: toml::Value| -> toml::Value {
        path.iter().rev().fold(leaf, |inner, seg| {
            let mut t = toml::Table::new();
            t.insert(seg.clone(), inner);
            toml::Value::Table(t)
        })
    };
    let patch = |root: toml::Value| -> Result<Edit, String> {
        let text = toml::to_string(&root).map_err(|e| e.to_string())?;
        ThemePatch::from_toml(&text)
            .map(|p| Edit::Patch(Box::new(p)))
            .map_err(|e| format!("{e:?} in\n{text}"))
    };
    match &at.route {
        Route::Window => {
            let b = from.ok_or("a window home has no probe route")?;
            let [active, inactive] = b.slots();
            Ok(Edit::Window(Box::new([
                b.themes[active].clone(),
                b.themes[inactive].clone(),
            ])))
        }
        Route::Global => Ok(Edit::Global(at.key.clone(), entry?)),
        Route::Table(path) => {
            let mut leaf = toml::Table::new();
            leaf.insert(at.key.clone(), to_toml(&entry?)?);
            patch(nest(path, toml::Value::Table(leaf)))
        }
        Route::Rule {
            widget,
            part,
            query,
        } => {
            let mut all = vec![toml::Value::Table(rule(
                widget,
                query,
                part,
                &at.key,
                to_toml(&entry?)?,
            )?)];
            for (variant, own) in &at.variants {
                let entry = merged(Some(own), &at.key, &at.rest, value)?;
                let mut r = rule(
                    widget,
                    &format!("{query}; variant={variant}"),
                    part,
                    &at.key,
                    to_toml(&entry)?,
                )?;
                r.insert("alternate".to_owned(), toml::Value::Boolean(false));
                all.push(toml::Value::Table(r));
            }
            let mut rules = toml::Table::new();
            rules.insert("rules".to_owned(), toml::Value::Array(all));
            patch(nest(
                &["widgets".to_owned(), widget.clone()],
                toml::Value::Table(rules),
            ))
        }
    }
}

/// The homes a splice of `home` must leave as they were: every row's home of the same widget,
/// role table or global, and every property of the part, text style or icon `home` is one of.
fn neighbours(m: &Manifest, home: &str) -> BTreeSet<String> {
    let first = |h: &str| h.split(['.', '(']).next().unwrap_or_default().to_owned();
    let mine = first(home);
    let mut out: BTreeSet<String> = m
        .rows
        .keys()
        .filter(|h| first(h) == mine)
        .cloned()
        .collect();
    let mut prefixes = Vec::new();
    if let Some((head, after)) = home.split_once('(') {
        let query = after.split_once(')').map_or(after, |(q, _)| q);
        prefixes.push(format!("{head}({query})."));
    }
    if mine == "window" {
        for part in ["frame", "title_bar", "title"] {
            prefixes.push(format!("window.{part}(normal)."));
        }
    }
    let segments: Vec<&str> = home.split('.').collect();
    if let [widget, part, _, ..] = segments.as_slice()
        && !home.contains('(')
    {
        prefixes.push(format!("{widget}.{part}."));
    }
    for prefix in prefixes {
        for property in PROPERTIES {
            out.insert(format!("{prefix}{property}"));
        }
    }
    out
}

/// What T2 reads at `home` on `c`: its value as T10 holds a sink to it ([`at_home`]) and its
/// serialised form, which tells apart what `at_home` reads as one (a family, a style).
type Reading = (Result<super::Native, String>, Option<serde_json::Value>);

fn reading(c: &Combination, home: &str) -> Reading {
    (
        at_home(c, home),
        locate(c, home).ok().and_then(|at| at.value().cloned()),
    )
}

/// The entry a home is a component of (`menu.item(NONE).stroke` of its `.color`, a part's
/// `padding` of a side, `combo_box.row_padding` of a side, a size pair of an item), which a
/// patch states whole; the home itself for any other.
fn entry_of(home: &str) -> &str {
    [
        ".stroke.",
        ".padding.",
        ".row_padding.",
        ".margin.",
        ".min_size[",
        ".max_size[",
    ]
    .iter()
    .filter_map(|key| home.rfind(key).map(|i| &home[..i + key.len() - 1]))
    .next()
    .unwrap_or(home)
}

/// What [`guarded`] makes of a neighbour `h` of `home` that moved under the splice, `unstated`
/// where the splice stated `home`'s entry whole or `h` was unstated before, `in_rows` where a row
/// holds `h`: `Some(true)` a row's home that moves with it (a component of `home`'s entry, or
/// any row's home of the window chrome, which T2 splices whole); `Some(false)` a home no row
/// holds that moves with it and declares nothing: one of the chrome (the tools area's line, which
/// egui does not draw) or a component of `home`'s entry (a scroll bar's margin across it, as a
/// patch states all four sides); `None` a move of its own, which fails the splice: any other home
/// no row holds included, also where the chrome was spliced.
fn neighbour_moved(home: &str, h: &str, unstated: bool, in_rows: bool) -> Option<bool> {
    let window = home.starts_with("window.");
    let component = unstated && entry_of(h) == entry_of(home) && entry_of(h) != h;
    if in_rows && (window || component) {
        Some(true)
    } else if component || (window && h.starts_with("window.")) {
        Some(false)
    } else {
        None
    }
}

/// [`neighbour_moved`] under a splice of the window chrome: a row's home moves with it, a home
/// of the chrome no row holds moves and declares nothing, and a home outside the chrome no row
/// holds fails the splice; outside the chrome only a component of the spliced entry moves with
/// it.
#[test]
fn a_window_splice_lets_only_the_chromes_homes_move() {
    let chrome = "window.frame(normal).fill";
    assert_eq!(
        neighbour_moved(chrome, "window.title_bar(normal).fill", false, true),
        Some(true)
    );
    assert_eq!(
        neighbour_moved(chrome, "button.body(NONE).fill", false, true),
        Some(true)
    );
    assert_eq!(
        neighbour_moved(chrome, "window.tools_area.line", false, false),
        Some(false)
    );
    assert_eq!(
        neighbour_moved(chrome, "button.body(NONE).fill", false, false),
        None,
        "a home outside the chrome no row holds"
    );
    let stroke = "menu.item(NONE).stroke.color";
    assert_eq!(
        neighbour_moved(stroke, "menu.item(NONE).stroke.width", true, true),
        Some(true)
    );
    let margin = "scrollbar.track(NONE; orientation=Vertical).margin";
    let (top, left) = (format!("{margin}.top"), format!("{margin}.left"));
    assert_eq!(neighbour_moved(&top, &left, true, false), Some(false));
    assert_eq!(neighbour_moved(&top, &left, false, false), None);
    assert_eq!(
        neighbour_moved(stroke, "button.body(NONE).fill", true, true),
        None
    );
}

/// Whether `spliced` states `home` alone against `a`: `home` moved (to `want`, where a preset's
/// value was spliced) and every neighbour kept its value — but the point size a stated pixel
/// size replaces (`TextStyle::defined_size`); the rows of the entry `home` is a component of,
/// where the theme states the entry not: the splice stated it whole (`whole`), or the row was
/// unstated before (a stroke's colour stated where it states no stroke states its width too);
/// and, for the window
/// chrome, which T2 can only splice whole, the other rows' homes of the chrome, the title bar's
/// read in the inactive window included (`mapping::build::frame_source`). The rows that moved are
/// returned, `home` first; the reason where the splice does not state `home` so.
fn guarded(
    m: &Manifest,
    a: &Combination,
    spliced: &Combination,
    (home, want, whole): (&str, Option<&super::Native>, bool),
    neighbours: &BTreeSet<String>,
) -> Result<Vec<String>, String> {
    let (before, after) = (reading(a, home), reading(spliced, home));
    if before == after {
        return Err(format!("`{home}` did not move ({after:?})"));
    }
    if let Some(want) = want
        && after.0.as_ref() != Ok(want)
    {
        return Err(format!("`{home}` became {:?}, not {want:?}", after.0));
    }
    let replaced = home
        .strip_suffix(".size_px")
        .map(|text| format!("{text}.defined_size"));
    let window = home.starts_with("window.");
    let mut moved = vec![home.to_owned()];
    for h in neighbours
        .iter()
        .filter(|h| *h != home && Some(*h) != replaced.as_ref())
    {
        let (x, y) = (reading(a, h), reading(spliced, h));
        if x != y {
            let unstated = whole || x.0 == Ok(super::Native::Null);
            match neighbour_moved(home, h, unstated, m.rows.contains_key(h)) {
                Some(true) => moved.push(h.clone()),
                Some(false) => {}
                None => return Err(format!("`{h}` moved too: {x:?} -> {y:?}")),
            }
        }
    }
    const TITLE_BAR: &str = "window.title_bar(normal).fill";
    let normal = native_theme::WindowState::default();
    if window
        && !moved.iter().any(|h| h == TITLE_BAR)
        && a.inactive.window.title_bar(normal) != spliced.inactive.window.title_bar(normal)
    {
        moved.push(TITLE_BAR.to_owned());
    }
    Ok(moved)
}

// ---- the inheritance of a sink (§13.1, *Inheritance*) ------------------------------------------

/// How a location built from another one writes a field itself (§13.1, *Inheritance*).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Own {
    /// Nothing declared there, or only sinks whose home the theme leaves unstated: the location
    /// carries what it is built from.
    Carries,
    /// A `when` sink, or a stated and an unstated home together (§5's mean of two targets): the
    /// starting value can still show through, so a change there is allowed, not required.
    Partly,
    /// Every sink declared there without a `when` has its home stated, or §6 writes the field
    /// with no row: the location holds its own value.
    Overrides,
}

/// `Own` from the sinks `at` selects, read against the base `a` the splice was made on.
fn own_write(m: &Manifest, a: &Base, at: impl Fn(&Sink) -> bool) -> Own {
    let (mut any_stated, mut any_unstated, mut any_when) = (false, false, false);
    for (home, row) in &m.rows {
        for s in row.sinks.iter().filter(|s| at(s)) {
            if s.when.is_some() {
                any_when = true;
            } else if a.stated.contains(home) {
                any_stated = true;
            } else {
                any_unstated = true;
            }
        }
    }
    match (any_stated, any_unstated, any_when) {
        (false, _, false) => Own::Carries,
        (true, false, _) => Own::Overrides,
        _ => Own::Partly,
    }
}

/// Whether the cell (`role`, `variant`) writes `path` itself: the sinks the manifest declares
/// at that cell, or one of the no-row writes §6 makes there.
fn cell_own(m: &Manifest, a: &Base, role: Role, variant: RoleVariant, path: &str) -> Own {
    if no_row_write(role, variant, path) {
        return Own::Overrides;
    }
    own_write(m, a, |s| {
        s.scope.as_deref() == Some(role.key())
            && s.variant.as_deref().unwrap_or("normal") == variant.key()
            && covers(&s.path, path)
    })
}

/// Whether `surface`'s frame writes `field` itself: the sinks the manifest declares there, or a
/// popup surface's shadow, which its frame casts from egui's own popup shadow where its part
/// states none (`style::frames::popup_like`), never from the base style's.
fn frame_own(m: &Manifest, a: &Base, surface: Surface, field: &str) -> Own {
    if matches!(
        surface,
        Surface::Dialog | Surface::Popover | Surface::Tooltip
    ) && covers("shadow", field)
    {
        return Own::Overrides;
    }
    own_write(m, a, |s| {
        s.surface.as_deref() == Some(surface.key()) && covers(&s.path, field)
    })
}

/// Every location that carries one declared sink in the scheme of the base `a`, and whether a
/// change of the home must move it there; the reason where the sink names both a scope and a
/// surface.
fn carried_by(m: &Manifest, a: &Base, s: &Sink) -> Result<Vec<(Location, String, bool)>, String> {
    let theme = a.combo.scheme;
    let mut out = Vec::new();
    let required = s.when.is_none();
    match (s.scope.as_deref(), s.surface.as_deref()) {
        (None, None) => {
            out.push((Location::Base(theme), s.path.clone(), required));
            for role in Role::all() {
                let normal = cell_own(m, a, *role, RoleVariant::Normal, &s.path);
                if normal == Own::Overrides {
                    continue;
                }
                let at_normal = required && normal == Own::Carries;
                carried_from_cell(
                    m,
                    a,
                    (*role, RoleVariant::Normal),
                    &s.path,
                    at_normal,
                    &mut out,
                );
            }
            for surface in Surface::all() {
                for (field, base_path) in preset_reads(*surface) {
                    if let Some(rest) = below(base_path, &s.path) {
                        let fp = format!("{field}{rest}");
                        let own = frame_own(m, a, *surface, &fp);
                        if own != Own::Overrides {
                            out.push((
                                Location::Frame(theme, *surface),
                                fp,
                                required && own == Own::Carries,
                            ));
                        }
                    }
                }
            }
        }
        (Some(scope), None) => {
            let role = role_by_key(scope);
            let variant = variant_by_key(s.variant.as_deref().unwrap_or("normal"));
            carried_from_cell(m, a, (role, variant), &s.path, required, &mut out);
        }
        (None, Some(surface)) => {
            out.push((
                Location::Frame(theme, surface_by_key(surface)),
                s.path.clone(),
                required,
            ));
        }
        (Some(scope), Some(surface)) => {
            return Err(format!(
                "a sink names both a scope ({scope}) and a surface ({surface})"
            ));
        }
    }
    Ok(out)
}

/// The cell `at` carrying `path`, and every cell built from it (`built_from`) that does not
/// write `path` itself, `required` there only where nothing between writes it either.
fn carried_from_cell(
    m: &Manifest,
    a: &Base,
    at: (Role, RoleVariant),
    path: &str,
    required: bool,
    out: &mut Vec<(Location, String, bool)>,
) {
    let (role, variant) = at;
    out.push((
        Location::Cell(a.combo.scheme, role, variant),
        path.to_owned(),
        required,
    ));
    for v in RoleVariant::all() {
        if built_from(role, *v) != Some(variant) {
            continue;
        }
        let own = cell_own(m, a, role, *v, path);
        if own != Own::Overrides {
            carried_from_cell(m, a, (role, *v), path, required && own == Own::Carries, out);
        }
    }
}

fn loc_name(loc: Location) -> String {
    match loc {
        Location::Base(t) => format!("base[{t:?}]"),
        Location::Cell(t, r, v) => format!("{}[{t:?},{}]", r.key(), v.key()),
        Location::Frame(t, s) => format!("{}[{t:?}]", s.key()),
    }
}

/// One splice of one row into `a`, which moved the homes `homes` (the row's alone, but for the
/// window chrome): every change must be carried by a sink one of them declares (a `tested_by`
/// row declares none), and the changes that are not are returned; each required location of
/// the row's own sinks, keyed by its name and sink, is marked moved or not in `moved`.
fn check_splice(
    m: &Manifest,
    (home, row): (&str, &Row),
    homes: &[String],
    a: &Base,
    changes: &[Change],
    ctx: &str,
    moved: &mut BTreeMap<(String, String), bool>,
) -> Result<Vec<String>, String> {
    let mut problems = Vec::new();
    let mut allowed: Vec<(Location, String, bool)> = Vec::new();
    for r in homes.iter().filter_map(|h| m.rows.get(h)) {
        for s in &r.sinks {
            allowed.extend(carried_by(m, a, s)?);
        }
    }
    if allowed.is_empty() {
        for c in changes {
            problems.push(format!(
                "{ctx}: {home} is tested_by and moved {}:{}",
                loc_name(c.location),
                c.path
            ));
        }
        return Ok(problems);
    }
    let mut carried: Vec<(Location, String, bool)> = Vec::new();
    for s in &row.sinks {
        carried.extend(carried_by(m, a, s)?);
    }
    for c in changes {
        if !allowed
            .iter()
            .any(|(loc, sink, _)| *loc == c.location && covers(sink, &c.path))
        {
            problems.push(format!(
                "{ctx}: {home} moved {}:{} which no declared sink carries",
                loc_name(c.location),
                c.path
            ));
        }
    }
    for (loc, sink, required) in carried {
        if required {
            let hit = changes
                .iter()
                .any(|c| c.location == loc && covers(&sink, &c.path));
            *moved.entry((loc_name(loc), sink)).or_default() |= hit;
        }
    }
    Ok(problems)
}

/// The splice of `home` into `a`, from the preset `b`'s value there or from a `probe`, and the
/// row homes it moved ([`guarded`]); the reason where it cannot be made or does not state the
/// home alone.
fn splice(
    m: &Manifest,
    home: &str,
    a: &Base,
    from: Result<&Base, &serde_json::Value>,
    neighbours: &BTreeSet<String>,
) -> Result<(Combination, Vec<String>), String> {
    let mut at = locate(&a.combo, home)?;
    let mut whole = false;
    let (value, want, b) = match from {
        Ok(b) => {
            let want = at_home(&b.combo, home)?;
            if want == super::Native::Null {
                return Err(format!("{} states no `{home}`", b.key));
            }
            let value = match &at.route {
                Route::Window => serde_json::Value::Null,
                _ => {
                    let theirs = locate(&b.combo, home)?;
                    let compound = |e: &Option<serde_json::Value>| {
                        e.as_ref().is_some_and(|e| e.is_object() || e.is_array())
                    };
                    if !at.rest.is_empty() && !compound(&at.entry) && compound(&theirs.entry) {
                        // `a` states the entry not: `b`'s whole ([`guarded`] lets its rows move)
                        at.rest.clear();
                        whole = true;
                        theirs.entry.clone().unwrap_or_default()
                    } else {
                        theirs
                            .value()
                            .ok_or_else(|| format!("{} states no `{home}` in its form", b.key))?
                            .clone()
                    }
                }
            };
            (value, Some(want), Some(b))
        }
        Err(probe) => {
            // a table probe of a component's home is its whole entry, which no preset states
            if probe.is_object() && at.rest.starts_with('.') {
                at.rest.clear();
                whole = true;
            }
            (probe.clone(), None, None)
        }
    };
    let edit = edit_for(b, &at, &value)?;
    let spliced = a.with(&edit)?;
    let moved = guarded(
        m,
        &a.combo,
        &spliced,
        (home, want.as_ref(), whole),
        neighbours,
    )?;
    Ok((spliced, moved))
}

/// The bases of every preset of [`PAIRS`], by its name and the scheme's place in [`SCHEMES`].
fn bases(m: &Manifest) -> Result<BTreeMap<(&'static str, usize), Box<Base>>, String> {
    let mut bases = BTreeMap::new();
    for (a, b) in PAIRS {
        for name in [a, b] {
            if bases.contains_key(&(name, 0)) {
                continue;
            }
            let preset = Preset::from_name(name).ok_or_else(|| format!("no preset {name}"))?;
            let [light, dark] = Base::of(m, preset)?;
            bases.insert((name, 0), light);
            bases.insert((name, 1), dark);
        }
    }
    Ok(bases)
}

/// `a` with `home` as `b` states it, `None` where the two state it alike, where it is the window
/// chrome's, which only the whole chrome states, or where no route of T2's states it on `a`.
fn restated(a: &Base, b: &Base, home: &str) -> Option<Combination> {
    let at = locate(&a.combo, home).ok()?;
    if matches!(at.route, Route::Window) {
        return None;
    }
    let theirs = locate(&b.combo, home).ok()?;
    let value = theirs.value()?;
    if at.value() == Some(value) {
        return None;
    }
    a.with(&edit_for(Some(b), &at, value).ok()?).ok()
}

/// T2 for the homes of no row: a home a `[[groups]]` entry holds is one the build writes
/// nowhere, so stating it on a bundled preset, in each scheme, as another one states it leaves
/// the atlas as it was. A splice that also moves a row's home (an entry a patch states whole)
/// says nothing of the group's, and the next pair of presets is tried. Without it a home the
/// build writes could stand in a group as one egui has no place for, and nothing would say so.
/// The homes no splice states alone are printed.
#[test]
fn t2_no_home_of_a_group_moves_the_atlas() -> Result<(), Box<dyn std::error::Error>> {
    let m = Manifest::load();
    let holders = Holders::new(&m);
    let bases = bases(&m)?;
    let mut problems = Vec::new();
    let mut unspliced = Vec::new();
    let mut spliced = 0_usize;
    for scheme in 0..SCHEMES.len() {
        let of_scheme: Vec<(&Base, BTreeSet<String>)> = bases
            .iter()
            .filter(|((_, s), _)| *s == scheme)
            .map(|(_, base)| (&**base, stated_homes(&base.combo.json)))
            .collect();
        let homes: BTreeSet<&String> = of_scheme.iter().flat_map(|(_, stated)| stated).collect();
        for home in homes {
            let Some(Holder::Group(n, pattern)) = holders.of(home) else {
                continue;
            };
            let pairs = of_scheme
                .iter()
                .filter(|(_, stated)| stated.contains(home))
                .flat_map(|(b, _)| of_scheme.iter().map(move |(a, _)| (*a, *b)))
                .filter(|(a, b)| a.key != b.key);
            let mut alone = false;
            for (a, b) in pairs {
                let Some(with) = restated(a, b, home) else {
                    continue;
                };
                let changes = atlas_diff(&a.combo.atlas, &with.atlas);
                if !changes.is_empty()
                    && m.rows
                        .keys()
                        .any(|row| reading(&a.combo, row) != reading(&with, row))
                {
                    continue;
                }
                alone = true;
                for c in changes {
                    problems.push(format!(
                        "{} <- {} [{}]: {home}, which group {n} holds by `{pattern}`, moved {}:{}",
                        a.key,
                        b.key,
                        a.combo.label(),
                        loc_name(c.location),
                        c.path
                    ));
                }
                break;
            }
            if alone {
                spliced += 1;
            } else {
                unspliced.push(format!("{home} (scheme {scheme})"));
            }
        }
    }
    println!(
        "{spliced} homes of a group spliced, {} not:\n{}",
        unspliced.len(),
        unspliced.join("\n")
    );
    assert!(spliced > 0, "no home of a group was spliced");
    assert!(
        problems.is_empty(),
        "{} findings:\n{}",
        problems.len(),
        problems.join("\n")
    );
    Ok(())
}

/// T2: for every row that is not `unmappable`, stating its home on a bundled preset — every
/// pair whose other preset states it otherwise (or, where only that one states it, the other way
/// round), in both schemes, and its `probe` — moves only sinks the row declares, at a location
/// that carries them, and moves each required one under at least one splice (two presets can
/// agree on a sink's value by chance); a row with no splice that states its home alone fails by
/// name, with why each was refused.
#[test]
fn t2_every_row_s_declared_sinks_are_exactly_what_its_leaf_moves()
-> Result<(), Box<dyn std::error::Error>> {
    let m = Manifest::load();
    let bases = bases(&m)?;
    let get = |name: &'static str, scheme: usize| -> Result<&Base, String> {
        bases
            .get(&(name, scheme))
            .map(|b| &**b)
            .ok_or_else(|| format!("no base {name} in scheme {scheme}"))
    };

    let mut problems: Vec<String> = Vec::new();
    let mut unexercised = Vec::new();
    for (home, row) in &m.rows {
        if row.verdict == Verdict::Unmappable {
            continue;
        }
        let no_route = NO_ROUTE.contains(&home.as_str());
        let near = neighbours(&m, home);
        let mut moved: BTreeMap<(String, String), bool> = BTreeMap::new();
        let mut splices = 0_usize;
        let mut refused = BTreeSet::new();
        let mut differs = Vec::new();
        let mut run = |a: &Base,
                       (spliced, homes): (Combination, Vec<String>),
                       ctx: String|
         -> Result<(), String> {
            let changes = atlas_diff(&a.combo.atlas, &spliced.atlas);
            problems.extend(check_splice(
                &m,
                (home, row),
                &homes,
                a,
                &changes,
                &ctx,
                &mut moved,
            )?);
            Ok(())
        };
        for scheme in 0..SCHEMES.len() {
            for (a_name, b_name) in PAIRS {
                let (a, b) = (get(a_name, scheme)?, get(b_name, scheme)?);
                // the serialised form too: T10 reads a ruled text's family or slant as one
                if reading(&a.combo, home) == reading(&b.combo, home) {
                    continue;
                }
                if no_route {
                    differs.push(format!("{} and {} [{}]", a.key, b.key, a.combo.label()));
                }
                for (a, b) in [(a, b), (b, a)] {
                    match splice(&m, home, a, Ok(b), &near) {
                        Ok(done) => {
                            let ctx = format!("{} <- {} [{}]", a.key, b.key, a.combo.label());
                            run(a, done, ctx)?;
                            splices += 1;
                            break;
                        }
                        Err(why) => {
                            refused.insert(format!("{} <- {}: {why}", a.key, b.key));
                        }
                    }
                }
            }
        }
        // the probe, in each scheme on the first base (by `PAIRS`) it states the home alone on:
        // a surface's sink is a location of each scheme, which no pair of presets may move in one
        if let Some(probe) = &row.probe {
            let probe = to_json(probe);
            let mut on: Vec<&'static str> = Vec::new();
            for name in PAIRS.iter().flat_map(|(a, b)| [*a, *b]) {
                if !on.contains(&name) {
                    on.push(name);
                }
            }
            for scheme in 0..SCHEMES.len() {
                let mut candidates: Vec<&Base> = Vec::new();
                for name in &on {
                    candidates.push(get(name, scheme)?);
                }
                let tried = candidates.into_iter().find_map(|a| {
                    match splice(&m, home, a, Err(&probe), &near) {
                        Ok(done) => Some((a, done)),
                        Err(why) => {
                            refused.insert(format!("{} <- probe: {why}", a.key));
                            None
                        }
                    }
                });
                if let Some((a, done)) = tried {
                    run(a, done, format!("{} <- probe [{}]", a.key, a.combo.label()))?;
                    splices += 1;
                }
            }
        }
        if splices == 0 && !no_route {
            unexercised.push(format!("{home}: {refused:?}"));
        }
        if splices > 0 && no_route {
            problems.push(format!(
                "{home} is in NO_ROUTE, yet {splices} splices state it"
            ));
        }
        // a NO_ROUTE home must be one every bundled preset states alike: a pair that differs
        // there could only be spliced by the whole chrome, which other homes' moves may refuse
        for pair in differs {
            problems.push(format!(
                "{home} is in NO_ROUTE, yet {pair} state it otherwise; refused: {refused:?}"
            ));
        }
        for ((loc, sink), hit) in moved {
            if !hit {
                problems.push(format!(
                    "{home} did not move its declared sink {loc}:{sink} under any of its {splices} splices"
                ));
            }
        }
    }
    assert!(
        problems.is_empty() && unexercised.is_empty(),
        "{} findings:\n{}\n{} rows no splice states alone; give each a `probe` in mapping.toml:\n{}",
        problems.len(),
        problems.join("\n"),
        unexercised.len(),
        unexercised.join("\n")
    );
    Ok(())
}

/// The home a carried part's rows start from: `None` for the central panel, which no part of the
/// model styles.
fn carried_home(part: crate::shadow::carrier::Part) -> Option<&'static str> {
    use crate::shadow::carrier::Part;
    Some(match part {
        Part::Window => "window.frame(normal)",
        Part::Menu => "menu.panel(NONE)",
        Part::ComboBoxList => "combo_box.list(NONE)",
        Part::Tooltip => "tooltip.panel",
        Part::Popover => "popover.panel",
        Part::Dialog => "dialog.panel",
        Part::Card => "card.container(NONE)",
        Part::Sidebar => "sidebar.container(NONE)",
        Part::Toolbar => "toolbar.bar(NONE)",
        Part::StatusBar => "status_bar.bar",
        Part::GroupBox => "group_box.container(NONE)",
        Part::CentralPanel => return None,
    })
}

/// A place a sink names: `(scope, surface, path)`.
type Place = (Option<&'static str>, Option<&'static str>, &'static str);

/// The frames a carry of `part`, its lines drawn by the plugin or not, is written into
/// (`style::compile_from`), each place named by `base` for the base style's frame (the window's
/// shadow, `base[0]`, the popups', `base[1]`), by `base` in the `combo_box.list` scope for the
/// open list's cell and in the `menu` scope for the menu's where the plugin draws its lines
/// (`Carriers::carry_popup`), and by `surface` for every surface frame of the part; a bar's frames
/// whether they draw their lines or not (`style::frames::lines_drawn` reads the bar's source).
fn frames_of(
    (part, lines): (crate::shadow::carrier::Part, bool),
    base: [&'static str; 2],
    surface_path: &'static str,
) -> Vec<Place> {
    use crate::shadow::carrier::Part;
    let mut at = Vec::new();
    match (part, lines) {
        (Part::Window, false) => at.push((None, None, base[0])),
        (Part::Menu | Part::Popover, false) => at.push((None, None, base[1])),
        (Part::Menu, true) => at.push((Some("menu"), None, base[1])),
        (Part::ComboBoxList, _) => at.push((Some("combo_box.list"), None, base[1])),
        _ => {}
    }
    let bar = matches!(part, Part::Toolbar | Part::StatusBar);
    for surface in Surface::all() {
        if Part::of_surface(*surface) == part && (bar || Part::lines_drawn(*surface) == lines) {
            at.push((None, Some(surface.key()), surface_path));
        }
    }
    at
}

/// Where a carry holds its carrier's blur ([`frames_of`]).
fn carried_at(carry: (crate::shadow::carrier::Part, bool)) -> Vec<Place> {
    frames_of(
        carry,
        ["visuals.window_shadow.blur", "visuals.popup_shadow.blur"],
        "shadow.blur",
    )
}

/// The rows that feed a carry's line path (`shadow::carrier::Entry::path`, `FramePath::of`):
/// its part's corners, and every row with a sink at the width of the line of the first frame
/// the carry is written into, the one its entry is made for (`Carriers::carry` hands a later
/// frame of the part the carrier it gave the first; the base style's frames and the open list's
/// cell's take `visuals.window_stroke`).
fn path_rows(m: &Manifest, carry: (crate::shadow::carrier::Part, bool)) -> BTreeSet<String> {
    let at: Vec<Place> = frames_of(
        carry,
        ["visuals.window_stroke.width", "visuals.window_stroke.width"],
        "stroke.width",
    )
    .into_iter()
    .take(1)
    .collect();
    let mut rows: BTreeSet<String> = carried_home(carry.0)
        .map(|home| format!("{home}.corners"))
        .into_iter()
        .collect();
    for (home, row) in &m.rows {
        let feeds = row.sinks.iter().any(|s| {
            at.iter().any(|(scope, surface, path)| {
                s.path == *path && s.scope.as_deref() == *scope && s.surface.as_deref() == *surface
            })
        });
        if feeds {
            rows.insert(home.clone());
        }
    }
    rows.retain(|home| {
        m.rows
            .get(home)
            .is_some_and(|row| row.verdict != Verdict::Unmappable)
    });
    rows
}

/// Review AR MINOR 4: under `layout.raster_rule` `QtRaster` a carried part's line path
/// (`shadow::carrier::Entry::path`) decides whether two carries that start from one carrier are
/// alike, so a row feeding it ([`path_rows`]: the part's corners, the width of its frame's line)
/// can raise a later carry's blur under a splice no pair of presets happens to make. For every
/// bundled preset, in each compiled theme, where two or more carries start from one carrier and
/// one of them lays its line on a path (`Carriers::shared`), every row feeding the path of a
/// carry or of one before it declares a `when` sink at that carry's blur.
///
/// Its limits: it checks only the carriers a bundled preset shares, with a line on a path, in
/// the compiled themes it builds; a part another preset or a user's theme would share (a dialog's
/// or a popover's carrier where no bundled preset shares it) is not reached. The rows it finds
/// are a part's corners and the width of its frame's line ([`path_rows`]); `FramePath::of` also
/// reads the line's `stroke_inset`, which it does not follow (no mapping row feeds one).
#[test]
fn t2_a_frame_path_row_declares_the_blur_of_each_carrier_it_shares() -> Result<(), String> {
    let m = Manifest::load();
    let mut missing = BTreeSet::new();
    let mut groups = 0_usize;
    for preset in Preset::ALL {
        let atlas = crate::install_tests::theme_atlas(&native_theme::Theme::preset(*preset))
            .map_err(|e| format!("{preset:?}: {e:?}"))?;
        for (theme, active) in [Theme::Light, Theme::Dark]
            .into_iter()
            .flat_map(|theme| [(theme, true), (theme, false)])
        {
            for group in atlas.scheme_in(theme, active).carriers.shared() {
                if !group.iter().any(|(_, path)| *path) {
                    continue;
                }
                groups += 1;
                // a later carry's blur turns on its own path and on every earlier one's
                let mut homes = BTreeSet::new();
                for (at_index, (carry, _)) in group.iter().enumerate() {
                    homes.extend(path_rows(&m, *carry));
                    if at_index == 0 {
                        continue;
                    }
                    let later = carry;
                    let at = carried_at(*later);
                    for home in &homes {
                        let Some(row) = m.rows.get(home) else {
                            continue;
                        };
                        let declared = row.sinks.iter().any(|s| {
                            s.when.is_some()
                                && at.iter().any(|(scope, surface, path)| {
                                    s.path == *path
                                        && s.scope.as_deref() == *scope
                                        && s.surface.as_deref() == *surface
                                })
                        });
                        if !declared {
                            missing.insert(format!(
                                "{home}: {later:?} at {at:?} of {group:?} ({preset:?})"
                            ));
                        }
                    }
                }
            }
        }
    }
    println!("{groups} shared carriers with a path");
    assert!(
        missing.is_empty(),
        "{} rows declare no `when` sink at a carrier they share:\n{}",
        missing.len(),
        missing.into_iter().collect::<Vec<_>>().join("\n")
    );
    Ok(())
}
