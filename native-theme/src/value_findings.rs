//! The comparing test of the value findings (KDE spec §5 item 2): every
//! `[[entry]]` of `docs/value-findings.toml` is compared with the value its
//! preset resolves to, in its scheme and context; the open entries are
//! printed, and the test fails for each open entry whose `release` is not
//! later than this crate's version (`CARGO_PKG_VERSION`; a pre-release counts
//! as its release).
//!
//! The list is read from the workspace's root. The environment variable
//! `NATIVE_THEME_VALUE_FINDINGS` names another file in its place, a list
//! being written for instance:
//!
//! ```text
//! NATIVE_THEME_VALUE_FINDINGS=/tmp/value-findings.toml \
//!     cargo nextest run -p native-theme --features kde,toml value_findings --no-capture
//! ```
//!
//! A missing list is an error where the variable is set or the workspace's
//! `docs` folder exists; in a crates.io package, which holds the crate alone,
//! it holds no entries.
//!
//! The list's conventions are those of its header:
//!
//! - `at`: a global's or a static part's property as the serialised theme
//!   names it (`colors.window.border`, `tooltip.panel.stroke.color`); a ruled
//!   part's as `<widget>.<part>(<query>).<property>`, the query its states
//!   (`NONE`, `HOVER|CHECKED`) and after `; ` its axes (`size`, `surface`,
//!   `position`, `orientation`, `variant`, `shape`, `alternate`, each
//!   `name=Value`; a message's and a badge's status kind as `kind` or
//!   `variant`); the window's as `window.<frame|title_bar|title|tools_area>(<state>)`,
//!   the state `normal`, `maximized`, `tiled` (every edge) or `fullscreen`, and
//!   a caption button's at rest as `window.caption_button(<kind>)`, the kind
//!   as [`CaptionButtonKind`] names it (`WindowIcon`); an
//!   item of a list by its index (`min_size[1]`). A ruled part is compared as
//!   its getter returns it for the query.
//! - `value`: the serialised form's spelling. A colour is compared by its
//!   8-bit sRGB value, a number to a relative `1e-6`; `"unstated"` is a value
//!   the theme leaves unstated: `null`, a property a style does not state, a
//!   dimension of a part's `min_size` or `max_size` the serialised form writes
//!   `"none"`, or a [`RequiredValue`] the theme does not state. Where `at` is a required
//!   value and the list gives a value, the theme must state it too. A value
//!   named `corners` is read as corners on both sides: a radius whose four
//!   corners are all 0 is `"none"`, whatever its curve.
//! - A name the serialised theme does not hold reads as unstated only inside
//!   a style (a getter's result or a static part), and only a name of that
//!   style's kind (a part's, a text's, an icon's; a side of its padding or
//!   margin; a unit of a text's source size); below an unstated value, every
//!   name left must still be a name of the model (one a style leaves out, or
//!   a key of the entry's serialised theme or of a preset's). In a table, a
//!   key the entry
//!   leaves out must be `null` in the theme, and a key the theme leaves out
//!   must be one its style may leave unstated.
//! - `context`: the `ThemeContext` fields that differ from the scheme's
//!   default, and `reader_fixture`: a file of `tests/fixtures/kde/` read
//!   through the KDE reader in place of the preset, whose preset must be the
//!   entry's (else the comparison fails). Without the KDE reader (not Linux,
//!   or no feature `kde`) such an entry is not checked here: it is printed,
//!   and never due.
//! - `test`: the entry is held by another test, which this one does not run,
//!   named `<file under the crate>::<fn>`: the file by its path from the
//!   crate's folder, which must hold `fn <fn>(`
//!   (`src/icons/types.rs::icon_name_freedesktop_status_busy`). A `test` of
//!   another form, or one its file does not hold, cannot be resolved.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path, PathBuf};
use std::sync::OnceLock;

use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::Value as Json;

use crate::color::Color;
use crate::geometry::{CornerRadius, Corners};
use crate::preset::{Preset, Theme};
use crate::query::{
    ButtonKind, ButtonQuery, CalendarDay, CalendarQuery, InputQuery, InputVariant, ListKind,
    ListQuery, Scheme, StatusQuery, StyleQuery, TabQuery, TabVariant, ThemeContext, WidgetState,
};
use crate::required::RequiredValue;
use crate::roles::StatusKind;
use crate::style::{IconStyle, PartStyle, TextStyle};
use crate::widgets::ResolvedTheme;
use crate::window::{CaptionButtonKind, EdgeFlags, WindowState};

mod disabled;

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

/// The variable that names a list in place of the workspace's.
const LIST_VARIABLE: &str = "NATIVE_THEME_VALUE_FINDINGS";

/// The relative error two numbers may differ by: room for a number the list
/// computed in f64 and the preset holds in f32, whose precision is finer.
const NUMBER_TOLERANCE: f64 = 1e-6;

/// Whether this build has the KDE reader a `reader_fixture` is read with.
const READER_BUILT: bool = cfg!(all(target_os = "linux", feature = "kde"));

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
    /// The entry's theme, place or test cannot be found: why.
    Unresolved(String),
    /// This build cannot compare it: why.
    NotChecked(String),
}

/// The list at `path`; a missing file is an error where the list is
/// `required`, else it holds no entries.
fn read_findings(path: &Path, required: bool) -> TestResult<Findings> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(toml::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound && !required => Ok(Findings::default()),
        Err(e) => Err(format!("{}: {e}", path.display()).into()),
    }
}

/// The list this test reads, and whether it must exist: [`LIST_VARIABLE`]'s
/// file, which must; else the workspace's, which must where the workspace's
/// `docs` folder exists.
fn list_path() -> (PathBuf, bool) {
    match std::env::var_os(LIST_VARIABLE) {
        Some(path) => (PathBuf::from(path), true),
        None => {
            let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs");
            let required = docs.is_dir();
            (docs.join("value-findings.toml"), required)
        }
    }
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

/// Whether the test `test` names is there: `<file under the crate>::<fn>`,
/// the file holding `fn <fn>(`.
fn held_by(test: &str) -> Result<(), String> {
    let (file, name) = test
        .split_once("::")
        .ok_or_else(|| format!("the test `{test}` is not `<file under the crate>::<fn>`"))?;
    if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return Err(format!("the test `{test}`: `{name}` is no function's name"));
    }
    let relative = Path::new(file);
    if file.is_empty()
        || !relative
            .components()
            .all(|part| matches!(part, Component::Normal(_)))
    {
        return Err(format!(
            "the test `{test}`: `{file}` is no file under the crate"
        ));
    }
    let text = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(relative))
        .map_err(|e| format!("the test `{test}`: {file}: {e}"))?;
    if text.contains(&format!("fn {name}(")) {
        Ok(())
    } else {
        Err(format!("the test `{test}`: {file} has no `fn {name}(`"))
    }
}

/// Resolved themes by their preset, scheme and context, with their
/// serialised form.
#[derive(Default)]
struct Themes(BTreeMap<String, (ResolvedTheme, Json)>);

impl Themes {
    /// The key of `entry`'s theme.
    fn key(entry: &Entry) -> String {
        format!("{}|{}|{:?}", entry.preset, entry.scheme, entry.context)
    }

    /// The theme of `entry`, resolved.
    fn of(&mut self, entry: &Entry) -> Result<&(ResolvedTheme, Json), String> {
        let key = Self::key(entry);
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
    kind: Option<&'a str>,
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
                "kind" => query.kind = Some(value),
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

    /// An error where the query names `kind`, which only a status query has.
    fn without_kind(&self) -> Result<(), String> {
        match self.kind {
            Some(_) => Err("the widget's query has no axis `kind`".to_owned()),
            None => Ok(()),
        }
    }

    fn style(&self) -> Result<StyleQuery, String> {
        if self.variant.is_some() || self.shape.is_some() || self.alternate.is_some() {
            return Err("the widget's query has no variant axis".to_owned());
        }
        self.without_kind()?;
        self.base()
    }

    /// A message's or a badge's query: its status kind, named `kind` or
    /// `variant` (the theme file's selector key), information where neither
    /// is given.
    fn status(&self) -> Result<StatusQuery, String> {
        if self.shape.is_some() || self.alternate.is_some() {
            return Err("a status query has no axis but `kind`".to_owned());
        }
        let kind: StatusKind = match (self.kind, self.variant) {
            (Some(_), Some(_)) => {
                return Err("a status query names its kind once, `kind` or `variant`".to_owned());
            }
            (Some(kind), None) => named("kind", kind)?,
            (None, Some(variant)) => named("variant", variant)?,
            (None, None) => StatusKind::default(),
        };
        Ok(self.base()?.variant(kind))
    }

    fn button(&self) -> Result<ButtonQuery, String> {
        if self.alternate.is_some() {
            return Err("a button's query has no axis `alternate`".to_owned());
        }
        self.without_kind()?;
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
        self.without_kind()?;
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
        self.without_kind()?;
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

    fn calendar(&self) -> Result<CalendarQuery, String> {
        if self.shape.is_some() || self.alternate.is_some() {
            return Err("a calendar day's query has no axis but `variant`".to_owned());
        }
        self.without_kind()?;
        let day: CalendarDay = match self.variant {
            Some(variant) => named("variant", variant)?,
            None => CalendarDay::default(),
        };
        Ok(self.base()?.variant(day))
    }

    fn tab(&self) -> Result<TabQuery, String> {
        if self.shape.is_some() || self.alternate.is_some() {
            return Err("a tab's query has no axis but `variant`".to_owned());
        }
        self.without_kind()?;
        let variant: TabVariant = match self.variant {
            Some(variant) => named("variant", variant)?,
            None => TabVariant::default(),
        };
        Ok(self.base()?.variant(variant))
    }
}

/// What a value of the serialised theme is, for a name it does not hold.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Within {
    /// A struct of the model, which writes every field: a name it does not
    /// hold is none of its fields.
    Fields,
    /// A part's style.
    Part,
    /// A text's style.
    Text,
    /// An icon's style.
    Icon,
    /// The padding or the margin of a part's style.
    Sides,
    /// The source size of a text's style.
    SourceSize,
    /// The `min_size` or `max_size` of a part's style, `[width, height]`
    /// with `"none"` for a dimension left unset: that dimension is unstated.
    Dims,
    /// A value named `corners`, compared as [`Corners`] on both sides.
    Corners,
}

impl Within {
    /// The names it leaves out where it does not state them.
    fn omits(self) -> &'static [&'static str] {
        match self {
            Self::Fields | Self::Dims | Self::Corners => &[],
            Self::Part => &[
                "fill",
                "stroke",
                "stroke_inset",
                "clip",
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
                "fades",
                "cursor",
            ],
            Self::Text => &[
                "family",
                "color",
                "size_px",
                "weight",
                "style",
                "width",
                "line_height",
                "letter_spacing",
                "optical_size",
                "decoration",
                "blend_mode",
                "plate",
                "defined_size",
                "centre_baseline",
                "line_gap",
            ],
            Self::Icon => &[
                "size",
                "color",
                "opacity",
                "weight",
                "rendering_mode",
                "stroke_width",
                "blend_mode",
                "plate",
            ],
            Self::Sides => &["top", "right", "bottom", "left"],
            Self::SourceSize => &["px", "pt"],
        }
    }

    /// What its value `name` is.
    fn child(self, name: &str) -> Self {
        match (self, name) {
            (_, "corners") => Self::Corners,
            (Self::Part, "padding" | "margin") => Self::Sides,
            (Self::Text, "defined_size") => Self::SourceSize,
            (Self::Part, "min_size" | "max_size") => Self::Dims,
            _ => Self::Fields,
        }
    }

    /// Whether `item`, an item of a list that is this, is unstated.
    fn unset_item(self, item: &Json) -> bool {
        self == Self::Dims && item.as_str() == Some(UNSET_DIMENSION)
    }
}

/// How a part's size writes a dimension left unset.
const UNSET_DIMENSION: &str = "none";

/// Every kind of value that leaves names out.
const OMITTING: [Within; 5] = [
    Within::Part,
    Within::Text,
    Within::Icon,
    Within::Sides,
    Within::SourceSize,
];

/// The static parts, each a widget's style that holds in every state, by
/// the serialised theme's names.
const STATIC_PARTS: [(&str, &str, Within); 37] = [
    ("tooltip", "panel", Within::Part),
    ("tooltip", "text", Within::Text),
    ("popover", "panel", Within::Part),
    ("popover", "arrow", Within::Part),
    ("popover", "text", Within::Text),
    ("dialog", "panel", Within::Part),
    ("dialog", "title", Within::Text),
    ("dialog", "body", Within::Text),
    ("dialog", "icon", Within::Icon),
    ("dialog", "button_row", Within::Part),
    ("dialog", "button", Within::Part),
    ("status_bar", "bar", Within::Part),
    ("status_bar", "label", Within::Text),
    ("status_bar", "separator", Within::Part),
    ("menu", "section_label", Within::Text),
    ("calendar", "title", Within::Text),
    ("calendar", "weekday_label", Within::Text),
    ("calendar", "container", Within::Part),
    ("rich_text", "code", Within::Part),
    ("rich_text", "code_label", Within::Text),
    ("rich_text", "bullet", Within::Part),
    ("rich_text", "number", Within::Text),
    ("rich_text", "quote", Within::Part),
    ("rich_text", "quote_label", Within::Text),
    ("rich_text", "rule", Within::Part),
    ("rich_text", "table", Within::Part),
    ("rich_text", "table_cell", Within::Part),
    ("rich_text", "table_header", Within::Text),
    ("rich_text", "link", Within::Text),
    ("rich_text", "task_box", Within::Part),
    ("typography", "display", Within::Text),
    ("typography", "headline", Within::Text),
    ("typography", "body", Within::Text),
    ("typography", "callout", Within::Text),
    ("typography", "subheadline", Within::Text),
    ("typography", "caption", Within::Text),
    ("typography", "monospace", Within::Text),
];

/// What `widget.part` of the serialised theme is: a static part's style, or
/// what a struct's field `part` is.
fn static_part(widget: &str, part: &str) -> Within {
    STATIC_PARTS
        .iter()
        .find(|(w, p, _)| *w == widget && *p == part)
        .map_or_else(|| Within::Fields.child(part), |(_, _, within)| *within)
}

/// Whether `name` is a name of the model: one a style leaves out, or a key
/// somewhere in the serialised theme `root` or in a preset's, in either
/// scheme.
fn known(root: &Json, name: &str) -> Result<bool, String> {
    if OMITTING.iter().any(|within| within.omits().contains(&name)) || has_key(root, name) {
        return Ok(true);
    }
    static PRESETS: OnceLock<Result<BTreeSet<String>, String>> = OnceLock::new();
    let names = PRESETS
        .get_or_init(|| {
            let mut names = BTreeSet::new();
            for preset in Preset::ALL {
                for context in [ThemeContext::light(), ThemeContext::dark()] {
                    let resolved = Theme::preset(*preset).resolve(&context);
                    keys(&json(&resolved)?, &mut names);
                }
            }
            Ok(names)
        })
        .as_ref()
        .map_err(Clone::clone)?;
    Ok(names.contains(name))
}

/// Whether `value` or a value inside it is a table with the key `name`.
fn has_key(value: &Json, name: &str) -> bool {
    match value {
        Json::Object(fields) => {
            fields.contains_key(name) || fields.values().any(|field| has_key(field, name))
        }
        Json::Array(items) => items.iter().any(|item| has_key(item, name)),
        _ => false,
    }
}

/// Every key of a table in `value`, added to `names`.
fn keys(value: &Json, names: &mut BTreeSet<String>) {
    match value {
        Json::Object(fields) => {
            for (key, field) in fields {
                names.insert(key.clone());
                keys(field, names);
            }
        }
        Json::Array(items) => items.iter().for_each(|item| keys(item, names)),
        _ => {}
    }
}

/// A style a getter returns.
trait Style: serde::Serialize {
    /// What it is.
    const WITHIN: Within;
}

impl Style for PartStyle {
    const WITHIN: Within = Within::Part;
}

impl Style for TextStyle {
    const WITHIN: Within = Within::Text;
}

impl Style for IconStyle {
    const WITHIN: Within = Within::Icon;
}

/// `value` serialised.
fn json<T: serde::Serialize>(value: T) -> Result<Json, String> {
    serde_json::to_value(value).map_err(|e| e.to_string())
}

/// `value` serialised, and what it is.
fn style<T: Style>(value: T) -> Result<(Json, Within), String> {
    Ok((json(value)?, T::WITHIN))
}

/// The serialised style of `widget`'s ruled part `part` for `query`, as its
/// getter returns it, and what it is.
fn ruled(
    theme: &ResolvedTheme,
    widget: &str,
    part: &str,
    query: &str,
) -> Result<(Json, Within), String> {
    let q = Query::parse(query)?;
    match (widget, part) {
        ("button", "body") => style(theme.button.body(q.button()?)),
        ("button", "label") => style(theme.button.label(q.button()?)),
        ("button", "icon") => style(theme.button.icon(q.button()?)),
        ("checkbox", "indicator") => style(theme.checkbox.indicator(q.style()?)),
        ("checkbox", "checkmark") => style(theme.checkbox.checkmark(q.style()?)),
        ("checkbox", "label") => style(theme.checkbox.label(q.style()?)),
        ("checkbox", "container") => style(theme.checkbox.container(q.style()?)),
        ("radio", "indicator") => style(theme.radio.indicator(q.style()?)),
        ("radio", "dot") => style(theme.radio.dot(q.style()?)),
        ("radio", "label") => style(theme.radio.label(q.style()?)),
        ("radio", "container") => style(theme.radio.container(q.style()?)),
        ("scrollbar", "track") => style(theme.scrollbar.track(q.style()?)),
        ("scrollbar", "thumb") => style(theme.scrollbar.thumb(q.style()?)),
        ("list", "container") => style(theme.list.container(q.list()?)),
        ("list", "row") => style(theme.list.row(q.list()?)),
        ("list", "highlight") => style(theme.list.highlight(q.list()?)),
        ("list", "item_label") => style(theme.list.item_label(q.list()?)),
        ("list", "header") => style(theme.list.header(q.list()?)),
        ("list", "header_label") => style(theme.list.header_label(q.list()?)),
        ("list", "header_separator") => style(theme.list.header_separator(q.list()?)),
        ("list", "sort_arrow") => style(theme.list.sort_arrow(q.list()?)),
        ("list", "item_icon") => style(theme.list.item_icon(q.list()?)),
        ("list", "header_rest") => style(theme.list.header_rest(q.list()?)),
        ("list", "item_focus") => style(theme.list.item_focus(q.list()?)),
        ("list", "item_check") => style(theme.list.item_check(q.list()?)),
        ("list", "drop_indicator") => style(theme.list.drop_indicator(q.list()?)),
        ("list", "selection_indicator") => style(theme.list.selection_indicator(q.list()?)),
        ("input", "field") => style(theme.input.field(q.input()?)),
        ("input", "text") => style(theme.input.text(q.input()?)),
        ("input", "placeholder") => style(theme.input.placeholder(q.input()?)),
        ("input", "helper_text") => style(theme.input.helper_text(q.input()?)),
        ("input", "step_arrow") => style(theme.input.step_arrow(q.input()?)),
        ("input", "step_button") => style(theme.input.step_button(q.input()?)),
        ("text_area", "field") => style(theme.text_area.field(q.input()?)),
        ("text_area", "text") => style(theme.text_area.text(q.input()?)),
        ("text_area", "placeholder") => style(theme.text_area.placeholder(q.input()?)),
        ("text_area", "helper_text") => style(theme.text_area.helper_text(q.input()?)),
        ("text_area", "step_arrow") => style(theme.text_area.step_arrow(q.input()?)),
        ("text_area", "step_button") => style(theme.text_area.step_button(q.input()?)),
        ("link", "container") => style(theme.link.container(q.style()?)),
        ("link", "label") => style(theme.link.label(q.style()?)),
        ("slider", "track") => style(theme.slider.track(q.style()?)),
        ("slider", "active_track") => style(theme.slider.active_track(q.style()?)),
        ("slider", "thumb") => style(theme.slider.thumb(q.style()?)),
        ("slider", "thumb_dot") => style(theme.slider.thumb_dot(q.style()?)),
        ("slider", "tick") => style(theme.slider.tick(q.style()?)),
        ("slider", "container") => style(theme.slider.container(q.style()?)),
        ("progress_bar", "track") => style(theme.progress_bar.track(q.style()?)),
        ("progress_bar", "fill") => style(theme.progress_bar.fill(q.style()?)),
        ("progress_bar", "label") => style(theme.progress_bar.label(q.style()?)),
        ("splitter", "handle") => style(theme.splitter.handle(q.style()?)),
        ("splitter", "grip") => style(theme.splitter.grip(q.style()?)),
        ("tab", "bar") => style(theme.tab.bar(q.tab()?)),
        ("tab", "tab") => style(theme.tab.tab(q.tab()?)),
        ("tab", "label") => style(theme.tab.label(q.tab()?)),
        ("tab", "indicator") => style(theme.tab.indicator(q.tab()?)),
        ("tab", "close_button") => style(theme.tab.close_button(q.tab()?)),
        ("tab", "close_icon") => style(theme.tab.close_icon(q.tab()?)),
        ("tab", "scroll_button") => style(theme.tab.scroll_button(q.tab()?)),
        ("tab", "scroll_arrow") => style(theme.tab.scroll_arrow(q.tab()?)),
        ("tab", "separator") => style(theme.tab.separator(q.tab()?)),
        ("menu", "panel") => style(theme.menu.panel(q.style()?)),
        ("menu", "item") => style(theme.menu.item(q.style()?)),
        ("menu", "item_label") => style(theme.menu.item_label(q.style()?)),
        ("menu", "shortcut") => style(theme.menu.shortcut(q.style()?)),
        ("menu", "icon") => style(theme.menu.icon(q.style()?)),
        ("menu", "check") => style(theme.menu.check(q.style()?)),
        ("menu", "submenu_arrow") => style(theme.menu.submenu_arrow(q.style()?)),
        ("menu", "separator") => style(theme.menu.separator(q.style()?)),
        ("menu", "scroller") => style(theme.menu.scroller(q.style()?)),
        ("menu", "scroller_arrow") => style(theme.menu.scroller_arrow(q.style()?)),
        ("menu_bar", "bar") => style(theme.menu_bar.bar(q.style()?)),
        ("menu_bar", "item") => style(theme.menu_bar.item(q.style()?)),
        ("menu_bar", "item_label") => style(theme.menu_bar.item_label(q.style()?)),
        ("tree", "row") => style(theme.tree.row(q.style()?)),
        ("tree", "highlight") => style(theme.tree.highlight(q.style()?)),
        ("tree", "selection_indicator") => style(theme.tree.selection_indicator(q.style()?)),
        ("tree", "item_label") => style(theme.tree.item_label(q.style()?)),
        ("tree", "arrow") => style(theme.tree.arrow(q.style()?)),
        ("tree", "arrow_button") => style(theme.tree.arrow_button(q.style()?)),
        ("sidebar", "container") => style(theme.sidebar.container(q.style()?)),
        ("sidebar", "item") => style(theme.sidebar.item(q.style()?)),
        ("sidebar", "item_label") => style(theme.sidebar.item_label(q.style()?)),
        ("sidebar", "item_icon") => style(theme.sidebar.item_icon(q.style()?)),
        ("sidebar", "section_header") => style(theme.sidebar.section_header(q.style()?)),
        ("sidebar", "item_focus") => style(theme.sidebar.item_focus(q.style()?)),
        ("sidebar", "selection_indicator") => style(theme.sidebar.selection_indicator(q.style()?)),
        ("toolbar", "bar") => style(theme.toolbar.bar(q.style()?)),
        ("toolbar", "button") => style(theme.toolbar.button(q.style()?)),
        ("toolbar", "button_label") => style(theme.toolbar.button_label(q.style()?)),
        ("toolbar", "button_icon") => style(theme.toolbar.button_icon(q.style()?)),
        ("toolbar", "separator") => style(theme.toolbar.separator(q.style()?)),
        ("toolbar", "handle") => style(theme.toolbar.handle(q.style()?)),
        ("toolbar", "extension_button") => style(theme.toolbar.extension_button(q.style()?)),
        ("toolbar", "extension_arrow") => style(theme.toolbar.extension_arrow(q.style()?)),
        ("switch", "track") => style(theme.switch.track(q.style()?)),
        ("switch", "thumb") => style(theme.switch.thumb(q.style()?)),
        ("switch", "label") => style(theme.switch.label(q.style()?)),
        ("switch", "container") => style(theme.switch.container(q.style()?)),
        ("switch", "on_mark") => style(theme.switch.on_mark(q.style()?)),
        ("switch", "off_mark") => style(theme.switch.off_mark(q.style()?)),
        ("combo_box", "field") => style(theme.combo_box.field(q.style()?)),
        ("combo_box", "edit_field") => style(theme.combo_box.edit_field(q.style()?)),
        ("combo_box", "label") => style(theme.combo_box.label(q.style()?)),
        ("combo_box", "list") => style(theme.combo_box.list(q.style()?)),
        ("combo_box", "item") => style(theme.combo_box.item(q.style()?)),
        ("combo_box", "item_label") => style(theme.combo_box.item_label(q.style()?)),
        ("combo_box", "chevron") => style(theme.combo_box.chevron(q.style()?)),
        ("combo_box", "edit_chevron") => style(theme.combo_box.edit_chevron(q.style()?)),
        ("combo_box", "placeholder") => style(theme.combo_box.placeholder(q.style()?)),
        ("combo_box", "arrow_button") => style(theme.combo_box.arrow_button(q.style()?)),
        ("combo_box", "edit_arrow_button") => style(theme.combo_box.edit_arrow_button(q.style()?)),
        ("combo_box", "item_icon") => style(theme.combo_box.item_icon(q.style()?)),
        ("combo_box", "item_check") => style(theme.combo_box.item_check(q.style()?)),
        ("combo_box", "selection_indicator") => {
            style(theme.combo_box.selection_indicator(q.style()?))
        }
        ("segmented_control", "track") => style(theme.segmented_control.track(q.style()?)),
        ("segmented_control", "segment") => style(theme.segmented_control.segment(q.style()?)),
        ("segmented_control", "label") => style(theme.segmented_control.label(q.style()?)),
        ("segmented_control", "separator") => style(theme.segmented_control.separator(q.style()?)),
        ("segmented_control", "indicator") => style(theme.segmented_control.indicator(q.style()?)),
        ("card", "container") => style(theme.card.container(q.style()?)),
        ("expander", "container") => style(theme.expander.container(q.style()?)),
        ("expander", "header") => style(theme.expander.header(q.style()?)),
        ("expander", "header_label") => style(theme.expander.header_label(q.style()?)),
        ("expander", "arrow") => style(theme.expander.arrow(q.style()?)),
        ("expander", "arrow_button") => style(theme.expander.arrow_button(q.style()?)),
        ("expander", "content") => style(theme.expander.content(q.style()?)),
        ("group_box", "container") => style(theme.group_box.container(q.style()?)),
        ("group_box", "title") => style(theme.group_box.title(q.style()?)),
        ("message", "container") => style(theme.message.container(q.status()?)),
        ("message", "label") => style(theme.message.label(q.status()?)),
        ("message", "icon") => style(theme.message.icon(q.status()?)),
        ("message", "symbol") => style(theme.message.symbol(q.status()?)),
        ("tag", "container") => style(theme.tag.container(q.style()?)),
        ("tag", "label") => style(theme.tag.label(q.style()?)),
        ("badge", "container") => style(theme.badge.container(q.status()?)),
        ("badge", "label") => style(theme.badge.label(q.status()?)),
        ("breadcrumb", "container") => style(theme.breadcrumb.container(q.style()?)),
        ("breadcrumb", "item") => style(theme.breadcrumb.item(q.style()?)),
        ("breadcrumb", "item_label") => style(theme.breadcrumb.item_label(q.style()?)),
        ("calendar", "day") => style(theme.calendar.day(q.calendar()?)),
        ("calendar", "day_label") => style(theme.calendar.day_label(q.calendar()?)),
        _ => Err(format!("`{widget}.{part}` is no ruled part")),
    }
}

/// The serialised style of the window's `getter` in `state`, and what it
/// is; for `caption_button`, `state` names the button's kind, at rest.
fn window(theme: &ResolvedTheme, getter: &str, state: &str) -> Result<(Json, Within), String> {
    if getter == "caption_button" {
        let kind = match state {
            "Close" => CaptionButtonKind::Close,
            "Minimize" => CaptionButtonKind::Minimize,
            "Maximize" => CaptionButtonKind::Maximize,
            "Restore" => CaptionButtonKind::Restore,
            "WindowIcon" => CaptionButtonKind::WindowIcon,
            other => return Err(format!("no caption button `{other}`")),
        };
        return style(theme.window.caption_button(kind, WidgetState::NONE));
    }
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
        "frame" => style(theme.window.frame(state)),
        "title_bar" => style(theme.window.title_bar(state)),
        "title" => style(theme.window.title(state)),
        "tools_area" => style(theme.window.tools_area(state)),
        other => Err(format!("`window.{other}` is no getter of the window")),
    }
}

/// What a path finds.
#[derive(Debug)]
enum Found<'a> {
    /// The value there, `None` where it is unstated, and what it is.
    Value(Option<&'a Json>, Within),
    /// A value the path cannot go into (a `"none"` stroke whose colour is
    /// asked): that value.
    Shape(&'a Json),
}

/// An unstated value, where every name of `rest`, the path below it, is a
/// name of the model ([`known`] in `root`).
fn unstated<'a>(root: &Json, rest: &[Segment<'_>]) -> Result<Found<'a>, String> {
    for segment in rest {
        if segment.call.is_some() {
            return Err(format!("`{}(…)` is no ruled part here", segment.name));
        }
        if !known(root, segment.name)? {
            return Err(format!("no field `{}`", segment.name));
        }
    }
    Ok(Found::Value(None, Within::Fields))
}

/// The value at `path` from `start`, a value of the serialised theme `root`
/// that is `within`; `from_root` where `start` is `root`, whose static parts
/// are styles.
fn walk<'a>(
    root: &Json,
    start: &'a Json,
    within: Within,
    from_root: bool,
    path: &[Segment<'_>],
) -> Result<Found<'a>, String> {
    let mut value = start;
    let mut within = within;
    for (depth, segment) in path.iter().enumerate() {
        let below = path.get(depth.saturating_add(1)..).unwrap_or_default();
        if segment.call.is_some() {
            return Err(format!("`{}(…)` is no ruled part here", segment.name));
        }
        if value.is_null() {
            return unstated(root, path.get(depth..).unwrap_or_default());
        }
        let Some(fields) = value.as_object() else {
            return Ok(Found::Shape(value));
        };
        let Some(field) = fields.get(segment.name) else {
            return if within.omits().contains(&segment.name) {
                unstated(root, below)
            } else {
                Err(format!("no field `{}`", segment.name))
            };
        };
        within = match path.first() {
            Some(first) if from_root && depth == 1 => static_part(first.name, segment.name),
            _ => within.child(segment.name),
        };
        value = field;
        for index in &segment.indices {
            if value.is_null() {
                return unstated(root, below);
            }
            let Some(items) = value.as_array() else {
                return Ok(Found::Shape(value));
            };
            value = items
                .get(*index)
                .ok_or_else(|| format!("`{}` has no item {index}", segment.name))?;
            if within.unset_item(value) {
                return unstated(root, below);
            }
            within = Within::Fields;
        }
    }
    Ok(Found::Value(Some(value), within))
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
        _ => return walk(root, root, Within::Fields, true, &path),
    };
    let Some(query) = second.call else {
        return walk(root, root, Within::Fields, true, &path);
    };
    if first.call.is_some() || !first.indices.is_empty() || !second.indices.is_empty() {
        return Err(format!(
            "`{at}`: a part's path is `<widget>.<part>(<query>)`"
        ));
    }
    let (found, within) = if first.name == "window" {
        window(theme, second.name, query)?
    } else {
        ruled(theme, first.name, second.name, query)?
    };
    *style = found;
    let style: &'a Json = style;
    walk(
        root,
        style,
        within,
        false,
        path.get(2..).unwrap_or_default(),
    )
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
        "colors.shadow" => RequiredValue::ShadowColor,
        _ => return None,
    })
}

/// Whether `expected`, a value of the list, is `found`, a value of the
/// serialised theme (`None`: unstated) that is `within`.
fn same(expected: &toml::Value, found: Option<&Json>, within: Within) -> bool {
    let found = found.filter(|value| !value.is_null());
    if within == Within::Corners {
        let expected = expected.clone().try_into::<Corners>();
        let found = found.map(|found| serde_json::from_value::<Corners>(found.clone()));
        if let (Ok(expected), Some(Ok(found))) = (expected, found) {
            return same_corners(expected, found);
        }
    }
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
            a.len() == b.len()
                && a.iter().zip(b).all(|(a, b)| {
                    same(a, Some(b).filter(|b| !within.unset_item(b)), Within::Fields)
                })
        }
        (toml::Value::Table(a), Some(Json::Object(b))) => {
            a.iter().all(|(key, a)| match b.get(key) {
                Some(b) => same(a, Some(b), within.child(key)),
                None => within.omits().contains(&key.as_str()) && same(a, None, Within::Fields),
            }) && b.iter().all(|(key, b)| a.contains_key(key) || b.is_null())
        }
        _ => false,
    }
}

/// Whether two corners draw the same: a radius whose four corners are all 0
/// is square, `"none"`, whatever its curve; the other radii are compared
/// corner by corner as numbers, with their curves.
fn same_corners(a: Corners, b: Corners) -> bool {
    match (four_radii(a.radius), four_radii(b.radius)) {
        (Some(ra), Some(rb)) => {
            let square = |radii: [f32; 4]| radii.iter().all(|r| *r == 0.0);
            (square(ra) && square(rb))
                || (a.curve == b.curve
                    && ra
                        .iter()
                        .zip(rb)
                        .all(|(x, y)| close(f64::from(*x), f64::from(y))))
        }
        _ => a == b,
    }
}

/// The four corners' radii of `radius`, where it states them: `None` (square)
/// as four zeros.
fn four_radii(radius: CornerRadius) -> Option<[f32; 4]> {
    match radius {
        CornerRadius::None => Some([0.0; 4]),
        CornerRadius::Uniform(r) => Some([r; 4]),
        CornerRadius::PerCorner {
            top_left,
            top_right,
            bottom_right,
            bottom_left,
        } => Some([top_left, top_right, bottom_right, bottom_left]),
        _ => None,
    }
}

/// Whether two numbers are equal to [`NUMBER_TOLERANCE`] of the larger.
fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= NUMBER_TOLERANCE * a.abs().max(b.abs())
}

/// How `entry` compares with its theme; an error where the entry
/// contradicts itself (a reader fixture of another preset).
fn check(entry: &Entry, themes: &mut Themes) -> Result<Outcome, String> {
    if let Some(test) = &entry.test {
        return Ok(match held_by(test) {
            Ok(()) => Outcome::Held(test.clone()),
            Err(e) => Outcome::Unresolved(e),
        });
    }
    let fixture = entry.context.contains_key("reader_fixture");
    if fixture && !READER_BUILT {
        return Ok(Outcome::NotChecked(
            "the KDE reader is not built here (Linux, feature `kde`)".to_owned(),
        ));
    }
    let (theme, root) = match themes.of(entry) {
        Ok(found) => found,
        Err(e) => return Ok(Outcome::Unresolved(e)),
    };
    if fixture && Preset::from_name(&entry.preset) != Some(theme.preset) {
        return Err(format!(
            "{} ({}): its reader fixture reads `{}`",
            entry.row,
            entry.preset,
            theme.preset.as_str()
        ));
    }
    if let Some(value) = required(&entry.at) {
        let stated = theme.states(value);
        if entry.value.as_str() == Some("unstated") {
            return Ok(if stated {
                Outcome::Mismatch(format!("{value:?} is stated"))
            } else {
                Outcome::Match
            });
        }
        if !stated {
            return Ok(Outcome::Mismatch(format!(
                "{value:?} unstated, the crate's default"
            )));
        }
    }
    let mut style = Json::Null;
    Ok(match value_at(theme, root, &entry.at, &mut style) {
        Ok(Found::Value(found, within)) if same(&entry.value, found, within) => Outcome::Match,
        Ok(Found::Value(Some(found), _)) => Outcome::Mismatch(found.to_string()),
        Ok(Found::Value(None, _)) => Outcome::Mismatch("unstated".to_owned()),
        Ok(Found::Shape(found)) => Outcome::Mismatch(format!("{found} (no further field)")),
        Err(e) => Outcome::Unresolved(e),
    })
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
    /// Each entry this build cannot compare: its line.
    not_checked: Vec<String>,
    /// The open entries that fail at the version compared.
    due: Vec<String>,
}

/// `entry`'s line in the report: `then` after its place and value.
fn line(entry: &Entry, then: &str) -> String {
    format!(
        "{} ({} {}{}) {}: expected {}, {then}",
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
    )
}

/// Every entry of `findings` compared, at the crate version `version`.
fn compare(findings: &Findings, version: &str) -> Result<(Report, Vec<Outcome>), String> {
    let mut themes = Themes::default();
    let mut report = Report::default();
    let mut outcomes = Vec::new();
    for entry in &findings.entry {
        let outcome = check(entry, &mut themes)?;
        match &outcome {
            Outcome::Match => report.matched = report.matched.saturating_add(1),
            Outcome::Held(_) => report.held = report.held.saturating_add(1),
            Outcome::NotChecked(why) => report.not_checked.push(line(entry, why)),
            Outcome::Mismatch(found) => {
                let line = line(entry, &format!("found {found}"));
                if due(&entry.release, version)? {
                    report.due.push(line.clone());
                }
                report.open.push(line);
            }
            Outcome::Unresolved(why) => {
                let line = line(entry, &format!("cannot resolve: {why}"));
                report.unresolved.push(format!("{}: {why}", entry.at));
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
    let (path, required) = list_path();
    let findings = read_findings(&path, required)?;
    let version = env!("CARGO_PKG_VERSION");
    let (report, _) = compare(&findings, version)?;
    println!(
        "{}: {} entries, {} not taken; {} match, {} open ({} cannot be resolved), {} held by other tests, {} not checked here",
        path.display(),
        findings.entry.len(),
        findings.not_taken.len(),
        report.matched,
        report.open.len(),
        report.unresolved.len(),
        report.held,
        report.not_checked.len(),
    );
    for line in &report.open {
        println!("open: {line}");
    }
    for line in &report.not_checked {
        println!("not checked here: {line}");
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

    use crate::query::{ButtonVariant, Direction, MotionPreference};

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

    fn text(text: &str) -> toml::Value {
        toml::Value::String(text.to_owned())
    }

    /// An entry of kde-breeze, 0.8.3, in `scheme`.
    fn entry(row: &str, scheme: &str, at: &str, value: toml::Value) -> toml::Table {
        let mut table = toml::Table::new();
        for (key, field) in [
            ("row", row),
            ("release", "0.8.3"),
            ("preset", "kde-breeze"),
            ("scheme", scheme),
            ("at", at),
            ("source", "the test's own"),
        ] {
            table.insert(key.to_owned(), text(field));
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

    /// A name of `within`'s kind that `style`, serialised, leaves out.
    fn left_out(style: &Json, within: Within) -> Option<&'static str> {
        within
            .omits()
            .iter()
            .copied()
            .find(|name| style.get(*name).is_none())
    }

    /// The fixture list: every `at` form, a match, a mismatch, an unstated
    /// value either way, held entries and places that cannot be resolved,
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
                    "status kind",
                    "light",
                    "message.container(NONE; kind=Error).fill",
                    written(property(
                        json(
                            light
                                .message
                                .container(StatusQuery::from(StatusKind::Error)),
                        )?,
                        "fill",
                    ))?,
                ),
                "match",
            ),
            (
                entry(
                    "status kind as a variant",
                    "dark",
                    "badge.label(NONE; variant=Warning).color",
                    written(property(
                        json(dark.badge.label(StatusQuery::from(StatusKind::Warning)))?,
                        "color",
                    ))?,
                ),
                "match",
            ),
            (
                entry(
                    "another status kind",
                    "light",
                    "message.container(NONE; kind=Information).fill",
                    written(property(
                        json(
                            light
                                .message
                                .container(StatusQuery::from(StatusKind::Error)),
                        )?,
                        "fill",
                    ))?,
                ),
                "mismatch",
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
                        None => text("unstated"),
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
                        "a caption button, the title bar's own direction",
                        "light",
                        "window.caption_button(WindowIcon).margin.left",
                        written(
                            property(
                                json(
                                    breeze(
                                        &ThemeContext::light()
                                            .with_direction(Direction::Rtl)
                                            .with_decoration_direction(Direction::Ltr),
                                    )
                                    .window
                                    .caption_button(
                                        CaptionButtonKind::WindowIcon,
                                        WidgetState::NONE,
                                    ),
                                )?,
                                "margin",
                            )
                            .and_then(|margin| margin.get("left").cloned()),
                        )?,
                    ),
                    "context",
                    context(&[
                        ("direction", text("rtl")),
                        ("decoration_direction", text("ltr")),
                    ]),
                ),
                "match",
            ),
            (
                entry(
                    "no caption button",
                    "light",
                    "window.caption_button(Help).margin.left",
                    text("unstated"),
                ),
                "unresolved",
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
                    context(&[("motion", text("none"))]),
                ),
                "match",
            ),
            (
                entry(
                    "unstated, so",
                    "light",
                    "dialog.button_row_max",
                    text("unstated"),
                ),
                "match",
            ),
            (
                entry(
                    "a property a part leaves unstated",
                    "light",
                    "tab.close_button(NONE).transition",
                    text("unstated"),
                ),
                "match",
            ),
            (
                entry(
                    "unstated, but stated",
                    "light",
                    "spinner.diameter",
                    text("unstated"),
                ),
                "mismatch",
            ),
            (
                entry(
                    "a required value the preset leaves unstated",
                    "light",
                    "spinner.stroke_width",
                    text("unstated"),
                ),
                "match",
            ),
            (
                entry(
                    "a required value written as its default, unstated",
                    "light",
                    "spinner.stroke_width",
                    toml::Value::Float(f64::from(light.spinner.stroke_width)),
                ),
                "mismatch",
            ),
            (
                with(
                    entry("held", "light", "prose a test holds", text("anything")),
                    "test",
                    text("src/value_findings.rs::a_fixture_list_compares_as_written"),
                ),
                "held",
            ),
            (
                entry(
                    "no such widget",
                    "light",
                    "chip.container(NONE).fill",
                    text("#ffffff"),
                ),
                "unresolved",
            ),
            (
                entry(
                    "an axis the widget does not have",
                    "light",
                    "tag.container(NONE; kind=Information).fill",
                    text("#ffffff"),
                ),
                "unresolved",
            ),
            (
                entry(
                    "no such field",
                    "light",
                    "colors.no_such_role",
                    text("#ffffff"),
                ),
                "unresolved",
            ),
            (
                entry(
                    "bad syntax",
                    "light",
                    "button.body(NONE.fill",
                    text("#ffffff"),
                ),
                "unresolved",
            ),
            (
                entry("no style", "light", "spinner.fill", text("unstated")),
                "unresolved",
            ),
            (
                entry(
                    "a style's name at the root",
                    "light",
                    "padding",
                    text("unstated"),
                ),
                "unresolved",
            ),
            (
                entry(
                    "a text's name in a part",
                    "light",
                    "window.frame(normal).color",
                    text("unstated"),
                ),
                "unresolved",
            ),
            (
                entry(
                    "a text's name in a ruled part",
                    "light",
                    "button.body(NONE).family",
                    text("unstated"),
                ),
                "unresolved",
            ),
            (
                entry(
                    "a key no table has",
                    "light",
                    "marks",
                    toml::Value::Table(
                        [("typo".to_owned(), text("unstated"))]
                            .into_iter()
                            .collect(),
                    ),
                ),
                "mismatch",
            ),
            (
                entry(
                    "below a timing",
                    "light",
                    "timings.tooltip_hide_ms.nonsense",
                    text("unstated"),
                ),
                if light.timings.tooltip_hide_ms.is_some() {
                    "mismatch"
                } else {
                    "unresolved"
                },
            ),
        ];
        for (test, row) in [
            ("some::other::test", "a test of no file"),
            (
                "src/value_findings.rs::no_such_test",
                "a test the file lacks",
            ),
            (
                "src/value_findings.rs::tests::a_fixture_list_compares_as_written",
                "a test by its module path",
            ),
            ("../Cargo.toml::version", "a file outside the crate"),
            ("/etc/hostname::x", "an absolute path"),
        ] {
            list.push((
                with(
                    entry(row, "light", "prose a test holds", text("anything")),
                    "test",
                    text(test),
                ),
                "unresolved",
            ));
        }
        if let Some(name) = left_out(&json(&light.tooltip.text)?, Within::Text) {
            list.push((
                entry(
                    "a name a static part leaves unstated",
                    "light",
                    &format!("tooltip.text.{name}"),
                    text("unstated"),
                ),
                "match",
            ));
        }
        if light.typography.display.is_none() {
            list.push((
                entry(
                    "a name below an unstated style",
                    "light",
                    "typography.display.defined_size.pt",
                    text("unstated"),
                ),
                "match",
            ));
            list.push((
                entry(
                    "no name below an unstated style",
                    "light",
                    "typography.display.nonsense",
                    text("unstated"),
                ),
                "unresolved",
            ));
        }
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
                    context(&[("reader_fixture", text("breeze-dark"))]),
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
                    text("#ffffff"),
                ),
                "context",
                context(&[("reader_fixture", text("breeze-dark"))]),
            ),
            "not checked",
        ));
        Ok(list)
    }

    fn kind(outcome: &Outcome) -> &'static str {
        match outcome {
            Outcome::Match => "match",
            Outcome::Held(_) => "held",
            Outcome::Mismatch(_) => "mismatch",
            Outcome::Unresolved(_) => "unresolved",
            Outcome::NotChecked(_) => "not checked",
        }
    }

    /// `entries` as a list file's text.
    #[cfg(all(target_os = "linux", feature = "kde"))]
    fn list_text(entries: &[toml::Table]) -> TestResult<String> {
        let mut file = toml::Table::new();
        file.insert(
            "entry".to_owned(),
            toml::Value::Array(entries.iter().cloned().map(toml::Value::Table).collect()),
        );
        Ok(toml::to_string(&file)?)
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
        not_taken.insert("row".to_owned(), text("a row"));
        not_taken.insert("reason".to_owned(), text("none"));
        file.insert(
            "not_taken".to_owned(),
            toml::Value::Array(vec![toml::Value::Table(not_taken)]),
        );
        let file = ListFile::new("fixture", &toml::to_string(&file)?)?;
        let findings = read_findings(&file.0, true)?;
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
        let not_checked = list
            .iter()
            .filter(|(_, wanted)| *wanted == "not checked")
            .count();
        assert_eq!(report.open.len(), open);
        assert_eq!(report.not_checked.len(), not_checked);
        assert_eq!(report.held, 1);
        assert!(report.due.is_empty(), "{:?}", report.due);
        // At the entries' release every open entry fails, and an entry not
        // checked here never does.
        let (report, _) = compare(&findings, "0.8.3")?;
        assert_eq!(report.due.len(), open);
        let (report, _) = compare(&findings, "0.9.0-rc.1")?;
        assert_eq!(report.due.len(), open);
        Ok(())
    }

    #[cfg(all(target_os = "linux", feature = "kde"))]
    #[test]
    fn a_reader_fixture_of_another_preset_is_an_error() -> TestResult {
        let mut table = with(
            entry(
                "another preset",
                "dark",
                "colors.selection.background",
                text("#ffffff"),
            ),
            "context",
            context(&[("reader_fixture", text("breeze-dark"))]),
        );
        table.insert("preset".to_owned(), text("adwaita"));
        let file = ListFile::new("another-preset", &list_text(&[table])?)?;
        let findings = read_findings(&file.0, true)?;
        let error = compare(&findings, "0.8.2").err().ok_or("no error")?;
        assert!(error.contains("another preset"), "{error}");
        Ok(())
    }

    /// `table` as an entry.
    fn parsed(table: toml::Table) -> TestResult<Entry> {
        Ok(toml::Value::Table(table).try_into()?)
    }

    #[test]
    fn a_required_value_compares_by_whether_the_theme_states_it() -> TestResult {
        let default = toml::Value::Float(f64::from(RequiredValue::DEFAULT_SPINNER_STROKE_WIDTH));
        let unstated_entry = parsed(entry(
            "unstated",
            "light",
            "spinner.stroke_width",
            text("unstated"),
        ))?;
        let default_entry = parsed(entry(
            "the default",
            "light",
            "spinner.stroke_width",
            default.clone(),
        ))?;

        let mut theme = breeze(&ThemeContext::light());
        theme.unstated.insert(RequiredValue::SpinnerStrokeWidth);
        theme.spinner.stroke_width = RequiredValue::DEFAULT_SPINNER_STROKE_WIDTH;
        assert!(!theme.states(RequiredValue::SpinnerStrokeWidth));
        let root = serde_json::to_value(&theme)?;
        let mut themes = Themes::default();
        themes.0.insert(Themes::key(&unstated_entry), (theme, root));
        assert_eq!(check(&unstated_entry, &mut themes)?, Outcome::Match);
        assert!(matches!(
            check(&default_entry, &mut themes)?,
            Outcome::Mismatch(_)
        ));

        let mut theme = breeze(&ThemeContext::light());
        theme.unstated.remove(RequiredValue::SpinnerStrokeWidth);
        theme.spinner.stroke_width = RequiredValue::DEFAULT_SPINNER_STROKE_WIDTH;
        assert!(theme.states(RequiredValue::SpinnerStrokeWidth));
        let root = serde_json::to_value(&theme)?;
        let mut themes = Themes::default();
        themes.0.insert(Themes::key(&default_entry), (theme, root));
        assert_eq!(check(&default_entry, &mut themes)?, Outcome::Match);
        assert!(matches!(
            check(&unstated_entry, &mut themes)?,
            Outcome::Mismatch(_)
        ));
        Ok(())
    }

    #[test]
    fn every_static_part_is_in_the_serialised_theme() -> TestResult {
        let root = serde_json::to_value(breeze(&ThemeContext::light()))?;
        for (widget, part, _) in STATIC_PARTS {
            let found = root
                .get(widget)
                .and_then(|widget| widget.get(part))
                .ok_or_else(|| format!("no `{widget}.{part}`"))?;
            assert!(found.is_object() || found.is_null(), "{widget}.{part}");
        }
        Ok(())
    }

    #[test]
    fn a_missing_list_holds_no_entries_unless_it_is_required() -> TestResult {
        let path = std::env::temp_dir()
            .join(format!("native-theme-no-findings-{}", std::process::id()))
            .join("value-findings.toml");
        let findings = read_findings(&path, false)?;
        assert!(findings.entry.is_empty() && findings.not_taken.is_empty());
        let (report, _) = compare(&findings, "0.8.3")?;
        assert!(report.open.is_empty() && report.due.is_empty());
        assert!(read_findings(&path, true).is_err());
        // The workspace has its `docs` folder, or the variable names a list:
        // either way the list is required here.
        assert!(list_path().1);
        Ok(())
    }

    #[test]
    fn a_list_of_another_form_is_refused() -> TestResult {
        let file = ListFile::new("bad", "[[entry]]\nrow = \"x\"\n")?;
        assert!(read_findings(&file.0, true).is_err());
        let file = ListFile::new("unknown", "[[entries]]\n")?;
        assert!(read_findings(&file.0, true).is_err());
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
        let fields = Within::Fields;
        assert!(same(
            &text("#3daee9"),
            Some(&Json::from("#3daee9ff")),
            fields
        ));
        assert!(!same(
            &text("#3daee9"),
            Some(&Json::from("#3daee8")),
            fields
        ));
        assert!(same(&text("unstated"), None, fields));
        assert!(same(&text("unstated"), Some(&Json::Null), fields));
        assert!(!same(&text("none"), None, fields));
        assert!(same(
            &toml::Value::Integer(2000),
            Some(&Json::from(2000.0)),
            fields
        ));
        assert!(same(
            &toml::Value::Float(std::f64::consts::FRAC_1_SQRT_2),
            Some(&Json::from(f64::from(std::f32::consts::FRAC_1_SQRT_2))),
            fields
        ));
        assert!(!same(
            &toml::Value::Float(4.21),
            Some(&Json::from(4.22)),
            fields
        ));
        assert!(same(
            &toml::Value::Float(1000.0),
            Some(&Json::from(1000.0005)),
            fields
        ));
        assert!(!same(
            &toml::Value::Float(1.0),
            Some(&Json::from(1.00001)),
            fields
        ));
        assert!(!same(
            &toml::Value::Float(0.0),
            Some(&Json::from(1e-9)),
            fields
        ));
        let mut stroke = toml::Table::new();
        stroke.insert("width".to_owned(), toml::Value::Float(1.0));
        stroke.insert("color".to_owned(), text("#c6c8c9"));
        let stroke = toml::Value::Table(stroke);
        assert!(same(
            &stroke,
            Some(&serde_json::json!({"width": 1.0, "color": "#c6c8c9"})),
            fields
        ));
        assert!(!same(
            &stroke,
            Some(&serde_json::json!({"width": 1.0, "color": "#c6c8c9", "align": "center"})),
            fields
        ));
        assert!(same(
            &stroke,
            Some(&serde_json::json!({"width": 1.0, "color": "#c6c8c9", "extra": null})),
            fields
        ));
        // A key the theme leaves out reads as unstated only where its style
        // may leave it out.
        let padding = toml::Value::Table(
            [
                ("top".to_owned(), toml::Value::Float(6.0)),
                ("bottom".to_owned(), text("unstated")),
            ]
            .into_iter()
            .collect(),
        );
        let found = serde_json::json!({"top": 6.0});
        assert!(same(&padding, Some(&found), Within::Sides));
        assert!(!same(&padding, Some(&found), fields));
        let part = toml::Value::Table(
            [
                ("padding".to_owned(), padding),
                ("fill".to_owned(), text("unstated")),
            ]
            .into_iter()
            .collect(),
        );
        let found = serde_json::json!({"padding": {"top": 6.0}});
        assert!(same(&part, Some(&found), Within::Part));
        assert!(!same(&part, Some(&found), Within::Text));
        let typo = toml::Value::Table(
            [("typo".to_owned(), text("unstated"))]
                .into_iter()
                .collect(),
        );
        assert!(!same(&typo, Some(&serde_json::json!({})), Within::Part));
    }

    #[test]
    fn corners_compare_as_corners_and_a_zero_radius_is_none() -> TestResult {
        let corners = Within::Part.child("corners");
        let zero = serde_json::json!({
            "radius": {"top_left": 0.0, "top_right": 0.0, "bottom_right": 0.0, "bottom_left": 0.0},
            "curve": "continuous"
        });
        for (list, theme) in [
            (text("none"), Json::from(0.0)),
            (toml::Value::Float(0.0), Json::from("none")),
            (toml::Value::Integer(0), Json::from("none")),
            (text("none"), zero.clone()),
        ] {
            assert!(same(&list, Some(&theme), corners), "{list} {theme}");
            assert!(!same(&list, Some(&theme), Within::Fields), "{list} {theme}");
        }
        let five = serde_json::json!({
            "radius": {"top_left": 5.0, "top_right": 5.0, "bottom_right": 5.0, "bottom_left": 5.0}
        });
        assert!(same(&toml::Value::Float(5.0), Some(&five), corners));
        assert!(!same(&text("none"), Some(&Json::from(5.0)), corners));
        assert!(!same(
            &toml::Value::Float(5.0),
            Some(&Json::from("none")),
            corners
        ));
        assert!(!same(
            &toml::Value::Float(5.0),
            Some(&serde_json::json!({"radius": 5.0, "curve": "continuous"})),
            corners
        ));
        assert!(same(&text("unstated"), None, corners));
        let part = toml::Value::Table([("corners".to_owned(), text("none"))].into_iter().collect());
        assert!(same(
            &part,
            Some(&serde_json::json!({"corners": 0.0})),
            Within::Part
        ));
        let root = serde_json::json!({"window": {"frame": {"corners": 0.0}}});
        let Found::Value(_, within) = walk(
            &root,
            &root,
            Within::Fields,
            true,
            &segments("window.frame.corners")?,
        )?
        else {
            return Err("no value".into());
        };
        assert_eq!(within, corners);
        Ok(())
    }

    #[test]
    fn an_unset_dimension_of_a_size_is_unstated() -> TestResult {
        let root = serde_json::json!({"min_size": ["none", 22.0], "max_size": [30.0, "none"]});
        let at = |path: &str| -> TestResult<Option<Json>> {
            match walk(&root, &root, Within::Part, false, &segments(path)?)? {
                Found::Value(found, _) => Ok(found.cloned()),
                Found::Shape(found) => Err(format!("{path}: {found} (no further field)").into()),
            }
        };
        assert_eq!(at("min_size[0]")?, None);
        assert_eq!(at("min_size[1]")?, Some(Json::from(22.0)));
        assert_eq!(at("max_size[1]")?, None);
        let size = toml::Value::Array(vec![text("unstated"), toml::Value::Float(22.0)]);
        let found = serde_json::json!(["none", 22.0]);
        assert!(same(&size, Some(&found), Within::Part.child("min_size")));
        assert!(same(&size, Some(&found), Within::Part.child("max_size")));
        assert!(!same(
            &toml::Value::Array(vec![text("none"), toml::Value::Float(22.0)]),
            Some(&found),
            Within::Part.child("min_size")
        ));
        let part = toml::Value::Table([("min_size".to_owned(), size)].into_iter().collect());
        assert!(same(
            &part,
            Some(&serde_json::json!({"min_size": ["none", 22.0]})),
            Within::Part
        ));
        let elsewhere = serde_json::json!({"pair": ["none", 22.0]});
        assert!(matches!(
            walk(
                &elsewhere,
                &elsewhere,
                Within::Fields,
                false,
                &segments("pair[0]")?
            )?,
            Found::Value(Some(_), _)
        ));
        Ok(())
    }
}
