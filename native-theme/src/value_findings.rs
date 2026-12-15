//! The comparing test of the value findings (KDE spec §5 item 2): every
//! `[[entry]]` of `docs/value-findings.toml` is compared with the value its
//! preset resolves to, in its scheme and context; the open entries are
//! printed, and the test fails for each open entry whose `release` is not
//! later than this crate's version (`CARGO_PKG_VERSION`; a pre-release counts
//! as its release).
//!
//! The list is read from the workspace's root; a missing file holds no
//! entries. The environment variable `NATIVE_THEME_VALUE_FINDINGS` names
//! another file in its place, a list being written for instance:
//!
//! ```text
//! NATIVE_THEME_VALUE_FINDINGS=/tmp/value-findings.toml \
//!     cargo nextest run -p native-theme --features kde,toml value_findings --no-capture
//! ```
//!
//! The list's conventions are those of its header:
//!
//! - `at`: a global's or a static part's property as the serialised theme
//!   names it (`colors.window.border`, `tooltip.panel.stroke.color`); a ruled
//!   part's as `<widget>.<part>(<query>).<property>`, the query its states
//!   (`NONE`, `HOVER|CHECKED`) and after `; ` its axes (`size`, `surface`,
//!   `position`, `orientation`, `variant`, `shape`, `alternate`, each
//!   `name=Value`); the window's as `window.<frame|title_bar|title>(<state>)`,
//!   the state `normal`, `maximized`, `tiled` (every edge) or `fullscreen`; an
//!   item of a list by its index (`min_size[1]`). A ruled part is compared as
//!   its getter returns it for the query.
//! - `value`: the serialised form's spelling. A colour is compared by its
//!   8-bit sRGB value, a number to f32's precision (`1e-4` of it, at least
//!   `1e-4`); `"unstated"` is a value the theme leaves unstated: `null`, a
//!   property a part does not state, or a [`RequiredValue`] the theme does
//!   not state. In a table a key the entry leaves out must be `null` in the
//!   theme.
//! - `context`: the `ThemeContext` fields that differ from the scheme's
//!   default, and `reader_fixture`: a file of `tests/fixtures/kde/` read
//!   through the KDE reader in place of the preset (Linux and feature `kde`;
//!   elsewhere the entry cannot be resolved).
//! - `test`: the entry is held by another test, which this one does not run.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::Value as Json;

use crate::color::Color;
use crate::preset::{Preset, Theme};
use crate::query::{
    ButtonKind, ButtonQuery, InputQuery, InputVariant, ListKind, ListQuery, Scheme, StyleQuery,
    TabQuery, TabVariant, ThemeContext, WidgetState,
};
use crate::required::RequiredValue;
use crate::roles::StatusKind;
use crate::widgets::ResolvedTheme;
use crate::window::{EdgeFlags, WindowState};

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

/// The variable that names a list in place of the workspace's.
const LIST_VARIABLE: &str = "NATIVE_THEME_VALUE_FINDINGS";

/// The relative error two numbers may differ by: f32's precision, with room
/// for a number the list computed in f64 and the preset in f32.
const NUMBER_TOLERANCE: f64 = 1e-4;

/// The list: its entries and the rows that get no value.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct Findings {
    #[serde(default)]
    entry: Vec<Entry>,
    #[serde(default)]
    not_taken: Vec<NotTaken>,
}

/// One final value of a preset.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    row: String,
    release: String,
    preset: String,
    scheme: String,
    at: String,
    value: toml::Value,
    #[serde(rename = "source")]
    _source: String,
    #[serde(default)]
    context: toml::Table,
    #[serde(default)]
    test: Option<String>,
}

/// A row that gets no value.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct NotTaken {
    #[serde(rename = "row")]
    _row: String,
    #[serde(rename = "reason")]
    _reason: String,
}

/// How an entry compares.
#[derive(Debug, PartialEq)]
enum Outcome {
    /// The theme holds the entry's value.
    Match,
    /// Another test holds it: that test's name.
    Held(String),
    /// The theme holds another value: what it holds.
    Mismatch(String),
    /// The entry's theme or place cannot be found: why.
    Unresolved(String),
}

/// The list at `path`; a missing file holds no entries.
fn read_findings(path: &Path) -> TestResult<Findings> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(toml::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Findings::default()),
        Err(e) => Err(format!("{}: {e}", path.display()).into()),
    }
}

/// The list this test reads: [`LIST_VARIABLE`]'s file, else the workspace's.
fn list_path() -> PathBuf {
    std::env::var_os(LIST_VARIABLE).map_or_else(
        || Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/value-findings.toml"),
        PathBuf::from,
    )
}

/// A release's number, `major.minor.patch`; a pre-release is its release.
fn release_number(text: &str) -> Result<[u64; 3], String> {
    let release = text.split_once('-').map_or(text, |(release, _)| release);
    let parts: Vec<u64> = release
        .split('.')
        .map(str::parse)
        .collect::<Result<_, _>>()
        .map_err(|_| format!("`{text}` is no release"))?;
    <[u64; 3]>::try_from(parts).map_err(|_| format!("`{text}` is no release"))
}

/// Whether an open entry of `release` fails the test at `version`.
fn due(release: &str, version: &str) -> Result<bool, String> {
    Ok(release_number(release)? <= release_number(version)?)
}

/// Resolved themes by their preset, scheme and context, with their
/// serialised form.
#[derive(Default)]
struct Themes(BTreeMap<String, (ResolvedTheme, Json)>);

impl Themes {
    /// The theme of `entry`, resolved.
    fn of(&mut self, entry: &Entry) -> Result<&(ResolvedTheme, Json), String> {
        let key = format!("{}|{}|{:?}", entry.preset, entry.scheme, entry.context);
        if !self.0.contains_key(&key) {
            let resolved = resolve(entry)?;
            let json = serde_json::to_value(&resolved).map_err(|e| e.to_string())?;
            self.0.insert(key.clone(), (resolved, json));
        }
        self.0
            .get(&key)
            .ok_or_else(|| "a theme just resolved".to_owned())
    }
}

/// `entry`'s preset, or its reader fixture, resolved in its scheme and
/// context.
fn resolve(entry: &Entry) -> Result<ResolvedTheme, String> {
    let scheme = match entry.scheme.as_str() {
        "light" => Scheme::Light,
        "dark" => Scheme::Dark,
        other => return Err(format!("no scheme `{other}`")),
    };
    let mut overrides = entry.context.clone();
    let (theme, base) = match overrides.remove("reader_fixture") {
        Some(fixture) => {
            let name = fixture
                .as_str()
                .ok_or("`reader_fixture` is a file's name")?;
            let theme = reader_fixture(name)?;
            let base = theme.context().clone();
            (theme, base)
        }
        None => {
            let preset = Preset::from_name(&entry.preset)
                .ok_or_else(|| format!("no preset `{}`", entry.preset))?;
            let base = match scheme {
                Scheme::Dark => ThemeContext::dark(),
                _ => ThemeContext::light(),
            };
            (Theme::preset(preset), base)
        }
    };
    let mut context = serde_json::to_value(base).map_err(|e| e.to_string())?;
    let fields = context.as_object_mut().ok_or("a context is no table")?;
    fields.insert(
        "scheme".to_owned(),
        serde_json::to_value(scheme).map_err(|e| e.to_string())?,
    );
    for (field, value) in overrides {
        fields.insert(
            field,
            serde_json::to_value(value).map_err(|e| e.to_string())?,
        );
    }
    let context: ThemeContext =
        serde_json::from_value(context).map_err(|e| format!("context: {e}"))?;
    Ok(theme.resolve(&context))
}

/// The theme the KDE reader reads from the fixture `name`.
#[cfg(all(target_os = "linux", feature = "kde"))]
fn reader_fixture(name: &str) -> Result<Theme, String> {
    let wanted = format!("KDE: {name}");
    crate::reader::cases::kde_themes(&crate::reader::cases::kde_fixtures())
        .map_err(|e| e.to_string())?
        .into_iter()
        .find_map(|(case, theme)| (case == wanted).then_some(theme))
        .ok_or_else(|| format!("no KDE fixture `{name}`"))
}

/// The theme the KDE reader reads from the fixture `name`.
#[cfg(not(all(target_os = "linux", feature = "kde")))]
fn reader_fixture(name: &str) -> Result<Theme, String> {
    Err(format!(
        "the reader fixture `{name}` needs the KDE reader (Linux, feature `kde`)"
    ))
}

/// One step of an `at` path: a name, a query in brackets, indices.
#[derive(Debug, PartialEq)]
struct Segment<'a> {
    name: &'a str,
    call: Option<&'a str>,
    indices: Vec<usize>,
}

/// `at` cut at its dots outside brackets.
fn segments(at: &str) -> Result<Vec<Segment<'_>>, String> {
    let mut pieces = Vec::new();
    let mut depth = 0_u32;
    let mut start = 0;
    for (index, c) in at.char_indices() {
        match c {
            '(' => depth = depth.saturating_add(1),
            ')' => depth = depth.checked_sub(1).ok_or("a `)` without its `(`")?,
            '.' if depth == 0 => {
                pieces.push(at.get(start..index).ok_or("a cut inside a character")?);
                start = index.saturating_add(1);
            }
            _ => {}
        }
    }
    if depth != 0 {
        return Err("a `(` without its `)`".to_owned());
    }
    pieces.push(at.get(start..).ok_or("a cut inside a character")?);
    pieces.into_iter().map(segment).collect()
}

/// One piece of a path: `name`, `name(query)`, `name[0]`, `name(query)[0]`.
fn segment(piece: &str) -> Result<Segment<'_>, String> {
    let name_end = piece.find(['(', '[']).unwrap_or(piece.len());
    let name = piece.get(..name_end).unwrap_or_default();
    if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return Err(format!("`{piece}` is no field"));
    }
    let mut rest = piece.get(name_end..).unwrap_or_default();
    let mut call = None;
    if let Some(inner) = rest.strip_prefix('(') {
        let close = inner.find(')').ok_or("a `(` without its `)`")?;
        call = inner.get(..close);
        rest = inner.get(close.saturating_add(1)..).unwrap_or_default();
    }
    let mut indices = Vec::new();
    while let Some(inner) = rest.strip_prefix('[') {
        let close = inner.find(']').ok_or("a `[` without its `]`")?;
        let index = inner
            .get(..close)
            .and_then(|digits| digits.parse().ok())
            .ok_or_else(|| format!("`{piece}`: an index is a number"))?;
        indices.push(index);
        rest = inner.get(close.saturating_add(1)..).unwrap_or_default();
    }
    if !rest.is_empty() {
        return Err(format!("`{piece}`: `{rest}` after the field"));
    }
    Ok(Segment {
        name,
        call,
        indices,
    })
}

/// A ruled part's query, parsed.
#[derive(Default)]
struct Query<'a> {
    state: WidgetState,
    axes: serde_json::Map<String, Json>,
    variant: Option<&'a str>,
    shape: Option<&'a str>,
    alternate: Option<&'a str>,
}

/// `Value` of a query, as its type's serialised name: `ExtraLarge` is
/// `extra_large`.
fn snake(value: &str) -> String {
    let mut out = String::new();
    for (index, c) in value.char_indices() {
        if c.is_ascii_uppercase() && index > 0 {
            out.push('_');
        }
        out.push(c.to_ascii_lowercase());
    }
    out
}

/// `value` read as a `T` by its serialised name.
fn named<T: DeserializeOwned>(axis: &str, value: &str) -> Result<T, String> {
    serde_json::from_value(Json::String(snake(value)))
        .map_err(|_| format!("`{value}` is no value of the axis `{axis}`"))
}

impl<'a> Query<'a> {
    fn parse(text: &'a str) -> Result<Self, String> {
        let (states, axes) = match text.split_once("; ") {
            Some((states, axes)) => (states, Some(axes)),
            None => (text, None),
        };
        let mut query = Self::default();
        if states != "NONE" {
            let names: Vec<Json> = states
                .split('|')
                .map(|name| Json::String(name.to_ascii_lowercase()))
                .collect();
            query.state = serde_json::from_value(Json::Array(names))
                .map_err(|e| format!("states `{states}`: {e}"))?;
        }
        for axis in axes.into_iter().flat_map(|axes| axes.split(", ")) {
            let (name, value) = axis
                .split_once('=')
                .ok_or_else(|| format!("an axis is `<name>=<value>`, not `{axis}`"))?;
            match name {
                "size" | "surface" | "position" | "orientation" => {
                    query
                        .axes
                        .insert(name.to_owned(), Json::String(snake(value)));
                }
                "variant" => query.variant = Some(value),
                "shape" => query.shape = Some(value),
                "alternate" => query.alternate = Some(value),
                other => return Err(format!("no query axis `{other}`")),
            }
        }
        Ok(query)
    }

    fn base<V: Default>(&self) -> Result<StyleQuery<V>, String> {
        let mut query = StyleQuery::new(self.state);
        for (axis, value) in &self.axes {
            let value = value.as_str().unwrap_or_default();
            query = match axis.as_str() {
                "size" => query.size(named(axis, value)?),
                "surface" => query.surface(named(axis, value)?),
                "position" => query.position(named(axis, value)?),
                _ => query.orientation(named(axis, value)?),
            };
        }
        Ok(query)
    }

    fn style(&self) -> Result<StyleQuery, String> {
        if self.variant.is_some() || self.shape.is_some() || self.alternate.is_some() {
            return Err("the widget's query has no variant axis".to_owned());
        }
        self.base()
    }

    fn button(&self) -> Result<ButtonQuery, String> {
        if self.alternate.is_some() {
            return Err("a button's query has no axis `alternate`".to_owned());
        }
        let mut kind = ButtonKind::default();
        if let Some(variant) = self.variant {
            kind.variant = named("variant", variant)?;
        }
        if let Some(shape) = self.shape {
            kind.shape = named("shape", shape)?;
        }
        Ok(self.base()?.variant(kind))
    }

    fn input(&self) -> Result<InputQuery, String> {
        if self.shape.is_some() || self.alternate.is_some() {
            return Err("an input's query has no axis but `variant`".to_owned());
        }
        let variant: InputVariant = match self.variant {
            Some(variant) => named("variant", variant)?,
            None => InputVariant::default(),
        };
        Ok(self.base()?.variant(variant))
    }

    fn list(&self) -> Result<ListQuery, String> {
        if self.shape.is_some() {
            return Err("a list's query has no axis `shape`".to_owned());
        }
        let mut kind = ListKind::default();
        if let Some(variant) = self.variant {
            kind.variant = named("variant", variant)?;
        }
        if let Some(alternate) = self.alternate {
            kind.alternate = alternate
                .parse()
                .map_err(|_| format!("`{alternate}` is no value of the axis `alternate`"))?;
        }
        Ok(self.base()?.variant(kind))
    }

    fn tab(&self) -> Result<TabQuery, String> {
        if self.shape.is_some() || self.alternate.is_some() {
            return Err("a tab's query has no axis but `variant`".to_owned());
        }
        let variant: TabVariant = match self.variant {
            Some(variant) => named("variant", variant)?,
            None => TabVariant::default(),
        };
        Ok(self.base()?.variant(variant))
    }
}

/// `value` serialised.
fn json<T: serde::Serialize>(value: T) -> Result<Json, String> {
    serde_json::to_value(value).map_err(|e| e.to_string())
}

/// The serialised style of `widget`'s ruled part `part` for `query`, as its
/// getter returns it.
fn ruled(theme: &ResolvedTheme, widget: &str, part: &str, query: &str) -> Result<Json, String> {
    let q = Query::parse(query)?;
    match (widget, part) {
        ("button", "body") => json(theme.button.body(q.button()?)),
        ("button", "label") => json(theme.button.label(q.button()?)),
        ("button", "icon") => json(theme.button.icon(q.button()?)),
        ("checkbox", "indicator") => json(theme.checkbox.indicator(q.style()?)),
        ("checkbox", "checkmark") => json(theme.checkbox.checkmark(q.style()?)),
        ("checkbox", "label") => json(theme.checkbox.label(q.style()?)),
        ("radio", "indicator") => json(theme.radio.indicator(q.style()?)),
        ("radio", "dot") => json(theme.radio.dot(q.style()?)),
        ("radio", "label") => json(theme.radio.label(q.style()?)),
        ("scrollbar", "track") => json(theme.scrollbar.track(q.style()?)),
        ("scrollbar", "thumb") => json(theme.scrollbar.thumb(q.style()?)),
        ("list", "container") => json(theme.list.container(q.list()?)),
        ("list", "row") => json(theme.list.row(q.list()?)),
        ("list", "highlight") => json(theme.list.highlight(q.list()?)),
        ("list", "item_label") => json(theme.list.item_label(q.list()?)),
        ("list", "header") => json(theme.list.header(q.list()?)),
        ("list", "header_label") => json(theme.list.header_label(q.list()?)),
        ("list", "header_separator") => json(theme.list.header_separator(q.list()?)),
        ("input", "field") => json(theme.input.field(q.input()?)),
        ("input", "text") => json(theme.input.text(q.input()?)),
        ("input", "placeholder") => json(theme.input.placeholder(q.input()?)),
        ("input", "helper_text") => json(theme.input.helper_text(q.input()?)),
        ("text_area", "field") => json(theme.text_area.field(q.input()?)),
        ("text_area", "text") => json(theme.text_area.text(q.input()?)),
        ("text_area", "placeholder") => json(theme.text_area.placeholder(q.input()?)),
        ("text_area", "helper_text") => json(theme.text_area.helper_text(q.input()?)),
        ("link", "container") => json(theme.link.container(q.style()?)),
        ("link", "label") => json(theme.link.label(q.style()?)),
        ("slider", "track") => json(theme.slider.track(q.style()?)),
        ("slider", "active_track") => json(theme.slider.active_track(q.style()?)),
        ("slider", "thumb") => json(theme.slider.thumb(q.style()?)),
        ("slider", "tick") => json(theme.slider.tick(q.style()?)),
        ("progress_bar", "track") => json(theme.progress_bar.track(q.style()?)),
        ("progress_bar", "fill") => json(theme.progress_bar.fill(q.style()?)),
        ("splitter", "handle") => json(theme.splitter.handle(q.style()?)),
        ("tab", "bar") => json(theme.tab.bar(q.tab()?)),
        ("tab", "tab") => json(theme.tab.tab(q.tab()?)),
        ("tab", "label") => json(theme.tab.label(q.tab()?)),
        ("tab", "indicator") => json(theme.tab.indicator(q.tab()?)),
        ("tab", "close_button") => json(theme.tab.close_button(q.tab()?)),
        ("tab", "close_icon") => json(theme.tab.close_icon(q.tab()?)),
        ("menu", "panel") => json(theme.menu.panel(q.style()?)),
        ("menu", "item") => json(theme.menu.item(q.style()?)),
        ("menu", "item_label") => json(theme.menu.item_label(q.style()?)),
        ("menu", "shortcut") => json(theme.menu.shortcut(q.style()?)),
        ("menu", "icon") => json(theme.menu.icon(q.style()?)),
        ("menu", "submenu_arrow") => json(theme.menu.submenu_arrow(q.style()?)),
        ("menu", "separator") => json(theme.menu.separator(q.style()?)),
        ("menu_bar", "bar") => json(theme.menu_bar.bar(q.style()?)),
        ("menu_bar", "item") => json(theme.menu_bar.item(q.style()?)),
        ("menu_bar", "item_label") => json(theme.menu_bar.item_label(q.style()?)),
        ("sidebar", "container") => json(theme.sidebar.container(q.style()?)),
        ("sidebar", "item") => json(theme.sidebar.item(q.style()?)),
        ("sidebar", "item_label") => json(theme.sidebar.item_label(q.style()?)),
        ("sidebar", "item_icon") => json(theme.sidebar.item_icon(q.style()?)),
        ("sidebar", "section_header") => json(theme.sidebar.section_header(q.style()?)),
        ("toolbar", "bar") => json(theme.toolbar.bar(q.style()?)),
        ("toolbar", "button") => json(theme.toolbar.button(q.style()?)),
        ("toolbar", "button_label") => json(theme.toolbar.button_label(q.style()?)),
        ("toolbar", "button_icon") => json(theme.toolbar.button_icon(q.style()?)),
        ("toolbar", "separator") => json(theme.toolbar.separator(q.style()?)),
        ("switch", "track") => json(theme.switch.track(q.style()?)),
        ("switch", "thumb") => json(theme.switch.thumb(q.style()?)),
        ("switch", "label") => json(theme.switch.label(q.style()?)),
        ("combo_box", "field") => json(theme.combo_box.field(q.style()?)),
        ("combo_box", "label") => json(theme.combo_box.label(q.style()?)),
        ("combo_box", "list") => json(theme.combo_box.list(q.style()?)),
        ("combo_box", "chevron") => json(theme.combo_box.chevron(q.style()?)),
        ("segmented_control", "track") => json(theme.segmented_control.track(q.style()?)),
        ("segmented_control", "segment") => json(theme.segmented_control.segment(q.style()?)),
        ("segmented_control", "label") => json(theme.segmented_control.label(q.style()?)),
        ("segmented_control", "separator") => json(theme.segmented_control.separator(q.style()?)),
        ("card", "container") => json(theme.card.container(q.style()?)),
        ("expander", "container") => json(theme.expander.container(q.style()?)),
        ("expander", "header") => json(theme.expander.header(q.style()?)),
        ("expander", "header_label") => json(theme.expander.header_label(q.style()?)),
        ("expander", "arrow") => json(theme.expander.arrow(q.style()?)),
        _ => Err(format!("`{widget}.{part}` is no ruled part")),
    }
}

/// The serialised style of the window's `getter` in `state`.
fn window(theme: &ResolvedTheme, getter: &str, state: &str) -> Result<Json, String> {
    let state = match state {
        "normal" => WindowState::default(),
        "maximized" => WindowState {
            maximized: true,
            ..WindowState::default()
        },
        "fullscreen" => WindowState {
            fullscreen: true,
            ..WindowState::default()
        },
        "tiled" => WindowState {
            tiled: EdgeFlags::ALL,
            ..WindowState::default()
        },
        other => return Err(format!("no window state `{other}`")),
    };
    match getter {
        "frame" => json(theme.window.frame(state)),
        "title_bar" => json(theme.window.title_bar(state)),
        "title" => json(theme.window.title(state)),
        other => Err(format!("`window.{other}` is no getter of the window")),
    }
}

/// The names a style, a side list or a size pair leaves out where it does
/// not state them; any other name missing from the serialised theme is no
/// field of it.
const MAY_BE_UNSTATED: [&str; 35] = [
    "fill",
    "stroke",
    "corners",
    "shadows",
    "opacity",
    "transform",
    "padding",
    "margin",
    "min_size",
    "max_size",
    "focus",
    "ripple",
    "transition",
    "cursor",
    "family",
    "color",
    "size_px",
    "defined_size",
    "weight",
    "style",
    "width",
    "line_height",
    "letter_spacing",
    "optical_size",
    "decoration",
    "blend_mode",
    "size",
    "rendering_mode",
    "stroke_width",
    "top",
    "right",
    "bottom",
    "left",
    "px",
    "pt",
];

/// What a path finds.
#[derive(Debug)]
enum Found<'a> {
    /// The value there; `None` where it is unstated.
    Value(Option<&'a Json>),
    /// A value the path cannot go into (a `"none"` stroke whose colour is
    /// asked): that value.
    Shape(&'a Json),
}

/// The value at `path` from `root`.
fn walk<'a>(root: &'a Json, path: &[Segment<'_>]) -> Result<Found<'a>, String> {
    let mut value = root;
    for segment in path {
        if segment.call.is_some() {
            return Err(format!("`{}(…)` is no ruled part here", segment.name));
        }
        if value.is_null() {
            return Ok(Found::Value(None));
        }
        let Some(fields) = value.as_object() else {
            return Ok(Found::Shape(value));
        };
        let Some(field) = fields.get(segment.name) else {
            return if MAY_BE_UNSTATED.contains(&segment.name) {
                Ok(Found::Value(None))
            } else {
                Err(format!("no field `{}`", segment.name))
            };
        };
        value = field;
        for index in &segment.indices {
            if value.is_null() {
                return Ok(Found::Value(None));
            }
            let Some(items) = value.as_array() else {
                return Ok(Found::Shape(value));
            };
            value = items
                .get(*index)
                .ok_or_else(|| format!("`{}` has no item {index}", segment.name))?;
        }
    }
    Ok(Found::Value(Some(value)))
}

/// The value `at` names in `theme` (serialised as `root`).
fn value_at<'a>(
    theme: &ResolvedTheme,
    root: &'a Json,
    at: &str,
    style: &'a mut Json,
) -> Result<Found<'a>, String> {
    let path = segments(at)?;
    let (first, second) = match path.as_slice() {
        [first, second, ..] => (first, second),
        _ => return walk(root, &path),
    };
    let Some(query) = second.call else {
        return walk(root, &path);
    };
    if first.call.is_some() || !first.indices.is_empty() || !second.indices.is_empty() {
        return Err(format!(
            "`{at}`: a part's path is `<widget>.<part>(<query>)`"
        ));
    }
    *style = if first.name == "window" {
        window(theme, second.name, query)?
    } else {
        ruled(theme, first.name, second.name, query)?
    };
    let style: &'a Json = style;
    walk(style, path.get(2..).unwrap_or_default())
}

/// The [`RequiredValue`] at `at`, where it is one.
fn required(at: &str) -> Option<RequiredValue> {
    Some(match at {
        "spinner.stroke_width" => RequiredValue::SpinnerStrokeWidth,
        "spinner.min_diameter" => RequiredValue::SpinnerMinDiameter,
        "colors.error.foreground" => RequiredValue::StatusForeground(StatusKind::Error),
        "colors.warning.foreground" => RequiredValue::StatusForeground(StatusKind::Warning),
        "colors.success.foreground" => RequiredValue::StatusForeground(StatusKind::Success),
        "colors.info.foreground" => RequiredValue::StatusForeground(StatusKind::Information),
        _ => return None,
    })
}

/// Whether `expected`, a value of the list, is `found`, a value of the
/// serialised theme (`None`: unstated).
fn same(expected: &toml::Value, found: Option<&Json>) -> bool {
    let found = found.filter(|value| !value.is_null());
    match (expected, found) {
        (toml::Value::String(text), None) => text == "unstated",
        (_, None) => false,
        (toml::Value::String(text), Some(Json::String(found))) => {
            match (text.parse::<Color>(), found.parse::<Color>()) {
                (Ok(a), Ok(b)) => a.to_srgb8() == b.to_srgb8(),
                _ => text == found,
            }
        }
        (toml::Value::Integer(a), Some(Json::Number(b))) => {
            b.as_f64().is_some_and(|b| close(*a as f64, b))
        }
        (toml::Value::Float(a), Some(Json::Number(b))) => b.as_f64().is_some_and(|b| close(*a, b)),
        (toml::Value::Boolean(a), Some(Json::Bool(b))) => a == b,
        (toml::Value::Array(a), Some(Json::Array(b))) => {
            a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same(a, Some(b)))
        }
        (toml::Value::Table(a), Some(Json::Object(b))) => {
            a.iter().all(|(key, a)| same(a, b.get(key)))
                && b.iter().all(|(key, b)| a.contains_key(key) || b.is_null())
        }
        _ => false,
    }
}

/// Whether two numbers are equal to [`NUMBER_TOLERANCE`].
fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= NUMBER_TOLERANCE * a.abs().max(1.0)
}

/// How `entry` compares with its theme.
fn check(entry: &Entry, themes: &mut Themes) -> Outcome {
    if let Some(test) = &entry.test {
        return Outcome::Held(test.clone());
    }
    let (theme, root) = match themes.of(entry) {
        Ok(found) => found,
        Err(e) => return Outcome::Unresolved(e),
    };
    if entry.value.as_str() == Some("unstated")
        && let Some(value) = required(&entry.at)
    {
        return if theme.states(value) {
            Outcome::Mismatch(format!("{value:?} is stated"))
        } else {
            Outcome::Match
        };
    }
    let mut style = Json::Null;
    match value_at(theme, root, &entry.at, &mut style) {
        Ok(Found::Value(found)) if same(&entry.value, found) => Outcome::Match,
        Ok(Found::Value(Some(found))) => Outcome::Mismatch(found.to_string()),
        Ok(Found::Value(None)) => Outcome::Mismatch("unstated".to_owned()),
        Ok(Found::Shape(found)) => Outcome::Mismatch(format!("{found} (no further field)")),
        Err(e) => Outcome::Unresolved(e),
    }
}

/// What the comparison of a list found.
#[derive(Debug, Default)]
struct Report {
    matched: usize,
    held: usize,
    /// Each open entry: its line.
    open: Vec<String>,
    /// The `at` of each entry that cannot be resolved, and why.
    unresolved: Vec<String>,
    /// The open entries that fail at the version compared.
    due: Vec<String>,
}

/// Every entry of `findings` compared, at the crate version `version`.
fn compare(findings: &Findings, version: &str) -> Result<(Report, Vec<Outcome>), String> {
    let mut themes = Themes::default();
    let mut report = Report::default();
    let mut outcomes = Vec::new();
    for entry in &findings.entry {
        let outcome = check(entry, &mut themes);
        match &outcome {
            Outcome::Match => report.matched = report.matched.saturating_add(1),
            Outcome::Held(_) => report.held = report.held.saturating_add(1),
            Outcome::Mismatch(found) | Outcome::Unresolved(found) => {
                let line = format!(
                    "{} ({} {}{}) {}: expected {}, {} {found}",
                    entry.row,
                    entry.preset,
                    entry.scheme,
                    entry
                        .context
                        .iter()
                        .map(|(field, value)| format!(", {field} = {value}"))
                        .collect::<String>(),
                    entry.at,
                    entry.value,
                    if matches!(outcome, Outcome::Mismatch(_)) {
                        "found"
                    } else {
                        "cannot resolve:"
                    },
                );
                if matches!(outcome, Outcome::Unresolved(_)) {
                    report.unresolved.push(format!("{}: {found}", entry.at));
                }
                if due(&entry.release, version)? {
                    report.due.push(line.clone());
                }
                report.open.push(line);
            }
        }
        outcomes.push(outcome);
    }
    Ok((report, outcomes))
}

#[test]
fn the_value_findings_hold() -> TestResult {
    let path = list_path();
    let findings = read_findings(&path)?;
    let version = env!("CARGO_PKG_VERSION");
    let (report, _) = compare(&findings, version)?;
    println!(
        "{}: {} entries, {} not taken; {} match, {} open ({} cannot be resolved), {} held by other tests",
        path.display(),
        findings.entry.len(),
        findings.not_taken.len(),
        report.matched,
        report.open.len(),
        report.unresolved.len(),
        report.held,
    );
    for line in &report.open {
        println!("open: {line}");
    }
    if report.due.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "{} open entries of a release not later than {version}:\n{}",
            report.due.len(),
            report.due.join("\n")
        )
        .into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::query::{ButtonVariant, MotionPreference};

    /// A list file in a folder of its own, removed when dropped.
    struct ListFile(PathBuf);

    impl ListFile {
        fn new(name: &str, text: &str) -> TestResult<Self> {
            let dir = std::env::temp_dir().join(format!(
                "native-theme-value-findings-{name}-{}",
                std::process::id()
            ));
            std::fs::create_dir_all(&dir)?;
            let path = dir.join("value-findings.toml");
            std::fs::write(&path, text)?;
            Ok(Self(path))
        }
    }

    impl Drop for ListFile {
        fn drop(&mut self) {
            if let Some(dir) = self.0.parent() {
                let _ = std::fs::remove_dir_all(dir);
            }
        }
    }

    /// A value of the serialised theme as the list writes it: `"unstated"`
    /// where it is unstated.
    fn written(found: Option<Json>) -> TestResult<toml::Value> {
        Ok(match found.filter(|value| !value.is_null()) {
            Some(value) => toml::Value::try_from(value)?,
            None => toml::Value::String("unstated".to_owned()),
        })
    }

    /// The property `name` of a serialised style.
    fn property(style: Json, name: &str) -> Option<Json> {
        style.get(name).cloned()
    }

    /// An entry of kde-breeze, 0.8.3, in `scheme`.
    fn entry(row: &str, scheme: &str, at: &str, value: toml::Value) -> toml::Table {
        let mut table = toml::Table::new();
        for (key, text) in [
            ("row", row),
            ("release", "0.8.3"),
            ("preset", "kde-breeze"),
            ("scheme", scheme),
            ("at", at),
            ("source", "the test's own"),
        ] {
            table.insert(key.to_owned(), toml::Value::String(text.to_owned()));
        }
        table.insert("value".to_owned(), value);
        table
    }

    fn with(mut table: toml::Table, key: &str, value: toml::Value) -> toml::Table {
        table.insert(key.to_owned(), value);
        table
    }

    fn context(fields: &[(&str, toml::Value)]) -> toml::Value {
        toml::Value::Table(
            fields
                .iter()
                .map(|(key, value)| ((*key).to_owned(), value.clone()))
                .collect(),
        )
    }

    fn breeze(ctx: &ThemeContext) -> ResolvedTheme {
        Theme::preset(Preset::KdeBreeze).resolve(ctx)
    }

    /// The fixture list: every `at` form, a match, a mismatch, an unstated
    /// value either way, a held entry and places that cannot be resolved,
    /// each value taken from the typed theme, not through the path.
    fn fixture() -> TestResult<Vec<(toml::Table, &'static str)>> {
        let light = breeze(&ThemeContext::light());
        let dark = breeze(&ThemeContext::dark());
        let selection = light.colors.selection.background;
        let other = if selection.to_srgb8() == Color::WHITE.to_srgb8() {
            Color::BLACK
        } else {
            Color::WHITE
        };
        let hover_flat = ButtonQuery::new(WidgetState::HOVER).variant(ButtonKind {
            variant: ButtonVariant::Flat,
            ..ButtonKind::default()
        });
        let maximized = WindowState {
            maximized: true,
            ..WindowState::default()
        };
        let mut inactive = ThemeContext::light();
        inactive.window_active = false;
        let mut still = ThemeContext::dark();
        still.motion = MotionPreference::None;
        let inactive_theme = breeze(&inactive);
        let still_theme = breeze(&still);
        let none = StyleQuery::new(WidgetState::NONE);
        let mut list = vec![
            (
                entry(
                    "global",
                    "light",
                    "colors.selection.background",
                    written(Some(json(selection)?))?,
                ),
                "match",
            ),
            (
                entry(
                    "global, dark",
                    "dark",
                    "colors.selection.background",
                    written(Some(json(dark.colors.selection.background)?))?,
                ),
                "match",
            ),
            (
                entry(
                    "mismatch",
                    "light",
                    "colors.selection.background",
                    written(Some(json(other)?))?,
                ),
                "mismatch",
            ),
            (
                entry(
                    "static part",
                    "light",
                    "tooltip.panel.fill",
                    written(property(json(&light.tooltip.panel)?, "fill"))?,
                ),
                "match",
            ),
            (
                entry(
                    "ruled part with axes",
                    "light",
                    "button.body(HOVER; variant=Flat).fill",
                    written(property(json(light.button.body(hover_flat))?, "fill"))?,
                ),
                "match",
            ),
            (
                entry(
                    "two states",
                    "light",
                    "checkbox.indicator(HOVER|CHECKED).stroke",
                    written(property(
                        json(light.checkbox.indicator(StyleQuery::new(
                            WidgetState::HOVER | WidgetState::CHECKED,
                        )))?,
                        "stroke",
                    ))?,
                ),
                "match",
            ),
            (
                entry(
                    "an index",
                    "light",
                    "checkbox.indicator(NONE).min_size[1]",
                    match light.checkbox.indicator(none).min_size[1] {
                        Some(height) => toml::Value::Float(f64::from(height)),
                        None => toml::Value::String("unstated".to_owned()),
                    },
                ),
                "match",
            ),
            (
                entry(
                    "window",
                    "light",
                    "window.frame(maximized).corners",
                    written(property(json(light.window.frame(maximized))?, "corners"))?,
                ),
                "match",
            ),
            (
                with(
                    entry(
                        "inactive window",
                        "light",
                        "window.title_bar(normal).fill",
                        written(property(
                            json(inactive_theme.window.title_bar(WindowState::default()))?,
                            "fill",
                        ))?,
                    ),
                    "context",
                    context(&[("window_active", toml::Value::Boolean(false))]),
                ),
                "match",
            ),
            (
                with(
                    entry(
                        "no motion",
                        "dark",
                        "button.body(NONE).transition",
                        written(property(
                            json(still_theme.button.body(ButtonQuery::new(WidgetState::NONE)))?,
                            "transition",
                        ))?,
                    ),
                    "context",
                    context(&[("motion", toml::Value::String("none".to_owned()))]),
                ),
                "match",
            ),
            (
                entry(
                    "unstated, so",
                    "light",
                    "layout.overscroll",
                    toml::Value::String("unstated".to_owned()),
                ),
                "match",
            ),
            (
                entry(
                    "a property a part leaves unstated",
                    "light",
                    "combo_box.list(NONE).fill",
                    toml::Value::String("unstated".to_owned()),
                ),
                "match",
            ),
            (
                entry(
                    "unstated, but stated",
                    "light",
                    "spinner.stroke_width",
                    toml::Value::String("unstated".to_owned()),
                ),
                "mismatch",
            ),
            (
                with(
                    entry(
                        "held",
                        "light",
                        "prose a test holds",
                        toml::Value::String("anything".to_owned()),
                    ),
                    "test",
                    toml::Value::String("some::other::test".to_owned()),
                ),
                "held",
            ),
            (
                entry(
                    "no such widget",
                    "light",
                    "badge.container(NONE; kind=Information).fill",
                    toml::Value::String("#ffffff".to_owned()),
                ),
                "unresolved",
            ),
            (
                entry(
                    "no such field",
                    "light",
                    "colors.no_such_role",
                    toml::Value::String("#ffffff".to_owned()),
                ),
                "unresolved",
            ),
            (
                entry(
                    "bad syntax",
                    "light",
                    "button.body(NONE.fill",
                    toml::Value::String("#ffffff".to_owned()),
                ),
                "unresolved",
            ),
        ];
        #[cfg(all(target_os = "linux", feature = "kde"))]
        {
            let fixture = reader_fixture("breeze-dark")?;
            let read = fixture.resolve(fixture.context());
            list.push((
                with(
                    entry(
                        "reader fixture",
                        "dark",
                        "colors.selection.background",
                        written(Some(json(read.colors.selection.background)?))?,
                    ),
                    "context",
                    context(&[(
                        "reader_fixture",
                        toml::Value::String("breeze-dark".to_owned()),
                    )]),
                ),
                "match",
            ));
        }
        #[cfg(not(all(target_os = "linux", feature = "kde")))]
        list.push((
            with(
                entry(
                    "reader fixture",
                    "dark",
                    "colors.selection.background",
                    toml::Value::String("#ffffff".to_owned()),
                ),
                "context",
                context(&[(
                    "reader_fixture",
                    toml::Value::String("breeze-dark".to_owned()),
                )]),
            ),
            "unresolved",
        ));
        Ok(list)
    }

    fn kind(outcome: &Outcome) -> &'static str {
        match outcome {
            Outcome::Match => "match",
            Outcome::Held(_) => "held",
            Outcome::Mismatch(_) => "mismatch",
            Outcome::Unresolved(_) => "unresolved",
        }
    }

    #[test]
    fn a_fixture_list_compares_as_written() -> TestResult {
        let list = fixture()?;
        let mut file = toml::Table::new();
        file.insert(
            "entry".to_owned(),
            toml::Value::Array(
                list.iter()
                    .map(|(table, _)| toml::Value::Table(table.clone()))
                    .collect(),
            ),
        );
        let mut not_taken = toml::Table::new();
        not_taken.insert("row".to_owned(), toml::Value::String("a row".to_owned()));
        not_taken.insert("reason".to_owned(), toml::Value::String("none".to_owned()));
        file.insert(
            "not_taken".to_owned(),
            toml::Value::Array(vec![toml::Value::Table(not_taken)]),
        );
        let file = ListFile::new("fixture", &toml::to_string(&file)?)?;
        let findings = read_findings(&file.0)?;
        assert_eq!(findings.entry.len(), list.len());
        assert_eq!(findings.not_taken.len(), 1);

        let (report, outcomes) = compare(&findings, "0.8.2")?;
        for ((table, wanted), outcome) in list.iter().zip(&outcomes) {
            assert_eq!(kind(outcome), *wanted, "{table}: {outcome:?}");
        }
        let open = list
            .iter()
            .filter(|(_, wanted)| matches!(*wanted, "mismatch" | "unresolved"))
            .count();
        assert_eq!(report.open.len(), open);
        assert_eq!(report.held, 1);
        assert!(report.due.is_empty(), "{:?}", report.due);
        // At the entries' release every open entry fails.
        let (report, _) = compare(&findings, "0.8.3")?;
        assert_eq!(report.due.len(), open);
        let (report, _) = compare(&findings, "0.9.0-rc.1")?;
        assert_eq!(report.due.len(), open);
        Ok(())
    }

    #[test]
    fn a_missing_list_holds_no_entries() -> TestResult {
        let path = std::env::temp_dir()
            .join(format!("native-theme-no-findings-{}", std::process::id()))
            .join("value-findings.toml");
        let findings = read_findings(&path)?;
        assert!(findings.entry.is_empty() && findings.not_taken.is_empty());
        let (report, _) = compare(&findings, "0.8.3")?;
        assert!(report.open.is_empty() && report.due.is_empty());
        Ok(())
    }

    #[test]
    fn a_list_of_another_form_is_refused() -> TestResult {
        let file = ListFile::new("bad", "[[entry]]\nrow = \"x\"\n")?;
        assert!(read_findings(&file.0).is_err());
        let file = ListFile::new("unknown", "[[entries]]\n")?;
        assert!(read_findings(&file.0).is_err());
        Ok(())
    }

    #[test]
    fn releases_compare_by_their_numbers() -> TestResult {
        assert!(due("0.8.3", "0.8.3")?);
        assert!(due("0.8.3", "0.8.10")?);
        assert!(!due("0.8.4", "0.8.3")?);
        assert!(!due("0.10.0", "0.9.9")?);
        assert!(due("0.8.3", "0.8.3-rc1")?);
        assert!(due("1.0", "1.0.0").is_err());
        Ok(())
    }

    #[test]
    fn paths_cut_at_their_dots_outside_brackets() -> TestResult {
        let path = segments("badge.label(NONE; kind=Information).defined_size.pt")?;
        assert_eq!(
            path,
            vec![
                Segment {
                    name: "badge",
                    call: None,
                    indices: vec![],
                },
                Segment {
                    name: "label",
                    call: Some("NONE; kind=Information"),
                    indices: vec![],
                },
                Segment {
                    name: "defined_size",
                    call: None,
                    indices: vec![],
                },
                Segment {
                    name: "pt",
                    call: None,
                    indices: vec![],
                },
            ]
        );
        assert_eq!(
            segments("card.container(NONE).shadows[1]")?
                .last()
                .map(|segment| segment.indices.clone()),
            Some(vec![1])
        );
        assert!(segments("a.b(NONE").is_err());
        assert!(segments("a.b)").is_err());
        assert!(segments("a.b[x]").is_err());
        Ok(())
    }

    #[test]
    fn values_compare_by_their_kind() {
        let text = |text: &str| toml::Value::String(text.to_owned());
        assert!(same(&text("#3daee9"), Some(&Json::from("#3daee9ff"))));
        assert!(!same(&text("#3daee9"), Some(&Json::from("#3daee8"))));
        assert!(same(&text("unstated"), None));
        assert!(same(&text("unstated"), Some(&Json::Null)));
        assert!(!same(&text("none"), None));
        assert!(same(&toml::Value::Integer(2000), Some(&Json::from(2000.0))));
        assert!(same(
            &toml::Value::Float(std::f64::consts::FRAC_1_SQRT_2),
            Some(&Json::from(f64::from(std::f32::consts::FRAC_1_SQRT_2)))
        ));
        assert!(!same(&toml::Value::Float(4.21), Some(&Json::from(4.22))));
        let mut stroke = toml::Table::new();
        stroke.insert("width".to_owned(), toml::Value::Float(1.0));
        stroke.insert("color".to_owned(), text("#c6c8c9"));
        let stroke = toml::Value::Table(stroke);
        assert!(same(
            &stroke,
            Some(&serde_json::json!({"width": 1.0, "color": "#c6c8c9"}))
        ));
        assert!(!same(
            &stroke,
            Some(&serde_json::json!({"width": 1.0, "color": "#c6c8c9", "align": "center"}))
        ));
        assert!(same(
            &stroke,
            Some(&serde_json::json!({"width": 1.0, "color": "#c6c8c9", "extra": null}))
        ));
    }
}
