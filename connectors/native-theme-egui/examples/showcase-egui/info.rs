//! Widget Info, generated from `mapping.toml` (spec §10.4, §13.1), on the 0.8.0 model: a row
//! per home, its value read from the installed 0.8.0 theme, its route from the `mapping.toml`
//! row of the home (the manifest's key).

use crate::app::OldAtlas;
use native_theme::{Color, ResolvedTheme, WidgetState};
use native_theme_egui_widgets::button::ButtonKind;
use native_theme_showcase_support::homes::names;
use native_theme_showcase_support::info::ListedInfo;
use native_theme_showcase_support::values::{StatedFont, home_value};
use native_theme_showcase_support::{
    info as support_info, status as support_status, values as support_values,
};

use crate::demo::{Seam, Shown};

/// One row of Widget Info's "Theme" section, the shared crate's: the leaf, its value, a colour
/// value's colour, and how egui applies it.
pub(crate) use native_theme_showcase_support::info::InfoRow;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Verdict {
    Direct,
    Scoped,
    Derived,
    Unmappable,
}

impl Verdict {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Verdict::Direct => "direct",
            Verdict::Scoped => "scoped",
            Verdict::Derived => "derived",
            Verdict::Unmappable => "unmappable",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Sink {
    pub path: String,
    pub scope: Option<String>,
    pub variant: Option<String>,
    pub surface: Option<String>,
    pub when: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Row {
    /// The row's key: the 0.8.0 home.
    pub home: String,
    /// The row's `leaf`: the 0.7.2 field (or the two) it described before the 0.8.0 cut.
    pub leaves: Vec<String>,
    /// The homes of every row that shares a leaf with this one, this row's included: the 0.7.2
    /// field's homes, by which [`Route::of`] tells the `visuals.widgets` entry of each.
    pub leaf_homes: Vec<String>,
    /// The row's `only_on`: the presets it holds on alone, where none it holds on every preset
    /// but its `not_on`.
    pub only_on: Vec<String>,
    /// The row's `not_on`: the presets it does not hold on.
    pub not_on: Vec<String>,
    /// The row's `also`: the homes of the same property its sinks carry with its own.
    pub also: Vec<String>,
    pub verdict: Verdict,
    pub sinks: Vec<Sink>,
    pub tested_by: Option<String>,
    /// What checks the route a `tested_by` row names, in words a reader can follow
    /// ([`checked_by`]).
    pub checked_by: Option<String>,
    pub sub_tag: Option<String>,
    pub upstream: Option<String>,
    pub exceptions: Vec<(String, String)>,
    /// A fact about the leaf's route its sinks cannot carry (an egui limit, a reader, egui's own
    /// value where the theme states none), which Widget Info shows after the route.
    pub note: Option<String>,
}

impl Row {
    /// The row's home on `preset`, where it holds there (its `only_on` and `not_on`), else none.
    pub(crate) fn homes_on(&self, preset: &str) -> &[String] {
        let on = if self.only_on.is_empty() {
            !self.not_on.iter().any(|p| p == preset)
        } else {
            self.only_on.iter().any(|p| p == preset)
        };
        if on {
            std::slice::from_ref(&self.home)
        } else {
            &[]
        }
    }

    /// Whether the row is `home`'s, its own or one beside it (`also`), on any preset.
    fn holds(&self, home: &str) -> bool {
        self.home == home || self.also.iter().any(|also| also == home)
    }

    /// Whether the row is `home`'s or a field's of it, a text style's (`button.label(NONE).size_px`
    /// of `button.label(NONE)`).
    fn holds_within(&self, home: &str) -> bool {
        self.holds(home)
            || self
                .home
                .strip_prefix(home)
                .is_some_and(|rest| rest.starts_with('.'))
    }

    /// The widget the row's home belongs to, its first segment (`button` of
    /// `button.body(NONE).fill`, `colors` of `colors.window.background`).
    pub(crate) fn widget(&self) -> &str {
        self.home.split('.').next().unwrap_or_default()
    }
}

/// The first segments of the model's global homes (`colors.`, `typography.`, `layout.` and the
/// other groups no widget owns), whose sinkless rows the base style lists (the foundation, the
/// spec's §5.1).
pub(crate) const FOUNDATION: [&str; 7] = [
    "colors",
    "typography",
    "layout",
    "focus_ring",
    "icons",
    "caret",
    "timings",
];

/// The marks (`marks.*`, global homes no widget owns) each role's widgets draw, by the role's
/// key: the check box's check and half-checked mark (`check_box::CheckBox`), the drop-down's
/// and the expander's arrow (`combo_box::ComboBox`, `expander::Expander`; the 0.8.3 spec's E12),
/// a menu item's check mark and a submenu's arrow (`menu::Item`, `menu::SubMenu`; E3), which a
/// role lists beside its own rows.
pub(crate) const ROLE_MARKS: [(&str, &[&str]); 4] = [
    ("checkbox", &["marks.check", "marks.mixed"]),
    ("combo_box", &["marks.arrow"]),
    ("expander", &["marks.arrow"]),
    ("menu", &["marks.arrow", "marks.check"]),
];

/// The connector's test files whose `#[test]` functions hold the §13 clauses `mapping.toml`'s
/// `tested_by` names, each with its path in the connector: one file holds a clause whole.
pub(crate) const CONNECTOR_TESTS: [(&str, &str); 2] = [
    (
        include_str!("../../src/install_tests.rs"),
        "src/install_tests.rs",
    ),
    (
        include_str!("../../src/scroll/tests.rs"),
        "src/scroll/tests.rs",
    ),
];

/// What checks a per-call route whose `mapping.toml` row names `clause` in `tested_by`, a test
/// clause of the archived egui connector spec's §13 table (`T18(a)`;
/// `docs/archive/todo_v0.6.0_egui-connector-spec.md`): "checked by native-theme-egui's test
/// <name> (src/install_tests.rs)", naming the `#[test]` functions of the connector's file among
/// [`CONNECTOR_TESTS`] that hold the clause, found by it as the file names them, a function
/// name that begins with the clause in lower case (`t18_a_`) or a doc comment whose first line
/// begins with it (`T14 (b)`). Where no file holds one, the clause and the spec that
/// defines it.
pub(crate) fn checked_by(clause: &str) -> String {
    let parts = clause
        .strip_prefix('T')
        .and_then(|rest| rest.strip_suffix(')'))
        .and_then(|rest| rest.split_once('('));
    let (names, path) = parts
        .and_then(|(number, letter)| {
            let (prefix, doc) = (
                format!("t{number}_{letter}_"),
                format!("T{number} ({letter})"),
            );
            CONNECTOR_TESTS
                .iter()
                .map(|(source, path)| (clause_tests(source, &prefix, &doc), *path))
                .find(|(names, _)| !names.is_empty())
        })
        .unwrap_or_default();
    match names.as_slice() {
        [] => format!(
            "checked by the egui connector spec's §13 test {clause} \
             (docs/archive/todo_v0.6.0_egui-connector-spec.md)"
        ),
        [one] => format!("checked by native-theme-egui's test {one} ({path})"),
        [first @ .., last] => format!(
            "checked by native-theme-egui's tests {} and {last} ({path})",
            first.join(", ")
        ),
    }
}

/// The `#[test]` functions of `source` whose name begins with `prefix` or whose doc comment's
/// first line begins with `doc`, in the file's order.
fn clause_tests<'a>(source: &'a str, prefix: &str, doc: &str) -> Vec<&'a str> {
    let mut names = Vec::new();
    let (mut first_doc, mut in_doc, mut test) = (None, false, false);
    for line in source.lines().map(str::trim) {
        if let Some(text) = line.strip_prefix("///") {
            if !in_doc {
                first_doc = Some(text.trim_start());
            }
            in_doc = true;
            continue;
        }
        in_doc = false;
        if line == "#[test]" {
            test = true;
        } else if line.starts_with("#[") {
        } else if let Some(rest) = line.strip_prefix("fn ") {
            let name = rest.split(['(', '<']).next().unwrap_or_default();
            if test && (name.starts_with(prefix) || first_doc.is_some_and(|d| d.starts_with(doc))) {
                names.push(name);
            }
            (first_doc, test) = (None, false);
        } else {
            (first_doc, test) = (None, false);
        }
    }
    names
}

/// The homes no row holds, many of one route together (`mapping.toml`'s `[[groups]]`).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Group {
    /// The homes, each a name or a pattern (`native_theme_showcase_support::homes::names`).
    pub patterns: Vec<String>,
    /// What becomes of them, read as a row is; its `home` is the group's first pattern.
    pub row: Row,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Manifest {
    pub rows: Vec<Row>,
    pub groups: Vec<Group>,
    pub unwritten: Vec<(String, String)>,
}

/// The strings of a list, none where `value` is no list.
fn strings(value: Option<&toml::Value>) -> Vec<String> {
    value
        .and_then(toml::Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(toml::Value::as_str)
        .map(str::to_string)
        .collect()
}

impl Manifest {
    /// The embedded `mapping.toml`; a parse failure is shown in the inspector, never a panic.
    pub(crate) fn parse(text: &str) -> Result<Manifest, String> {
        let table: toml::Table = toml::from_str(text).map_err(|e| e.to_string())?;
        let mut rows = Vec::new();
        let mut groups = Vec::new();
        let mut unwritten = Vec::new();
        for (key, value) in table {
            if key == "groups" {
                for group in value.as_array().into_iter().flatten() {
                    let Some(entry) = group.as_table() else {
                        return Err(format!("{key}: not a table"));
                    };
                    let patterns = strings(entry.get("homes"));
                    let Some(first) = patterns.first().cloned() else {
                        return Err(format!("{key}: a group names no homes"));
                    };
                    groups.push(Group {
                        row: Self::row(first, entry)?,
                        patterns,
                    });
                }
                continue;
            }
            let Some(entry) = value.as_table() else {
                return Err(format!("{key}: not a table"));
            };
            if key == "unwritten" {
                for (path, reason) in entry {
                    unwritten.push((
                        path.clone(),
                        reason.as_str().unwrap_or_default().to_string(),
                    ));
                }
                continue;
            }
            rows.push(Self::row(key, entry)?);
        }
        rows.sort_by(|a, b| a.home.cmp(&b.home));
        let leaf_homes: Vec<Vec<String>> = rows
            .iter()
            .map(|row| {
                rows.iter()
                    .filter(|other| other.leaves.iter().any(|l| row.leaves.contains(l)))
                    .map(|other| other.home.clone())
                    .collect()
            })
            .collect();
        for (row, homes) in rows.iter_mut().zip(leaf_homes) {
            row.leaf_homes = homes;
        }
        Ok(Manifest {
            rows,
            groups,
            unwritten,
        })
    }

    /// The row of `home`, as `entry` states it.
    fn row(home: String, entry: &toml::Table) -> Result<Row, String> {
        let verdict = match entry.get("verdict").and_then(toml::Value::as_str) {
            Some("direct") => Verdict::Direct,
            Some("scoped") => Verdict::Scoped,
            Some("derived") => Verdict::Derived,
            Some("unmappable") => Verdict::Unmappable,
            other => return Err(format!("{home}: verdict {other:?}")),
        };
        let string = |name: &str| {
            entry
                .get(name)
                .and_then(toml::Value::as_str)
                .map(str::to_string)
        };
        let sinks = entry
            .get("sinks")
            .and_then(toml::Value::as_array)
            .map(|sinks| {
                sinks
                    .iter()
                    .filter_map(toml::Value::as_table)
                    .map(|s| {
                        let field = |name: &str| {
                            s.get(name)
                                .and_then(toml::Value::as_str)
                                .map(str::to_string)
                        };
                        Sink {
                            path: field("path").unwrap_or_default(),
                            scope: field("scope"),
                            variant: field("variant"),
                            surface: field("surface"),
                            when: field("when"),
                        }
                    })
                    .collect()
            })
            .unwrap_or_default();
        let exceptions = entry
            .get("exceptions")
            .and_then(toml::Value::as_array)
            .map(|list| {
                list.iter()
                    .filter_map(toml::Value::as_array)
                    .map(|pair| {
                        (
                            pair.first()
                                .and_then(toml::Value::as_str)
                                .unwrap_or_default()
                                .to_string(),
                            pair.get(1)
                                .and_then(toml::Value::as_str)
                                .unwrap_or_default()
                                .to_string(),
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();
        let tested_by = string("tested_by");
        let leaves = match entry.get("leaf") {
            Some(toml::Value::String(one)) => vec![one.clone()],
            many => strings(many),
        };
        Ok(Row {
            home,
            leaves,
            leaf_homes: Vec::new(),
            only_on: strings(entry.get("only_on")),
            not_on: strings(entry.get("not_on")),
            also: strings(entry.get("also")),
            verdict,
            sinks,
            checked_by: tested_by.as_deref().map(checked_by),
            tested_by,
            sub_tag: string("sub_tag"),
            upstream: string("upstream"),
            exceptions,
            note: string("note"),
        })
    }

    /// What holds `home` where neither it nor a field of it has a row of its own: the row of the
    /// entry it is a field of (`dialog.header_padding` of its `.top`), else the first group one
    /// of whose patterns names it, or the size of the text style it is.
    fn held_elsewhere(&self, home: &str) -> Option<&Row> {
        let entry = self.rows.iter().find(|row| {
            home.strip_prefix(&row.home)
                .is_some_and(|rest| rest.starts_with(['.', '[']))
        });
        let size = format!("{home}.size_px");
        entry.or_else(|| {
            let held = |p: &String| names(p, home) || names(p, &size);
            let group = self.groups.iter().find(|g| g.patterns.iter().any(held));
            group.map(|group| &group.row)
        })
    }

    fn base_rows(&self) -> impl Iterator<Item = &Row> {
        self.rows.iter().filter(|r| {
            r.sinks
                .iter()
                .any(|s| s.scope.is_none() && s.surface.is_none())
                || (r.sinks.is_empty() && FOUNDATION.contains(&r.widget()))
        })
    }

    /// §10.4's rule, by home (a Widget Info leaf is a home): a role lists the rows of its own
    /// widget's homes, every row scoped to it, the marks its widgets draw ([`ROLE_MARKS`]) and
    /// the base style's rows (a cell carries what its role does not write, §3.4); a surface lists the rows with a sink on it and every row
    /// of the widgets those homes belong to; the base style lists the base owners and the
    /// sinkless rows of the foundation's homes ([`FOUNDATION`]).
    pub(crate) fn rows_for(&self, seam: &Seam) -> Vec<&Row> {
        let mut out: Vec<&Row> = match seam {
            Seam::Base => self.base_rows().collect(),
            Seam::Role(role, _) => {
                let key = role.key();
                let marks = ROLE_MARKS
                    .iter()
                    .filter(|(role, _)| *role == key)
                    .flat_map(|(_, homes)| homes.iter());
                let marks: Vec<&str> = marks.copied().collect();
                self.rows
                    .iter()
                    .filter(|r| {
                        r.widget() == key
                            || r.sinks.iter().any(|s| s.scope.as_deref() == Some(key))
                            || marks.contains(&r.home.as_str())
                    })
                    .chain(self.base_rows())
                    .collect()
            }
            Seam::Surface(surface) => {
                let key = surface.key();
                let widgets: Vec<&str> = self
                    .rows
                    .iter()
                    .filter(|r| r.sinks.iter().any(|s| s.surface.as_deref() == Some(key)))
                    .map(Row::widget)
                    .collect();
                self.rows
                    .iter()
                    .filter(|r| widgets.contains(&r.widget()))
                    .collect()
            }
        };
        out.sort_by(|a, b| a.home.cmp(&b.home));
        out.dedup_by(|a, b| a.home == b.home);
        out
    }
}

/// A 0.8.0 resolved theme as Widget Info and the Theme Map read it: the theme, and its
/// serialised form (`values::theme_json`), which `values::home_value` walks beside
/// it.
#[derive(Clone, Debug)]
pub(crate) struct InfoTheme {
    pub theme: ResolvedTheme,
    pub json: serde_json::Value,
}

impl InfoTheme {
    /// `theme` with its serialised form.
    pub(crate) fn new(theme: ResolvedTheme) -> Result<Self, String> {
        let json = support_values::theme_json(&theme)?;
        Ok(Self { theme, json })
    }

    /// The value of `home` as Widget Info shows it, each text style's family as `family` labels
    /// it (`values::home_value`); a home of no known name as the error that says so.
    pub(crate) fn value(
        &self,
        home: &str,
        family: &dyn Fn(&str, &StatedFont) -> String,
    ) -> (String, Option<Color>) {
        match home_value(home, &self.theme, &self.json, family) {
            Ok(value) => (value.text, value.colour),
            Err(error) => (format!("error: {error}"), None),
        }
    }
}

/// The installed 0.8.0 theme the pages draw in `ctx`, the one Widget Info shows
/// (`OldAtlas::shown`: the scheme egui draws, for an inactive window while the viewport is
/// unfocused), with its serialised form; an error where the atlas holds none.
pub(crate) fn info_theme(atlas: &OldAtlas, ctx: &egui::Context) -> Result<InfoTheme, String> {
    let resolved = atlas
        .shown(ctx)
        .ok_or("the atlas holds no 0.8.0 theme, which Widget Info reads")?;
    InfoTheme::new(resolved.clone())
}

/// [`info_theme`] for each scheme, for an active and an inactive window, made on first use and
/// kept until the next install: Widget Info and the Theme Map read it on every pass. Each is on
/// the heap: an [`InfoTheme`] holds a whole theme, and the application would be too large for
/// the stack.
#[derive(Default)]
pub(crate) struct JsonCache {
    /// `[light, dark]`, each `[active, inactive]`.
    cells: [[KeptTheme; 2]; 2],
}

/// One of a [`JsonCache`]'s, made on first use.
type KeptTheme = std::cell::OnceCell<Box<Result<InfoTheme, String>>>;

impl JsonCache {
    /// [`info_theme`] of the theme the pages draw in `ctx`.
    pub(crate) fn get(&self, atlas: &OldAtlas, ctx: &egui::Context) -> &Result<InfoTheme, String> {
        let [light, dark] = &self.cells;
        let [active, inactive] = match ctx.theme() {
            egui::Theme::Light => light,
            egui::Theme::Dark => dark,
        };
        let cell = if OldAtlas::shows_inactive(ctx) {
            inactive
        } else {
            active
        };
        cell.get_or_init(|| Box::new(info_theme(atlas, ctx)))
    }
}

/// A text style's family as the theme states it, the Theme Map's label of it.
pub(crate) fn as_stated(_: &str, font: &StatedFont) -> String {
    font.family.clone()
}

/// A sink as it prints: `path @scope[/variant]`, `path @surface`, or `path @base style`,
/// its `when` after it in parentheses.
fn sink_text(sink: &Sink) -> String {
    let at = match (&sink.scope, &sink.variant, &sink.surface) {
        (Some(scope), Some(variant), _) => format!("@{scope}/{variant}"),
        (Some(scope), None, _) => format!("@{scope}"),
        (None, _, Some(surface)) => format!("@{surface}"),
        (None, _, None) => "@base style".to_string(),
    };
    match &sink.when {
        Some(when) => format!("{} {at} ({when})", sink.path),
        None => format!("{} {at}", sink.path),
    }
}

/// Whether `sink` writes into the cell or frame `seam` is.
fn sink_on(sink: &Sink, seam: &Seam) -> bool {
    match seam {
        Seam::Base => sink.scope.is_none() && sink.surface.is_none(),
        Seam::Role(role, variant) => {
            sink.scope.as_deref() == Some(role.key())
                && sink.variant.as_deref().unwrap_or("normal") == variant.key()
        }
        Seam::Surface(surface) => sink.surface.as_deref() == Some(surface.key()),
    }
}

/// Where a sink is, in words: the role's scope, the surface's frame, or the base style.
fn seam_place(seam: &Seam) -> String {
    match seam {
        Seam::Base => "base style".to_string(),
        Seam::Role(role, variant) => match variant.key() {
            "normal" => format!("Role::{role:?} scope"),
            key => format!("Role::{role:?} ({key}) scope"),
        },
        Seam::Surface(surface) => format!("Surface::{surface:?} frame"),
    }
}

/// How egui applies one `mapping.toml` row to an instance drawn with `seams`.
enum Route {
    /// A style or frame field: where, and the field.
    Sink(String),
    /// No `Style` or `Frame` field: the call site applies it, as the named tests check
    /// ([`checked_by`]).
    PerCall(String),
    /// The companion crate paints it.
    Widgets(String),
    /// The connector applies it through a call of its own, no `Style` field: which, and what egui
    /// has instead.
    Connector(String),
    /// Not reachable: why.
    Lost(String),
}

/// The `visuals.widgets` entry egui draws a home's state in, where its state names one: an open
/// state the `open` entry, a press the `active` one, a hover the `hovered` one, in that order
/// (an open combo box under the pointer is drawn open); `None` for a home of no such state.
fn widget_entry(home: &str) -> Option<&'static str> {
    let (_, query) = home.split_once('(')?;
    let state = query.split([')', ';']).next()?;
    let flags: Vec<&str> = state.split('|').collect();
    [
        ("OPEN", "open"),
        ("PRESSED", "active"),
        ("HOVER", "hovered"),
    ]
    .into_iter()
    .find(|(flag, _)| flags.contains(flag))
    .map(|(_, entry)| entry)
}

impl Route {
    /// How egui applies `row` to `home`, its home or a field of it, on an instance drawn with
    /// `seams`. Where the homes of the row's 0.7.2 leaf are drawn in different `visuals.widgets`
    /// entries ([`Row::leaf_homes`], [`widget_entry`]), only the sinks of `home`'s entry are its
    /// route.
    fn of(row: &Row, home: &str, seams: &[Seam]) -> Self {
        if row.verdict == Verdict::Unmappable {
            let upstream = row.upstream.as_deref().unwrap_or_default();
            if let Some(widget) = upstream.strip_prefix("native-theme-egui-widgets: ") {
                let widget = widget.split(';').next().unwrap_or(widget);
                return Route::Widgets(widget.to_string());
            }
            if let Some(call) = upstream.strip_prefix("native-theme-egui: ") {
                return Route::Connector(call.to_string());
            }
            let why = if let Some(rest) = upstream.strip_prefix("none: ") {
                rest.to_string()
            } else if let Some(rest) = upstream.strip_prefix("egui: ") {
                format!("egui lacks {rest}")
            } else if let Some(rest) = upstream.strip_prefix("native-theme: ") {
                format!("native-theme lacks {rest}")
            } else {
                format!("egui lacks {upstream}")
            };
            return Route::Lost(why);
        }
        if let Some(check) = &row.checked_by {
            return Route::PerCall(check.clone());
        }
        let mut entries: Vec<&str> = row
            .leaf_homes
            .iter()
            .filter_map(|h| widget_entry(h))
            .collect();
        entries.sort_unstable();
        entries.dedup();
        let sinks: Vec<&Sink> = match widget_entry(home) {
            Some(entry) if entries.len() > 1 => {
                let infix = format!(".widgets.{entry}.");
                let own: Vec<&Sink> = row
                    .sinks
                    .iter()
                    .filter(|s| s.path.contains(&infix))
                    .collect();
                if own.is_empty() {
                    row.sinks.iter().collect()
                } else {
                    own
                }
            }
            _ => row.sinks.iter().collect(),
        };
        // The instance's own cells and frames first; a role's cell carries what the role does
        // not write from the base style (§3.4).
        let mut on: Vec<(&Seam, &Sink)> = seams
            .iter()
            .flat_map(|seam| {
                sinks
                    .iter()
                    .copied()
                    .filter(move |s| sink_on(s, seam))
                    .map(move |s| (seam, s))
            })
            .collect();
        if on.is_empty() {
            on = sinks
                .iter()
                .copied()
                .filter(|s| sink_on(s, &Seam::Base))
                .map(|s| (&Seam::Base, s))
                .collect();
        }
        // An unconditional sink before one written only under a condition.
        on.sort_by_key(|(_, s)| s.when.is_some());
        match on.first() {
            Some((seam, sink)) => {
                let more = match on.len().saturating_sub(1) {
                    0 => String::new(),
                    n => format!(" (+{n} more)"),
                };
                Route::Sink(format!("{}, {}{more}", seam_place(seam), sink.path))
            }
            None => match sinks.first() {
                Some(sink) => Route::Sink(sink_text(sink)),
                None => Route::PerCall("no test named".to_string()),
            },
        }
    }

    /// The route in full, as the line under a row reads.
    fn line(&self) -> String {
        match self {
            Route::Sink(sink) => format!("egui: {sink}"),
            Route::PerCall(check) => format!("egui: per call, no Style field; {check}"),
            Route::Widgets(widget) => format!("egui: native-theme-egui-widgets {widget} paints it"),
            Route::Connector(call) => format!("egui: no Style field; native-theme-egui's {call}"),
            Route::Lost(why) => format!("not reachable: {why}"),
        }
    }

    /// The route in a word or two, for a part of a whole font or text-scale entry.
    fn short(&self) -> String {
        match self {
            Route::Sink(sink) => sink.clone(),
            Route::PerCall(_) => "per call".to_string(),
            Route::Widgets(_) => "native-theme-egui-widgets".to_string(),
            Route::Connector(_) => "native-theme-egui".to_string(),
            Route::Lost(_) => "not reachable".to_string(),
        }
    }
}

/// The line under a row: how egui applies `home` to an instance drawn with `seams`, from the
/// `mapping.toml` row of the home; a text style named
/// whole by its size's route, then the fields whose route differs; a home no row is for by what
/// holds it else ([`Manifest::held_elsewhere`]); the icon homes, which no
/// `Style` field carries, by the showcase's loader.
pub(crate) fn how_line(manifest: &Manifest, home: &str, seams: &[Seam]) -> String {
    how_line_with(manifest, home, seams, &[])
}

/// [`how_line`], where a text style named whole has fields the showcase applies per call
/// (`per_call`: the field's home, and its route after "per call, "), each such field by that
/// route in place of its `mapping.toml` row's.
fn how_line_with(
    manifest: &Manifest,
    home: &str,
    seams: &[Seam],
    per_call: &[(&str, &str)],
) -> String {
    if matches!(home, "icons.set" | "icons.theme") {
        return "egui: the showcase loads its icons from it (demo::role_image)".to_string();
    }
    if let Some(row) = manifest.rows.iter().find(|r| r.holds(home)) {
        return Route::of(row, home, seams).line();
    }
    let part = |name: &'static str| {
        let field = format!("{home}.{name}");
        if let Some((_, how)) = per_call.iter().find(|(h, _)| *h == field) {
            let short = format!("per call, {how}");
            return Some((name, format!("egui: {short}"), short));
        }
        manifest.rows.iter().find(|r| r.holds(&field)).map(|row| {
            let route = Route::of(row, &field, seams);
            (name, route.line(), route.short())
        })
    };
    let mut parts = ["size_px", "family", "weight", "style", "line_height"]
        .into_iter()
        .filter_map(part);
    let Some((_, main, main_short)) = parts.next() else {
        return manifest.held_elsewhere(home).map_or_else(
            || "not reachable: no mapping.toml row holds it".to_string(),
            |row| Route::of(row, home, seams).line(),
        );
    };
    let mut rest: Vec<(String, Vec<&str>)> = Vec::new();
    for (name, _, short) in parts {
        if short == main_short {
            continue;
        }
        match rest.iter_mut().find(|(s, _)| *s == short) {
            Some((_, names)) => names.push(name),
            None => rest.push((short, vec![name])),
        }
    }
    let mut line = main;
    for (short, names) in rest {
        line.push_str(&format!("; {}: {short}", names.join(", ")));
    }
    line
}

/// The route of `layout.border_width` on a list's or a table's row or frame: the hovered row's
/// outline takes its width from the highlight, per call in the widget crate's table, which its
/// list is one of.
const TABLE_ROW_EDGE: &str = "egui: per call, not this: the hovered row's outline is \
     list.highlight(HOVER).stroke, its width included (native-theme-egui-widgets \
     table::Rows::row)";
/// The route of a hovered table row's outline colour.
const TABLE_ROW_OUTLINE: &str = "egui: per call, the hovered row's outline, \
     list.highlight(HOVER).stroke (native-theme-egui-widgets table::Rows::row)";
/// The route of a table row's top and bottom padding.
const TABLE_ROW_HEIGHT: &str = "egui: per call, the row's height where \
     list.row(NONE).min_size[1] is unstated: its line box and this padding, less the cell margin \
     above and below (native-theme-egui-widgets table::Look::row_height)";
/// The route of a list row's top and bottom padding.
const ROW_PADDING_HEIGHT: &str = "egui: per call, the row's height, above and below its line \
     box, where list.row(NONE).min_size[1] is unstated or the text scale is above 1 \
     (native-theme-egui-widgets table::Look::row_height)";
/// The route of a list row's left padding.
const LIST_ROW_INSET: &str = "egui: per call, how far in the row's text begins \
     (native-theme-egui-widgets list::List)";
/// The route of a list row's right padding.
const LIST_ROW_RIGHT: &str = "egui: per call, how far from the row's right edge the room of its \
     text ends (native-theme-egui-widgets list::List)";
/// The route of a row's top and bottom padding on the table's header: the row's padding is the
/// cell margin, which the header takes where it states no side of its own.
const TABLE_HEADER_HEIGHT: &str = "egui: per call, the header's height where \
     list.header(NONE).min_size[1] is unstated: its line box and list.header(NONE).padding, this \
     padding, the cell margin, where that states no side, less the margin \
     (native-theme-egui-widgets table::Look::header_height)";
/// The route of a row's left and right padding on the table's header, as
/// [`TABLE_HEADER_HEIGHT`].
const TABLE_HEADER_SIDE: &str = "egui: per call, the side of a title, this padding, the cell \
     margin, where list.header(NONE).padding states none there (native-theme-egui-widgets \
     table::Look::title)";
/// The route of the line between two titles.
const TABLE_TITLE_LINE: &str = "egui: per call, the line between two titles, \
     list.header_separator(NONE).min_size[0] wide, from the header's top to the line under it \
     (native-theme-egui-widgets table::Look::title)";

/// The route of a selected list row's `colors.selection.unfocused_background`, per call in the
/// widget crate's `table::Rows::row`, which its list's rows are.
const SELECTED_ROW_UNFOCUSED_FILL: &str = "egui: per call, the selected row's highlight while \
     the list or its window is not focused, where the theme states no list.interaction while \
     another widget has the focus or the window is not active, list.highlight's query with \
     UNFOCUSED_VIEW where a rule states it for that state (native-theme-egui-widgets \
     table::Rows::row)";
/// The route of a selected list row's `colors.selection.unfocused_foreground`, as
/// [`SELECTED_ROW_UNFOCUSED_FILL`].
const SELECTED_ROW_UNFOCUSED_TEXT: &str = "egui: per call, the selected row's text colour while \
     the list or its window is not focused, where the theme states no list.interaction while \
     another widget has the focus or the window is not active, list.item_label's query with \
     UNFOCUSED_VIEW where a rule states it for that state (native-theme-egui-widgets \
     table::Look::body)";
/// The route of a selected table row's `colors.selection.unfocused_background`: the table is
/// focused while a widget inside it has the focus in an active window, and where the theme states
/// no `list.interaction` while none outside it has it (`table::Table::focused`).
const SELECTED_TABLE_ROW_UNFOCUSED_FILL: &str = "egui: per call, the selected row's highlight \
     while the table or its window is not focused, where the theme states no list.interaction \
     while another widget has the focus or the window is not active, list.highlight's query with \
     UNFOCUSED_VIEW where a rule states it for that state (native-theme-egui-widgets \
     table::Rows::row)";
/// The route of a selected table row's `colors.selection.unfocused_foreground`, as
/// [`SELECTED_TABLE_ROW_UNFOCUSED_FILL`].
const SELECTED_TABLE_ROW_UNFOCUSED_TEXT: &str = "egui: per call, the selected row's text \
     colour while the table or its window is not focused, where the theme states no \
     list.interaction while another widget has the focus or the window is not active, \
     list.item_label's query with UNFOCUSED_VIEW where a rule states it for that state \
     (native-theme-egui-widgets table::Look::body)";
/// The route of the table frame's corner radius.
const TABLE_FRAME_CORNERS: &str = "egui: per call, the frame's corner radius, drawn after the \
     rows over the backdrop outside its arcs (native-theme-egui-widgets table::Table)";
/// The route of the table frame's line width.
const TABLE_FRAME_LINE: &str = "egui: per call, the frame's line width, the line drawn once \
     after the rows (native-theme-egui-widgets table::Table)";
/// The route of the frame's radius on a fill that meets it: the table style's corners.
const TABLE_FILL_CORNERS: &str = "egui: per call, the corners of a fill that meets the frame at \
     the frame's inner radius, this less list.container(NONE).stroke.width and its padding, the \
     list scope's table style's corner radius (native-theme-egui-widgets table::Table)";
/// The route of the frame's line width on a fill that meets it, as [`TABLE_FILL_CORNERS`].
const TABLE_FILL_LINE: &str = "egui: per call, taken off the frame's radius for the corners of \
     a fill that meets the frame (native-theme-egui-widgets table::Table)";
/// The route of `list.rows_end_at_last_column` on the table (K256).
pub(crate) const TABLE_ROWS_END: &str = "egui: per call, where it is false the rows' fills, the \
     highlight and egui_extras' lines above and below each row run across the view beside the \
     last column; true, and unstated, they end at the last column's far edge, as egui_extras' \
     own; nothing is drawn below the last row either way (native-theme-egui-widgets table::Table, \
     Look::finish_rows)";
/// The route of `list.grid_line_after_last_column` on the table (K256).
pub(crate) const TABLE_FAR_LINE: &str = "egui: per call, where it is true the grid's line at the \
     last column's far edge too, across the rows, in the column line's colour and width; false, \
     and unstated, egui_extras' own lines between two columns alone (native-theme-egui-widgets \
     table::Table)";

/// The route of the menu bar's own line (GN-48).
pub(crate) const MENU_BAR_LINE: &str = "egui: per call, native-theme-egui paint_edges draws the \
     bar's line on each side the theme states one, outside the bar's padding, the menu bar panel \
     taller or wider by it (chrome::menu_panel); none where unstated";

/// The route of the scroll bar thumb's corners, which the atlas writes as the scroll bar scope's
/// radius, which no `mapping.toml` row holds.
const THUMB_CORNERS: &str = "egui: the scroll bar scope's corner_radius, the thumb's and its \
     trough's, where stated; else layout.corner_radius's (native-theme-egui mapping/build.rs, \
     thumb_radius; style/derived.rs, scrollbar_radii); native_scroll rounds the thumb by those of \
     its state (src/scroll.rs)";
/// The route of the thumb's corners in a view without the focus.
const UNFOCUSED_THUMB_CORNERS: &str = "native-theme-egui native_scroll rounds the thumb by it in a \
     view without the focus (src/scroll.rs); a ScrollArea the application shows itself rounds it \
     by scrollbar.thumb(NONE).corners";

/// The route of the segmented control's separator colour on a divider: the companion crate's
/// control paints its dividers in it.
const SEGMENT_DIVIDER: &str = "egui: native-theme-egui-widgets SegmentedControl paints its \
     dividers in it where stated, else in its outline's colour, the scope's \
     segmented_control.track(NONE).stroke.color (native-theme-egui-widgets segmented_control.rs, \
     Look::of, Outline::paint_lines)";

/// The route of a flat button's hovered outline (the Pages menu button, the Copy box), which
/// `flat_button` lays over the scope's hovered entry per call, not the atlas's push button row.
pub(crate) const FLAT_HOVER_EDGE: &str = "egui: per call, the flat button's outline under the pointer, \
     button.body(HOVER; variant=Flat).stroke.color where a rule states it for HOVER, else egui's \
     own treatment of the hover (native-theme-eguiflat_button; demo::flat)";
/// The route of a flat button's pressed outline, as [`FLAT_HOVER_EDGE`]: egui draws pressed and
/// focused alike, in its one `active` entry, which takes the pressed outline alone.
pub(crate) const FLAT_PRESSED_EDGE: &str = "egui: per call, the flat button's outline pressed or focused, \
     egui's one active entry: button.body(PRESSED; variant=Flat).stroke.color where a rule \
     states it for PRESSED, else egui's own treatment of the press; a keyboard focus is the \
     install plugin's ring (native-theme-eguiflat_button; demo::flat)";
/// The route of a flat button's hovered outline width, as [`FLAT_HOVER_EDGE`].
pub(crate) const FLAT_HOVER_WIDTH: &str = "egui: per call, the flat button's outline width under the \
     pointer, button.body(HOVER; variant=Flat).stroke.width where a rule states the stroke for \
     HOVER, else egui's own treatment of the hover (native-theme-eguiflat_button; \
     demo::flat)";
/// The route of a flat button's outline width pressed or focused, as [`FLAT_PRESSED_EDGE`].
pub(crate) const FLAT_PRESSED_WIDTH: &str = "egui: per call, the flat button's outline width \
     pressed or focused, egui's one active entry: button.body(PRESSED; variant=Flat).stroke.width \
     where a rule states the stroke for PRESSED, else egui's own treatment of the press \
     (native-theme-eguiflat_button; demo::flat)";
/// The route of a flat button's focused outline: not egui's `active` entry, which takes the
/// pressed one alone.
pub(crate) const FLAT_FOCUS_PEN: &str = "egui: not drawn on a flat button of egui's own: its one \
     active entry, pressed or focused, takes button.body(PRESSED; variant=Flat).stroke alone, and \
     a keyboard focus is the install plugin's ring (native-theme-eguiflat_button; demo::flat); \
     native-theme-egui-widgets Button draws it as stated for FOCUS_VISIBLE";
/// The route of a flat button's fill under the pointer.
pub(crate) const FLAT_HOVER_FILL: &str = "egui: per call, the flat button's fill under the \
     pointer, visuals.widgets.hovered.weak_bg_fill, button.body(HOVER; variant=Flat).fill where a \
     rule states it for HOVER, else egui's own treatment of the hover (native-theme-egui \
     flat_button; demo::flat)";
/// The route of a flat button's fill pressed or focused, egui's one `active` entry.
pub(crate) const FLAT_PRESSED_FILL: &str = "egui: per call, the flat button's fill pressed or \
     focused, egui's one active entry, visuals.widgets.active.weak_bg_fill, button.body(PRESSED; \
     variant=Flat).fill where a rule states it for PRESSED, else egui's own treatment of the \
     press (native-theme-eguiflat_button; demo::flat)";
/// The route of a flat button's label colour under the pointer.
pub(crate) const FLAT_HOVER_LABEL: &str = "egui: per call, the flat button's label colour under \
     the pointer, visuals.widgets.hovered.fg_stroke, button.label(HOVER; variant=Flat).color \
     where a rule states it for HOVER, else egui's own treatment of the hover \
     (native-theme-eguiflat_button; demo::flat)";
/// The route of a flat button's label colour pressed or focused, egui's one `active` entry.
pub(crate) const FLAT_PRESSED_LABEL: &str = "egui: per call, the flat button's label colour \
     pressed or focused, egui's one active entry, visuals.widgets.active.fg_stroke, \
     button.label(PRESSED; variant=Flat).color where a rule states it for PRESSED, else egui's \
     own treatment of the press (native-theme-eguiflat_button; demo::flat)";

/// The route of the push button's hovered and pressed fills on the Pages menu button, which
/// `flat_button` replaces in the scope per call.
pub(crate) const FLAT_PUSH_FILL: &str = "not drawn: flat_button lays the flat button's own \
     fills over the scope's hovered and active entries in its place, button.body(HOVER; \
     variant=Flat).fill and button.body(PRESSED; variant=Flat).fill where a rule states them for \
     the state, else egui's own treatment of the state (native-theme-eguiflat_button; \
     demo::flat)";
/// As [`FLAT_PUSH_FILL`], of the push button's hovered and pressed labels.
pub(crate) const FLAT_PUSH_LABEL: &str = "not drawn: flat_button lays the flat button's \
     own labels over the scope's hovered and active entries in its place, button.label(HOVER; \
     variant=Flat).color and button.label(PRESSED; variant=Flat).color where a rule states them \
     for the state, else egui's own treatment of the state (native-theme-eguiflat_button; \
     demo::flat)";
/// As [`FLAT_PUSH_FILL`], of the push button's hovered and pressed outlines.
pub(crate) const FLAT_PUSH_EDGE: &str = "not drawn: flat_button lays the flat button's own \
     outlines over the scope's hovered and active entries in its place, button.body(HOVER; \
     variant=Flat).stroke.color and button.body(PRESSED; variant=Flat).stroke.color where a rule \
     states them for the state, else egui's own treatment of the state (native-theme-egui \
     flat_button; demo::flat)";

/// The route of the Pages menu button's caret's colour: the caret is loaded tinted before the
/// flat button's states are laid over the scope, in the flat button's icon colour of the state
/// of the button's previous response where stated.
pub(crate) const MENU_ICON_COLOUR: &str = "egui: per call, the colour the caret loads in, \
     button.icon(NONE; variant=Flat).color where stated, a colour stated at rest holding under \
     the pointer and pressed where no rule states one for the state, as egui changes an image in \
     no state; else the text colour of the Ui it is laid out in, visuals.text_color() \
     (chrome::toggle_icon_colour, demo::loaded_in, demo::role_image; chrome::page_tabs)";
/// The route of the Pages menu button's caret's colour under the pointer.
pub(crate) const MENU_ICON_HOVER: &str = "egui: per call, the colour the caret loads in under \
     the pointer, in the state of the menu button's previous response, where stated \
     (chrome::toggle_icon_colour, as demo::tool_icon_color the tool buttons'; chrome::page_tabs)";
/// The route of the Pages menu button's caret's colour pressed.
pub(crate) const MENU_ICON_PRESSED: &str = "egui: per call, the colour the caret loads in \
     pressed, in the state of the menu button's previous response, where stated \
     (chrome::toggle_icon_colour, as demo::tool_icon_color the tool buttons'; chrome::page_tabs)";
/// The route of the flat button's label colour at rest on the Pages menu button's caret.
pub(crate) const MENU_ICON_LABEL: &str = "not drawn: the caret loads in the flat button's icon \
     colour of the button's state where stated (chrome::toggle_icon_colour), else in the text \
     colour of the Ui it is laid out in, visuals.text_color(), never in the flat button's label \
     (demo::role_image; chrome::page_tabs)";
/// The route of the side-panel toggle's label colours on its icon, which loads in the toggle's
/// label where the theme states no icon colour.
pub(crate) const TOGGLE_ICON_LABEL: &str = "egui: per call, the colour the toggle's icon loads in \
     where the theme states no button.icon colour for the toggle's state: the closed toggle's \
     label's, or the open one's where a rule states it for CHECKED, else egui's own selected \
     button's (chrome::toggle_icon_colour, chrome::toggle_label_colour)";

/// The route of Widget Info's Copy box's corners, which `info::widget_tab` takes from the push
/// button.
const COPY_CORNERS_NOT_LAYOUT: &str = "not drawn: info::widget_tab rounds the Copy box by \
     button.body(NONE).corners where stated, else by the scope's own \
     visuals.widgets.inactive.corner_radius, not by layout.corner_radius";

/// The route of Widget Info's Copy box's top padding, which `info::widget_tab` lays out per side
/// ([`copy_padding`]).
pub(crate) const COPY_PAD_TOP: &str = "egui: per call, info::widget_tab pads the Copy box above \
     its label by button.body(NONE).padding.top where stated, else by the scope's own \
     spacing.button_padding.y (info::copy_padding)";
/// As [`COPY_PAD_TOP`], of the right side.
pub(crate) const COPY_PAD_RIGHT: &str = "egui: per call, info::widget_tab pads the Copy box right \
     of its label by button.body(NONE).padding.right where stated, else by the scope's own \
     spacing.button_padding.x (info::copy_padding)";
/// As [`COPY_PAD_TOP`], of the bottom side.
pub(crate) const COPY_PAD_BOTTOM: &str = "egui: per call, info::widget_tab pads the Copy box \
     below its label by button.body(NONE).padding.bottom where stated, else by the scope's own \
     spacing.button_padding.y (info::copy_padding)";
/// As [`COPY_PAD_TOP`], of the left side.
pub(crate) const COPY_PAD_LEFT: &str = "egui: per call, info::widget_tab pads the Copy box left \
     of its label by button.body(NONE).padding.left where stated, else by the scope's own \
     spacing.button_padding.x (info::copy_padding)";
/// The route of the flat button's padding on Widget Info's Copy box, which the push button's pads.
pub(crate) const COPY_PAD_FLAT: &str = "not drawn: info::widget_tab pads the Copy box by the \
     push button's button.body(NONE).padding sides in its place, not the flat variant's \
     (info::copy_padding)";

/// The route of a disabled checked box's own label colour.
const CHECKED_DISABLED_LABEL: &str = "egui: the check box's SelectedDisabled cell's text, \
     visuals.override_text_color, checkbox.label(DISABLED|CHECKED).color where a rule states it \
     for DISABLED by 0.8.0 spec §2's two queries, else the Disabled cell's, \
     checkbox.label(DISABLED).color where stated; on a stated disabled fill with no disabled mark \
     stated, the mark too, visuals.widgets.inactive.fg_stroke; faded by the scope's \
     disabled_alpha (native-theme-egui next/build.rs, variant_source; style/variants.rs, \
     selected_disabled_cell; egui-0.37.0 src/ui.rs:523-529, Ui::disable)";

/// The route of a flat button's own label colour at rest, which egui does not read.
pub(crate) const FLAT_REST_LABEL: &str = "not drawn: flat_button lays only the hovered, \
     pressed and focused states over the scope; at rest the flat button is lettered in the \
     scope's own text (native-theme-eguiflat_button; demo::flat)";

/// The route of a flat button's own corners, which egui does not read.
pub(crate) const FLAT_REST_CORNERS: &str = "not drawn: flat_button writes no corner \
     radius; the flat button is rounded by the scope's own (native-theme-eguiflat_button; \
     demo::flat)";

/// The homes of a flat button's own states, which `flat_button` lays over the scope per
/// call from the installed 0.8.0 theme and no `mapping.toml` row holds, each with its route. Only
/// the flat buttons ([`FLAT_BUTTONS`]) take them; the side-panel toggle is the widgets crate's
/// ([`WIDGET_BUTTONS`]).
pub(crate) const FLAT_BUTTON_ROUTES: [(&str, &str); 12] = [
    ("button.label(NONE; variant=Flat).color", FLAT_REST_LABEL),
    ("button.body(NONE; variant=Flat).corners", FLAT_REST_CORNERS),
    ("button.body(HOVER; variant=Flat).fill", FLAT_HOVER_FILL),
    ("button.body(PRESSED; variant=Flat).fill", FLAT_PRESSED_FILL),
    ("button.label(HOVER; variant=Flat).color", FLAT_HOVER_LABEL),
    (
        "button.label(PRESSED; variant=Flat).color",
        FLAT_PRESSED_LABEL,
    ),
    (
        "button.body(HOVER; variant=Flat).stroke.color",
        FLAT_HOVER_EDGE,
    ),
    (
        "button.body(PRESSED; variant=Flat).stroke.color",
        FLAT_PRESSED_EDGE,
    ),
    (
        "button.body(HOVER; variant=Flat).stroke.width",
        FLAT_HOVER_WIDTH,
    ),
    (
        "button.body(PRESSED; variant=Flat).stroke.width",
        FLAT_PRESSED_WIDTH,
    ),
    (
        "button.body(FOCUS_VISIBLE; variant=Flat).stroke.color",
        FLAT_FOCUS_PEN,
    ),
    (
        "button.body(FOCUS_VISIBLE; variant=Flat).stroke.width",
        FLAT_FOCUS_PEN,
    ),
];

/// The flat buttons drawn in `demo::flat` alone, by id, whose elements take
/// [`FLAT_BUTTON_ROUTES`]: the Pages menu button and Widget Info's Copy.
const FLAT_BUTTONS: [&str; 2] = ["chrome.page_tabs.menu", "chrome.info.copy"];

/// The tool buttons, by id, whose elements and icons' elements take [`TOOL_BUTTON_ROUTES`].
const TOOL_BUTTONS: [&str; 8] = [
    "chrome.toolbar.command_palette",
    "chrome.toolbar.reload_theme",
    "chrome.toolbar.preferences",
    "basic.icons.copy",
    "basic.icons.paste",
    "basic.icons.delete",
    "basic.icons.edit",
    "basic.icons.save",
];

/// The side-panel toggle, whose element and its icon's take [`TOGGLE_ROUTES`].
const TOGGLE: &str = "chrome.status_bar.toggle";

/// Whether `element` is the button `id` or its icon.
fn button_or_icon(element: &str, id: &str) -> bool {
    element == id || element.strip_suffix(".icon") == Some(id)
}

/// Whether a button the widgets crate draws is ever on (`Button::selected`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Held {
    /// Never on: drawn in the states without `CHECKED`.
    Off,
    /// Always on: drawn in the states with `CHECKED`.
    On,
    /// On or off as the user switches it.
    Switches,
    /// Never on, and disabled: drawn in the state `DISABLED` alone.
    Disabled,
}

/// The buttons the widgets crate draws (`native_theme_egui_widgets::button::Button`), by element
/// id, with their kind and whether they are on: the Basic page's buttons, its plain, disabled,
/// tooltip, primary and dialog default buttons and its toggle pair, its edit switch, and the
/// side-panel toggle. Their elements and their labels' and icons'
/// take [`widget_button_route`] for the fill, outline, corners and label colour the widget lays
/// over its scope.
pub(crate) const WIDGET_BUTTONS: [(&str, ButtonKind, Held); 9] = [
    ("basic.buttons.default", ButtonKind::Push, Held::Off),
    ("basic.buttons.disabled", ButtonKind::Push, Held::Disabled),
    ("basic.buttons.tooltip", ButtonKind::Push, Held::Off),
    (
        "basic.buttons.dialog_default",
        ButtonKind::Default,
        Held::Off,
    ),
    ("basic.buttons.primary", ButtonKind::Primary, Held::Off),
    ("basic.buttons.toggle_off", ButtonKind::Push, Held::Off),
    ("basic.buttons.toggle_on", ButtonKind::Push, Held::On),
    ("basic.icons.edit", ButtonKind::Tool, Held::Switches),
    (TOGGLE, ButtonKind::Flat, Held::Switches),
];

/// The button of [`WIDGET_BUTTONS`] `element` is, or is the label or icon of.
fn widget_button(element: &str) -> Option<(ButtonKind, Held)> {
    let id = element
        .strip_suffix(".label")
        .or_else(|| element.strip_suffix(".icon"))
        .unwrap_or(element);
    WIDGET_BUTTONS
        .iter()
        .find(|(button, ..)| *button == id)
        .map(|(_, kind, held)| (*kind, *held))
}

/// The call that draws a button of the widgets crate, as a route names it.
const WIDGET_BUTTON_CALL: &str =
    "native-theme-egui-widgets button.rs, Button::ui, Look::of, Look::lay";

/// The route of `home` on a button the widgets crate draws, of `kind`, on as `held` says
/// ([`WIDGET_BUTTONS`]), where `home` is a value the widget lays over its scope: the fill,
/// outline colour and width and corners of `button.body` or `toolbar.button`, the colour of
/// `button.label` or `toolbar.button_label`. The widget draws, each pass, the theme's answer for
/// its kind's part at the state of its previous response, as egui reads it (`HOVER` under the
/// pointer, `HOVER|PRESSED` pressed on it, `FOCUS_VISIBLE` focused after a key, `FOCUSED`
/// otherwise), with `CHECKED` while on; a home of another part or variant, or of a state it is
/// never drawn in, is named not drawn with what is drawn in its place, and so is a variant's
/// padding, which the widget leaves to its scope. `None` for any other home, which the button's
/// scope applies, and for every home of the button's icon, which loads in its own colour.
/// The dialog's default button is the default kind where the theme gives it a look of its own,
/// else the primary kind, as the gpui showcase's (`pages::basic::buttons`): its route names both.
pub(crate) fn widget_button_route(element: &str, home: &str) -> Option<String> {
    if element.ends_with(".icon") {
        return None;
    }
    let (kind, held) = widget_button(element)?;
    if kind != ButtonKind::Default {
        return kind_route(kind, held, home);
    }
    let own = kind_route(kind, held, home)?;
    let primary = kind_route(ButtonKind::Primary, held, home)?;
    Some(format!(
        "where the theme gives the dialog's default button a look of its own (a rule stating \
         button.body(DEFAULT).fill, native-theme-egui default_button): {own}; else it is the \
         primary button: {primary}"
    ))
}

/// [`widget_button_route`] of a button of `kind`, on as `held` says.
fn kind_route(kind: ButtonKind, held: Held, home: &str) -> Option<String> {
    use native_theme::WidgetState as S;
    let (part, rest) = home.split_once('(')?;
    let (inside, property) = rest.split_once(')')?;
    let (states, variant) = match inside.split_once("; variant=") {
        Some((states, variant)) => (states, Some(variant)),
        None => (inside, None),
    };
    let what = match (part, property) {
        ("button.body" | "toolbar.button", ".fill") => "the fill",
        ("button.body" | "toolbar.button", ".stroke.color") => {
            "the outline's colour, a translucent one composited over the fill drawn"
        }
        ("button.body" | "toolbar.button", ".stroke.width") => "the outline's width",
        ("button.body" | "toolbar.button", ".corners") => "the corner radius",
        ("button.label" | "toolbar.button_label", ".color") => "the label's colour",
        ("button.body", side) if side.starts_with(".padding.") => {
            return variant.map(|variant| {
                format!(
                    "not drawn: the button is padded by its scope's own spacing.button_padding, \
                     the push button's button.body(NONE).padding where stated, not the \
                     {variant} variant's ({WIDGET_BUTTON_CALL})"
                )
            });
        }
        _ => return None,
    };
    let mut state = S::NONE;
    for name in states.split('|') {
        state |= match name {
            "NONE" => S::NONE,
            "HOVER" => S::HOVER,
            "PRESSED" => S::PRESSED,
            "FOCUSED" => S::FOCUSED,
            "FOCUS_VISIBLE" => S::FOCUS_VISIBLE,
            "CHECKED" => S::CHECKED,
            "DISABLED" => S::DISABLED,
            "DEFAULT" => S::DEFAULT,
            _ => return None,
        };
    }
    let tool = kind == ButtonKind::Tool;
    let own_part = match (tool, part.ends_with("label")) {
        (true, false) => "toolbar.button",
        (true, true) => "toolbar.button_label",
        (false, false) => "button.body",
        (false, true) => "button.label",
    };
    let own_variant = match kind {
        ButtonKind::Primary => Some("Primary"),
        ButtonKind::Flat => Some("Flat"),
        _ => None,
    };
    let name = |state: &str, variant: Option<&str>| match variant {
        Some(variant) => format!("{own_part}({state}; variant={variant}){property}"),
        None => format!("{own_part}({state}){property}"),
    };
    if tool && held == Held::Switches && home == "button.label(CHECKED).color" {
        return Some(format!(
            "egui: native-theme-egui-widgets button::Button (ButtonKind::Tool) letters the tool \
             button in it while on, in every state, where a rule for CHECKED states it and the \
             toolbar states the fill, and the label's colour neither at rest while on nor in the \
             state drawn \
             ({WIDGET_BUTTON_CALL})"
        ));
    }
    if own_part != part {
        return Some(format!(
            "not drawn: the tool button is drawn in {}'s answer of the state drawn in its \
             place, never in this home's ({WIDGET_BUTTON_CALL})",
            name(states, own_variant)
        ));
    }
    if variant != own_variant {
        let feeds = if variant.is_none() {
            ", which a rule naming no variant feeds as it feeds this home"
        } else {
            ""
        };
        return Some(format!(
            "not drawn: the button is the {kind:?} kind, drawn in {} in its place{feeds} \
             ({WIDGET_BUTTON_CALL})",
            name(states, own_variant)
        ));
    }
    let with = |states: &str, flag: &str| {
        if states == "NONE" {
            flag.to_owned()
        } else {
            format!("{states}|{flag}")
        }
    };
    let default = kind == ButtonKind::Default;
    if state.contains(S::DEFAULT) != default {
        return Some(if default {
            format!(
                "not drawn: the dialog's default button is drawn in {} in its place, to which a \
                 rule for this state contributes as the theme's rules order them \
                 ({WIDGET_BUTTON_CALL})",
                name(&with(states, "DEFAULT"), own_variant)
            )
        } else {
            format!("not drawn: the button is no dialog's default button ({WIDGET_BUTTON_CALL})")
        });
    }
    let disabled = held == Held::Disabled;
    if state.contains(S::DISABLED) != disabled {
        return Some(if disabled {
            format!(
                "not drawn: the button is disabled, drawn in {} in its place \
                 ({WIDGET_BUTTON_CALL})",
                name("DISABLED", own_variant)
            )
        } else {
            format!("not drawn: the button is never disabled ({WIDGET_BUTTON_CALL})")
        });
    }
    if disabled && state != S::DISABLED {
        return Some(format!(
            "not drawn: a disabled button is under no pointer and takes no focus \
             ({WIDGET_BUTTON_CALL})"
        ));
    }
    let checked = state.contains(S::CHECKED);
    if checked && held == Held::Off {
        return Some(format!(
            "not drawn: the button is never on ({WIDGET_BUTTON_CALL})"
        ));
    }
    let with_checked = |states: &str| {
        if states == "NONE" {
            "CHECKED".to_owned()
        } else {
            format!("{states}|CHECKED")
        }
    };
    if !checked && held == Held::On {
        return Some(format!(
            "not drawn: the toggle is on, drawn in {} in its place, to which a rule for this \
             state contributes as the theme's rules order them ({WIDGET_BUTTON_CALL})",
            name(&with_checked(states), own_variant)
        ));
    }
    let mut when: Vec<&str> = Vec::new();
    if state.contains(S::PRESSED) {
        when.push("pressed on it (HOVER|PRESSED)");
    } else if state.contains(S::HOVER) {
        when.push("under the pointer");
    }
    if state.contains(S::FOCUS_VISIBLE) {
        when.push("focused after a key");
    }
    if state.contains(S::FOCUSED) {
        when.push("focused otherwise");
    }
    if disabled {
        when.push(
            "disabled, faded by the scope's disabled_alpha, a label or an icon in one colour with \
             an opaque fill under it as one, unless the theme gives the disabled part a colour of \
             its own",
        );
    }
    let at_rest = when.is_empty();
    if at_rest {
        when.push("at rest");
    }
    let when = when.join(" and ");
    let hidden = matches!(kind, ButtonKind::Flat | ButtonKind::Tool)
        && !checked
        && at_rest
        && !part.ends_with("label");
    let role = if tool { "toolbar" } else { "button" };
    // 0.8.0 spec §10, rules 0 and 0a: a state's value where a rule states it for that state;
    // while on, the checked one at rest stands for a state no rule states it for
    let stated = match (checked, at_rest) {
        (false, true) => "where stated; else the scope's own",
        (false, false) => "where a rule states it for that state; else the scope's own",
        (true, true) => "where a rule for CHECKED states it; else egui's own selected button's",
        (true, false) => {
            "where a rule for that state with CHECKED states it, or one for CHECKED alone; \
             else egui's own selected button's"
        }
    };
    let fallback = if tool && checked && part.ends_with("label") {
        ", or, over a fill the toolbar states, button.label(CHECKED).color where a rule for \
         CHECKED states it"
    } else {
        ""
    };
    let drawn = format!(
        "egui: native-theme-egui-widgets button::Button (ButtonKind::{kind:?}) lays {what} of \
         the theme's answer for the state it is drawn in over the {role} scope's entry for that \
         state, each pass: this home's {when}{while_on}, {stated}{fallback}",
        while_on = if checked { " while on" } else { "" },
    );
    let shown = if tool {
        " unless the theme states toolbar.button(NONE).fill, which shows it"
    } else {
        ""
    };
    let line = match (held, hidden) {
        (Held::Switches, true) => format!(
            "not drawn while off: the frame is hidden at rest{shown}; while on, {} in its place \
             ({WIDGET_BUTTON_CALL})",
            name(&with_checked(states), own_variant)
        ),
        (_, true) => {
            format!("not drawn: the frame is hidden at rest{shown} ({WIDGET_BUTTON_CALL})")
        }
        (Held::Switches, false) if !checked => format!(
            "{drawn}, while off; while on, {} in its place ({WIDGET_BUTTON_CALL})",
            name(&with_checked(states), own_variant)
        ),
        _ => format!("{drawn} ({WIDGET_BUTTON_CALL})"),
    };
    Some(line)
}

/// The route of a tool button's hovered and pressed outline width, from the toolbar scope.
pub(crate) const TOOL_HOVER_WIDTH: &str = "egui: the toolbar scope's hovered entry, \
     visuals.widgets.hovered.bg_stroke's width, where a rule states toolbar.button(HOVER).stroke \
     for HOVER, else egui's own treatment of the hover (native-theme-egui next/build.rs, \
     ToolbarCell button_border; style/roles.rs, toolbar)";
/// As [`TOOL_HOVER_WIDTH`], pressed: egui draws pressed and focused alike, in its `active` entry.
pub(crate) const TOOL_PRESSED_WIDTH: &str = "egui: the toolbar scope's active entry, pressed or \
     keyboard-focused, visuals.widgets.active.bg_stroke's width, where a rule states \
     toolbar.button(PRESSED).stroke for PRESSED, else egui's own treatment of the press \
     (native-theme-egui next/build.rs, ToolbarCell button_border; style/roles.rs, toolbar)";
/// The route of a tool button's hovered label, from the toolbar scope.
pub(crate) const TOOL_HOVER_LABEL: &str = "egui: the toolbar scope's hovered entry, \
     visuals.widgets.hovered.fg_stroke, where a rule states it for HOVER, else egui's own \
     treatment of the hover (native-theme-egui next/build.rs, ToolbarCell button_text; \
     style/roles.rs, panel): the label's colour where the set has no icon for the button; an \
     icon keeps the colour it loads in";
/// As [`TOOL_HOVER_LABEL`], pressed.
pub(crate) const TOOL_PRESSED_LABEL: &str = "egui: the toolbar scope's active entry, pressed or \
     keyboard-focused, visuals.widgets.active.fg_stroke, where a rule states it for PRESSED, else \
     egui's own treatment of the press (native-theme-egui next/build.rs, ToolbarCell \
     button_text; style/roles.rs, panel): the label's colour where the set has no icon for the \
     button; an icon keeps the colour it loads in";
/// The route of a tool button's own outline at rest, which egui's toolbar scope reads none of.
pub(crate) const TOOL_REST_EDGE: &str = "not drawn: egui's toolbar scope reads no outline of a tool button \
     at rest, only its rest capsule's fill and corners (native-theme-egui next/build.rs, \
     ToolbarCell rest); a stated hovered or pressed outline is drawn at its own width";

/// The route of a tool button's own top and bottom padding.
pub(crate) const TOOL_OWN_PAD_TOP: &str = "egui: the toolbar scope's spacing.button_padding.y, \
     above and below the icon or label: the mean of toolbar.button(NONE).padding.top and .bottom, \
     each where stated, plus the button's line width, the padding lying inside the line \
     (native-theme-egui style/roles.rs, the toolbar cell; style/base.rs, button_padding_of); \
     where the theme states none of the four, the push button's (button::in_tool_margin)";
/// As [`TOOL_OWN_PAD_TOP`], of the left and right sides.
pub(crate) const TOOL_OWN_PAD_LEFT: &str = "egui: the toolbar scope's spacing.button_padding.x, \
     left and right of the icon or label: the mean of toolbar.button(NONE).padding.left and \
     .right, each where stated, plus the button's line width, the padding lying inside the line \
     (native-theme-egui style/roles.rs, the toolbar cell; style/base.rs, button_padding_of); \
     where the theme states none of the four, the push button's (button::in_tool_margin)";
/// The route of a tool button's least width and height.
pub(crate) const TOOL_LEAST_SIZE: &str = "egui: per call, egui::Button::min_size each way the \
     theme states it (demo::tool_least_size), and on a button the widgets crate draws its own \
     least size (native-theme-egui-widgets button.rs, Button::ui)";
/// The route of the width of a tool button that shows its icon alone.
pub(crate) const TOOL_IMAGE_WIDTH: &str = "egui: per call, the least width of the button where \
     it shows its icon alone, no padding beside the icon then (demo::tool_least_size), and on a \
     button the widgets crate draws its own (native-theme-egui-widgets button.rs, Button::ui); \
     where the theme states none, and beside a label, the padding holds";

/// The homes of a toolbar button the toolbar scope or the showcase applies from the installed
/// 0.8.0 theme, each with its route, in place of a `mapping.toml` row's where one holds it: its
/// own padding and least sizes, the rest capsule, the
/// hovered and pressed outline widths and labels, the edit switch's checked looks
/// (`pages::basic::edit_look`) and the icon's colour (`demo::tool_icon_color`). Only the tool
/// buttons and their icons ([`TOOL_BUTTONS`]) take them.
pub(crate) const TOOL_BUTTON_ROUTES: [(&str, &str); 26] = [
    ("toolbar.button(NONE).padding.top", TOOL_OWN_PAD_TOP),
    ("toolbar.button(NONE).padding.right", TOOL_OWN_PAD_LEFT),
    ("toolbar.button(NONE).padding.bottom", TOOL_OWN_PAD_TOP),
    ("toolbar.button(NONE).padding.left", TOOL_OWN_PAD_LEFT),
    ("toolbar.button(NONE).min_size[0]", TOOL_LEAST_SIZE),
    ("toolbar.button(NONE).min_size[1]", TOOL_LEAST_SIZE),
    ("toolbar.image_button_width", TOOL_IMAGE_WIDTH),
    ("toolbar.button(NONE).stroke.color", TOOL_REST_EDGE),
    ("toolbar.button(NONE).stroke.width", TOOL_REST_EDGE),
    ("toolbar.button(HOVER).stroke.width", TOOL_HOVER_WIDTH),
    ("toolbar.button(PRESSED).stroke.width", TOOL_PRESSED_WIDTH),
    ("toolbar.button_label(HOVER).color", TOOL_HOVER_LABEL),
    ("toolbar.button_label(PRESSED).color", TOOL_PRESSED_LABEL),
    ("toolbar.button(NONE).fill", TOOL_REST_FILL),
    ("toolbar.button(NONE).corners", TOOL_REST_CORNERS),
    ("toolbar.button(HOVER|CHECKED).fill", TOOL_NEVER_ON),
    ("toolbar.button(PRESSED|CHECKED).fill", TOOL_NEVER_ON),
    ("toolbar.button_label(CHECKED).color", TOOL_NEVER_ON),
    ("toolbar.button_label(HOVER|CHECKED).color", TOOL_NEVER_ON),
    ("toolbar.button_label(PRESSED|CHECKED).color", TOOL_NEVER_ON),
    ("toolbar.button_icon(NONE).color", TOOL_ICON_REST),
    ("toolbar.button_icon(HOVER).color", TOOL_ICON_HOVER),
    ("toolbar.button_icon(PRESSED).color", TOOL_ICON_PRESSED),
    ("toolbar.button_icon(CHECKED).color", EDIT_ICON_CHECKED),
    (
        "toolbar.button_icon(HOVER|CHECKED).color",
        EDIT_ICON_HOVER_CHECKED,
    ),
    (
        "toolbar.button_icon(PRESSED|CHECKED).color",
        EDIT_ICON_PRESSED_CHECKED,
    ),
];

/// The push button's padding sides and the flat button's, as a tool button is padded
/// (its scope's own `spacing.button_padding`), each with its route: the
/// tool buttons and their icons ([`TOOL_BUTTONS`]) and the flat buttons padded as tool buttons
/// ([`TOOL_PADDED`]) take them.
pub(crate) const TOOL_PADDING_ROUTES: [(&str, &str); 8] = [
    ("button.body(NONE).padding.top", TOOL_PAD_TOP),
    ("button.body(NONE).padding.right", TOOL_PAD_RIGHT),
    ("button.body(NONE).padding.bottom", TOOL_PAD_BOTTOM),
    ("button.body(NONE).padding.left", TOOL_PAD_LEFT),
    ("button.body(NONE; variant=Flat).padding.top", TOOL_PAD_FLAT),
    (
        "button.body(NONE; variant=Flat).padding.right",
        TOOL_PAD_FLAT,
    ),
    (
        "button.body(NONE; variant=Flat).padding.bottom",
        TOOL_PAD_FLAT,
    ),
    (
        "button.body(NONE; variant=Flat).padding.left",
        TOOL_PAD_FLAT,
    ),
];

/// The flat buttons padded as tool buttons (`demo::flat_box`), by id, whose elements take
/// [`TOOL_PADDING_ROUTES`]: the Pages menu button.
const TOOL_PADDED: [&str; 1] = ["chrome.page_tabs.menu"];

/// The route of a tool button's top and bottom padding: egui pads a button by one pair
/// (`Spacing::button_padding`), so the pair's mean pads above and below.
pub(crate) const TOOL_PAD_TOP: &str = "egui: the scope's spacing.button_padding.y, above and \
     below the icon or label: the mean of button.body(NONE).padding.top and .bottom, each where \
     stated, plus the button's line width, the padding lying inside the line (native-theme-egui \
     style/base.rs, button_padding_of), or on a tool bar's button, which has no line, .top alone \
     where toolbar.button(NONE) states no padding (native-theme-egui-widgets \
     button::in_tool_margin); else egui's own";
/// As [`TOOL_PAD_TOP`], of the left and right sides.
pub(crate) const TOOL_PAD_LEFT: &str = "egui: the scope's spacing.button_padding.x, left and \
     right of the icon or label: the mean of button.body(NONE).padding.left and .right, each \
     where stated, plus the button's line width, the padding lying inside the line \
     (native-theme-egui style/base.rs, button_padding_of), or on a tool bar's button, which has \
     no line, .left alone where toolbar.button(NONE) states no padding \
     (native-theme-egui-widgets button::in_tool_margin); else egui's own; none beside the icon \
     of a tool bar's button that shows its icon alone where the theme states \
     toolbar.image_button_width, the button's width then (demo::tool_least_size)";
/// The route of a tool button's bottom padding, which pads with the top side.
pub(crate) const TOOL_PAD_BOTTOM: &str = TOOL_PAD_TOP;
/// The route of a tool button's right padding, which pads with the left side.
pub(crate) const TOOL_PAD_RIGHT: &str = TOOL_PAD_LEFT;
/// The route of the flat button's padding on a tool button, which the push button's pads.
pub(crate) const TOOL_PAD_FLAT: &str = "not drawn: a tool button is padded by its scope's own \
     spacing.button_padding, the push button's button.body(NONE).padding, in its place, not the \
     flat variant's";

/// The route of a tool button's fill at rest, the toolbar scope's rest capsule.
pub(crate) const TOOL_REST_FILL: &str = "egui: the toolbar scope's resting fill, \
     visuals.widgets.inactive.weak_bg_fill, where stated (native-theme-egui style/roles.rs, the \
     toolbar's rest capsule); per call, demo::toolbar_button frames the button at rest in it";
/// The route of a tool button's corners, the toolbar scope's rest capsule.
pub(crate) const TOOL_REST_CORNERS: &str = "egui: the toolbar scope's corner_radius in every \
     state, where stated (native-theme-egui style/roles.rs, the toolbar's rest capsule)";
/// The route of a checked tool button's own look on a tool button that is never on: the edit
/// switch alone draws it, the widgets crate's tool button ([`WIDGET_BUTTONS`]), whose element
/// takes [`widget_button_route`] in this one's place.
pub(crate) const TOOL_NEVER_ON: &str = "not drawn: this tool button is never on; the Basic page's \
     edit switch, native-theme-egui-widgets button::Button (ButtonKind::Tool), draws it while \
     on, in the state it is drawn in";
/// The route of a tool button's icon colour at rest.
pub(crate) const TOOL_ICON_REST: &str = "egui: per call, the colour the icon loads in at rest, \
     where stated, a colour stated at rest holding under the pointer and pressed, as egui changes \
     an image in no state; else the colour it loads in (demo::tool_icon_color, demo::loaded_in)";
/// The route of a tool button's icon colour under the pointer.
pub(crate) const TOOL_ICON_HOVER: &str = "egui: per call, the colour the icon loads in under the \
     pointer, in the state of the button's previous response, where stated \
     (demo::tool_icon_color, demo::loaded_in)";
/// The route of a tool button's icon colour while pressed.
pub(crate) const TOOL_ICON_PRESSED: &str = "egui: per call, the colour the icon loads in while \
     pressed, in the state of the button's previous response, where stated \
     (demo::tool_icon_color, demo::loaded_in)";
/// The route of the edit switch's icon colour while on, at rest.
pub(crate) const EDIT_ICON_CHECKED: &str = "egui: per call, native-theme-egui-widgets \
     button::Button tints the edit switch's icon, loaded white, while on at rest in this \
     colour where stated, a colour stated at rest holding while on, as egui draws a selected \
     button's image as it is tinted; else in the colour it letters its label in \
     (Button::image_tint_follows_icon_color, egui's image_tint_follows_text_color)";
/// The route of the edit switch's icon colour while on under the pointer.
pub(crate) const EDIT_ICON_HOVER_CHECKED: &str = "egui: per call, native-theme-egui-widgets \
     button::Button tints the edit switch's icon, loaded white, while on under the pointer in \
     this colour where stated, as egui has no treatment of CHECKED for a button's image; else in \
     the colour it letters its label in (Button::image_tint_follows_icon_color)";
/// The route of the edit switch's icon colour while on and pressed.
pub(crate) const EDIT_ICON_PRESSED_CHECKED: &str = "egui: per call, native-theme-egui-widgets \
     button::Button tints the edit switch's icon, loaded white, while on and pressed in this \
     colour where stated, as egui has no treatment of CHECKED for a button's image; else in the \
     colour it letters its label in (Button::image_tint_follows_icon_color)";

/// The homes of the side-panel toggle's icon's colour, which the chrome loads the icon in per
/// call from the installed 0.8.0 theme and no `mapping.toml` row holds, each with its route.
/// Only the toggle and its icon ([`TOGGLE`]) take them; its frame and label are the widgets
/// crate's ([`widget_button_route`]).
pub(crate) const TOGGLE_ROUTES: [(&str, &str); 6] = [
    (
        "button.icon(HOVER|CHECKED; variant=Flat).color",
        TOGGLE_ICON_HOVER,
    ),
    (
        "button.icon(PRESSED|CHECKED; variant=Flat).color",
        TOGGLE_ICON_PRESSED,
    ),
    (
        "button.icon(HOVER; variant=Flat).color",
        TOGGLE_ICON_CLOSED_HOVER,
    ),
    (
        "button.icon(PRESSED; variant=Flat).color",
        TOGGLE_ICON_CLOSED_PRESSED,
    ),
    ("button.icon(NONE; variant=Flat).color", TOGGLE_ICON_REST),
    ("button.icon(CHECKED; variant=Flat).color", TOGGLE_ICON_OPEN),
];
/// The route of the open toggle's icon colour under the pointer.
pub(crate) const TOGGLE_ICON_HOVER: &str = "egui: per call, the colour the toggle's icon loads in \
     under the pointer while the side panel is open, in the state of its previous response, \
     where stated, as egui has no treatment of CHECKED for a button's image \
     (chrome::toggle_icon_colour)";
/// The route of the open toggle's icon colour pressed.
pub(crate) const TOGGLE_ICON_PRESSED: &str = "egui: per call, the colour the toggle's icon loads \
     in pressed while the side panel is open, in the state of its previous response, where \
     stated, as egui has no treatment of CHECKED for a button's image \
     (chrome::toggle_icon_colour)";
/// The route of the closed toggle's icon colour.
pub(crate) const TOGGLE_ICON_REST: &str = "egui: per call, the colour the toggle's icon loads in \
     while the side panel is closed, where stated, a colour stated at rest holding under the \
     pointer and pressed, as egui changes an image in no state; else the toggle's label's \
     (chrome::toggle_icon_colour, chrome::toggle_label_colour)";
/// The route of the closed toggle's icon colour under the pointer.
pub(crate) const TOGGLE_ICON_CLOSED_HOVER: &str = "egui: per call, the colour the toggle's icon \
     loads in under the pointer while the side panel is closed, in the state of its previous \
     response, where stated (chrome::toggle_icon_colour, as demo::tool_icon_color the tool \
     buttons')";
/// The route of the closed toggle's icon colour pressed.
pub(crate) const TOGGLE_ICON_CLOSED_PRESSED: &str = "egui: per call, the colour the toggle's icon \
     loads in pressed while the side panel is closed, in the state of its previous response, \
     where stated (chrome::toggle_icon_colour, as demo::tool_icon_color the tool buttons')";
/// The route of the open toggle's icon colour.
pub(crate) const TOGGLE_ICON_OPEN: &str = "egui: per call, the colour the toggle's icon loads in \
     while the side panel is open, where stated, a colour stated at rest holding there too; \
     in the state of the toggle's previous response, under the pointer \
     button.icon(HOVER|CHECKED; variant=Flat).color and pressed \
     button.icon(PRESSED|CHECKED; variant=Flat).color, where stated; else the toggle's label's \
     (chrome::toggle_icon_colour, chrome::toggle_label_colour)";

/// The homes a page applies per call where `mapping.toml`'s row names a style field the
/// connector writes, or none, by element id (a prefix, for the rows) and home: the List's and the
/// table's frames, their corners and the corners of the fills that meet them, the List rows'
/// padding, the table's rows' and header's heights, its titles' sides and the
/// line between two titles, a hovered row's outline, the selected row's unfocused look and where
/// the table's rows and its grid end, which the widget crate's `table::Table` takes, its
/// `list::List` being one (the table's cell margin, the
/// header's fill and the grid's lines are the list scope's table style, which egui_extras reads);
/// the menu bar's fill, which `chrome::menu_panel` paints, the edit switch's and the
/// side-panel toggle's icon colours, which their icons load in, the Pages menu button's hovered
/// and pressed outlines, which `flat_button` lays over its scope, the scroll bar thumb's corners,
/// which the atlas writes, the dialog's default button's outline, which `pages::basic` hands it,
/// the segmented control's separator colour, which the companion crate's control paints its
/// dividers in, and the text selection the Theme row's `ComboBox` has none of.
const PER_CALL_ROUTES: &[(&str, &str, &str)] = &[
    // The disabled checked check box, in the check box's SelectedDisabled cell.
    (
        "basic.checkboxes.disabled",
        "checkbox.label(DISABLED|CHECKED).color",
        CHECKED_DISABLED_LABEL,
    ),
    (
        "basic.checkboxes.disabled.label",
        "checkbox.label(DISABLED|CHECKED).color",
        CHECKED_DISABLED_LABEL,
    ),
    (
        "basic.checkboxes.disabled.mark",
        "checkbox.label(DISABLED|CHECKED).color",
        CHECKED_DISABLED_LABEL,
    ),
    // Save, the disabled tool button (pages::basic::icon_buttons), in the toolbar's Disabled cell.
    (
        "basic.icons.save",
        "toolbar.button(DISABLED).fill",
        SAVE_DISABLED_FILL,
    ),
    (
        "basic.icons.save",
        "toolbar.button(DISABLED).corners",
        SAVE_DISABLED_CORNERS,
    ),
    (
        "basic.icons.save",
        "toolbar.button(NONE).fill",
        SAVE_REST_FILL,
    ),
    (
        "basic.icons.save",
        "toolbar.button(NONE).corners",
        SAVE_REST_CORNERS,
    ),
    (
        "basic.icons.save",
        "toolbar.button(HOVER).stroke.color",
        "not drawn: egui draws a disabled button in its resting entry alone, never hovered \
         (egui-0.37.0 src/ui.rs:1713-1724, Ui::add_enabled)",
    ),
    (
        "basic.icons.save",
        "toolbar.button_label(DISABLED).color",
        SAVE_DISABLED_LABEL,
    ),
    (
        "basic.icons.save",
        "toolbar.button_label(NONE).color",
        SAVE_REST_LABEL,
    ),
    (
        "basic.icons.save.icon",
        "toolbar.button_label(NONE).color",
        SAVE_REST_LABEL,
    ),
    (
        "basic.icons.save.icon",
        "toolbar.button_label(DISABLED).color",
        SAVE_DISABLED_LABEL,
    ),
    (
        "basic.icons.save",
        "colors.disabled_opacity",
        "egui: the toolbar scope's visuals.disabled_alpha, the base style's, by which egui \
         multiplies the disabled button's painter opacity, its fill, label and icon; not drawn, \
         the alpha 1, where toolbar.button_label(DISABLED).color is another colour than the \
         label's at rest (native-theme-egui style/base.rs; style/variants.rs, own_text; \
         egui-0.37.0 src/ui.rs:523-529, Ui::disable)",
    ),
    (
        "basic.icons.save",
        "button.disabled_opacity",
        "not drawn: the toolbar scope is no button scope, and its disabled_alpha is the base \
         style's, colors.disabled_opacity (native-theme-egui style/variants.rs, disabled_cell)",
    ),
    (
        "basic.icons.save",
        "colors.window.foreground_muted",
        "not drawn: egui letters a disabled tool button in the scope's label and loads its icon \
         in the colour a rule states for DISABLED, else in that label, each faded by \
         disabled_alpha, not in a muted colour (demo::disabled_tool_icon_color)",
    ),
    (
        "basic.icons.save",
        "toolbar.button_icon(DISABLED).color",
        SAVE_ICON_DISABLED,
    ),
    (
        "basic.icons.save.icon",
        "toolbar.button_icon(DISABLED).color",
        SAVE_ICON_DISABLED,
    ),
    (
        "basic.list.frame",
        "list.container(NONE).corners",
        TABLE_FRAME_CORNERS,
    ),
    (
        "basic.list.frame",
        "list.container(NONE).stroke.width",
        TABLE_FRAME_LINE,
    ),
    (
        "basic.table.frame",
        "list.container(NONE).corners",
        TABLE_FRAME_CORNERS,
    ),
    (
        "basic.table.frame",
        "list.container(NONE).stroke.width",
        TABLE_FRAME_LINE,
    ),
    (
        "basic.table.header",
        "list.container(NONE).corners",
        TABLE_FILL_CORNERS,
    ),
    (
        "basic.table.header",
        "list.container(NONE).stroke.width",
        TABLE_FILL_LINE,
    ),
    (
        "basic.table.row_",
        "list.container(NONE).corners",
        TABLE_FILL_CORNERS,
    ),
    (
        "basic.table.row_",
        "list.container(NONE).stroke.width",
        TABLE_FILL_LINE,
    ),
    (
        "basic.list.row_",
        "list.container(NONE).corners",
        TABLE_FILL_CORNERS,
    ),
    (
        "basic.list.row_",
        "list.container(NONE).stroke.width",
        TABLE_FILL_LINE,
    ),
    (
        "basic.table.row_",
        "colors.selection.unfocused_background",
        SELECTED_TABLE_ROW_UNFOCUSED_FILL,
    ),
    (
        "basic.table.row_",
        "colors.selection.unfocused_foreground",
        SELECTED_TABLE_ROW_UNFOCUSED_TEXT,
    ),
    (
        "basic.list.row_",
        "colors.selection.unfocused_background",
        SELECTED_ROW_UNFOCUSED_FILL,
    ),
    (
        "basic.list.row_",
        "colors.selection.unfocused_foreground",
        SELECTED_ROW_UNFOCUSED_TEXT,
    ),
    ("basic.list.row_", "layout.border_width", TABLE_ROW_EDGE),
    ("basic.list.frame", "layout.border_width", TABLE_ROW_EDGE),
    (
        "basic.list.frame",
        "list.row(NONE).padding.top",
        ROW_PADDING_HEIGHT,
    ),
    (
        "basic.list.frame",
        "list.row(NONE).padding.bottom",
        ROW_PADDING_HEIGHT,
    ),
    (
        "basic.list.frame",
        "list.row(NONE).padding.left",
        LIST_ROW_INSET,
    ),
    (
        "basic.list.frame",
        "list.row(NONE).padding.right",
        LIST_ROW_RIGHT,
    ),
    (
        "basic.list.row_",
        "list.row(NONE).padding.top",
        ROW_PADDING_HEIGHT,
    ),
    (
        "basic.list.row_",
        "list.row(NONE).padding.bottom",
        ROW_PADDING_HEIGHT,
    ),
    (
        "basic.list.row_",
        "list.row(NONE).padding.left",
        LIST_ROW_INSET,
    ),
    (
        "basic.list.row_",
        "list.row(NONE).padding.right",
        LIST_ROW_RIGHT,
    ),
    (
        "basic.table.frame",
        "list.row(NONE).padding.top",
        TABLE_ROW_HEIGHT,
    ),
    (
        "basic.table.frame",
        "list.row(NONE).padding.bottom",
        TABLE_ROW_HEIGHT,
    ),
    (
        "basic.table.row_",
        "list.row(NONE).padding.top",
        TABLE_ROW_HEIGHT,
    ),
    (
        "basic.table.row_",
        "list.row(NONE).padding.bottom",
        TABLE_ROW_HEIGHT,
    ),
    (
        "basic.table.header",
        "list.row(NONE).padding.top",
        TABLE_HEADER_HEIGHT,
    ),
    (
        "basic.table.header",
        "list.row(NONE).padding.bottom",
        TABLE_HEADER_HEIGHT,
    ),
    (
        "basic.table.header",
        "list.row(NONE).padding.left",
        TABLE_HEADER_SIDE,
    ),
    (
        "basic.table.header",
        "list.row(NONE).padding.right",
        TABLE_HEADER_SIDE,
    ),
    (
        "basic.table.header.name",
        "list.row(NONE).padding.left",
        TABLE_HEADER_SIDE,
    ),
    (
        "basic.table.header.size",
        "list.row(NONE).padding.left",
        TABLE_HEADER_SIDE,
    ),
    (
        "basic.table.header.size",
        "list.header_separator(NONE).fill",
        TABLE_TITLE_LINE,
    ),
    (
        "basic.table.frame",
        "list.highlight(HOVER).stroke.color",
        TABLE_ROW_OUTLINE,
    ),
    ("basic.table.frame", "layout.border_width", TABLE_ROW_EDGE),
    (
        "basic.table.frame",
        "list.rows_end_at_last_column",
        TABLE_ROWS_END,
    ),
    (
        "basic.table.frame",
        "list.grid_line_after_last_column",
        TABLE_FAR_LINE,
    ),
    (
        "basic.table.row_",
        "list.highlight(HOVER).stroke.color",
        TABLE_ROW_OUTLINE,
    ),
    ("basic.table.row_", "layout.border_width", TABLE_ROW_EDGE),
    (
        "chrome.menu_bar",
        "menu_bar.bar(NONE).fill",
        "egui: per call, the menu bar panel's fill (chrome::menu_panel)",
    ),
    (
        "chrome.menu_bar",
        "menu_bar.bar(NONE).stroke.width",
        MENU_BAR_LINE,
    ),
    (
        "chrome.menu_bar",
        "menu_bar.bar(NONE).stroke.color",
        MENU_BAR_LINE,
    ),
    (
        "chrome.menu_bar",
        "menu_bar.bar(NONE).padding.top",
        "egui: per call, the menu bar panel frame's inner margin above (chrome::menu_panel)",
    ),
    (
        "chrome.menu_bar",
        "menu_bar.bar(NONE).padding.right",
        "egui: per call, the menu bar panel frame's inner margin on the right (chrome::menu_panel)",
    ),
    (
        "chrome.menu_bar",
        "menu_bar.bar(NONE).padding.bottom",
        "egui: per call, the menu bar panel frame's inner margin below (chrome::menu_panel)",
    ),
    (
        "chrome.menu_bar",
        "menu_bar.bar(NONE).padding.left",
        "egui: per call, the menu bar panel frame's inner margin on the left (chrome::menu_panel)",
    ),
    (
        "chrome.menu_bar",
        "menu_bar.item_gap",
        "egui: per call, the menu bar's item_spacing.x between two titles (demo::menu_bar)",
    ),
    (
        "chrome.page_tabs",
        "tab.bar(NONE).padding.top",
        "egui: per call, the tab strip frame's inner margin above (demo::tab_bar)",
    ),
    (
        "chrome.page_tabs",
        "tab.bar(NONE).padding.right",
        "egui: per call, the tab strip frame's inner margin on the right (demo::tab_bar)",
    ),
    (
        "chrome.page_tabs",
        "tab.bar(NONE).padding.bottom",
        "egui: per call, the tab strip frame's inner margin below (demo::tab_bar)",
    ),
    (
        "chrome.page_tabs",
        "tab.bar(NONE).padding.left",
        "egui: per call, the tab strip frame's inner margin on the left (demo::tab_bar)",
    ),
    (
        "chrome.page_tabs.rule",
        "tab.bar(NONE).stroke.color",
        "egui: per call, the rule's fill, open under the selected tab (demo::tab_bar)",
    ),
    (
        "chrome.page_tabs.rule",
        "tab.bar(NONE).stroke.width",
        "egui: per call, the rule's height (demo::tab_bar)",
    ),
    // The push button's states on the flat buttons, which flat_button replaces.
    (
        "chrome.page_tabs.menu",
        "button.body(HOVER).stroke.color",
        FLAT_PUSH_EDGE,
    ),
    (
        "chrome.page_tabs.menu",
        "button.body(PRESSED).stroke.color",
        FLAT_PUSH_EDGE,
    ),
    (
        "chrome.page_tabs.menu",
        "button.body(HOVER).fill",
        FLAT_PUSH_FILL,
    ),
    (
        "chrome.page_tabs.menu",
        "button.label(HOVER).color",
        FLAT_PUSH_LABEL,
    ),
    (
        "chrome.page_tabs.menu",
        "button.body(PRESSED).fill",
        FLAT_PUSH_FILL,
    ),
    (
        "chrome.page_tabs.menu",
        "button.label(PRESSED).color",
        FLAT_PUSH_LABEL,
    ),
    // The flat buttons' icons: the caret loads in no colour of the flat button's label, the
    // toggle's in it where the theme states none for the icon.
    (
        "chrome.page_tabs.menu.icon",
        "button.label(NONE; variant=Flat).color",
        MENU_ICON_LABEL,
    ),
    (
        "chrome.page_tabs.menu.icon",
        "button.icon(NONE; variant=Flat).color",
        MENU_ICON_COLOUR,
    ),
    (
        "chrome.page_tabs.menu.icon",
        "button.icon(HOVER; variant=Flat).color",
        MENU_ICON_HOVER,
    ),
    (
        "chrome.page_tabs.menu.icon",
        "button.icon(PRESSED; variant=Flat).color",
        MENU_ICON_PRESSED,
    ),
    (
        "chrome.status_bar.toggle.icon",
        "button.label(NONE; variant=Flat).color",
        TOGGLE_ICON_LABEL,
    ),
    (
        "chrome.status_bar.toggle.icon",
        "button.label(CHECKED; variant=Flat).color",
        TOGGLE_ICON_LABEL,
    ),
    (
        "chrome.info.copy",
        "layout.corner_radius",
        COPY_CORNERS_NOT_LAYOUT,
    ),
    (
        "chrome.info.copy",
        "button.body(NONE).padding.top",
        COPY_PAD_TOP,
    ),
    (
        "chrome.info.copy",
        "button.body(NONE).padding.right",
        COPY_PAD_RIGHT,
    ),
    (
        "chrome.info.copy",
        "button.body(NONE).padding.bottom",
        COPY_PAD_BOTTOM,
    ),
    (
        "chrome.info.copy",
        "button.body(NONE).padding.left",
        COPY_PAD_LEFT,
    ),
    (
        "chrome.info.copy",
        "button.body(NONE; variant=Flat).padding.top",
        COPY_PAD_FLAT,
    ),
    (
        "chrome.info.copy",
        "button.body(NONE; variant=Flat).padding.right",
        COPY_PAD_FLAT,
    ),
    (
        "chrome.info.copy",
        "button.body(NONE; variant=Flat).padding.bottom",
        COPY_PAD_FLAT,
    ),
    (
        "chrome.info.copy",
        "button.body(NONE; variant=Flat).padding.left",
        COPY_PAD_FLAT,
    ),
    (
        "basic.list.scrollbar",
        "scrollbar.thumb(NONE).corners",
        THUMB_CORNERS,
    ),
    (
        "basic.list.scrollbar.thumb",
        "scrollbar.thumb(NONE).corners",
        THUMB_CORNERS,
    ),
    (
        "basic.list.scrollbar",
        "scrollbar.thumb(UNFOCUSED_VIEW).corners",
        UNFOCUSED_THUMB_CORNERS,
    ),
    (
        "basic.list.scrollbar.thumb",
        "scrollbar.thumb(UNFOCUSED_VIEW).corners",
        UNFOCUSED_THUMB_CORNERS,
    ),
    (
        "basic.segmented.divider_1",
        "segmented_control.separator(NONE).fill",
        SEGMENT_DIVIDER,
    ),
    (
        "basic.segmented.divider_2",
        "segmented_control.separator(NONE).fill",
        SEGMENT_DIVIDER,
    ),
    (
        "chrome.side_panel.settings.theme",
        "colors.text_selection.background",
        "not reachable: the Theme row is a ComboBox, which has no text field to select text in \
         (chrome::settings_rows)",
    ),
    (
        "basic.icons.edit",
        "toolbar.button_icon(NONE).color",
        EDIT_ICON_REST,
    ),
    (
        "basic.icons.edit",
        "toolbar.button_icon(HOVER).color",
        EDIT_ICON_HOVER,
    ),
    (
        "basic.icons.edit",
        "toolbar.button_icon(PRESSED).color",
        EDIT_ICON_PRESSED,
    ),
    (
        "basic.icons.edit.icon",
        "toolbar.button_icon(NONE).color",
        EDIT_ICON_REST,
    ),
    (
        "basic.icons.edit.icon",
        "toolbar.button_icon(HOVER).color",
        EDIT_ICON_HOVER,
    ),
    (
        "basic.icons.edit.icon",
        "toolbar.button_icon(PRESSED).color",
        EDIT_ICON_PRESSED,
    ),
];

/// The edit switch's icon at rest: [`TOOL_BUTTON_ROUTES`]' line holds only while the switch is
/// off; while on, the switch reads `CHECKED` and its forms instead.
pub(crate) const EDIT_ICON_REST: &str = "egui: per call, native-theme-egui-widgets \
     button::Button tints the edit switch's icon, loaded white, while it is off at rest in this \
     colour where stated; while it is on (it opens on), in toolbar.button_icon(CHECKED)'s \
     colour, the colour stated at rest where no rule states one for CHECKED; where none is \
     stated, in the colour it letters its label in (Button::image_tint_follows_icon_color, \
     egui's image_tint_follows_text_color; pages::basic::icon_buttons)";

/// The edit switch's icon under the pointer, as [`EDIT_ICON_REST`].
pub(crate) const EDIT_ICON_HOVER: &str = "egui: per call, native-theme-egui-widgets \
     button::Button tints the edit switch's icon, loaded white, while it is off under the \
     pointer in this colour where stated, else in the colour it letters its label in \
     (Button::image_tint_follows_icon_color); while it is on (it opens on), not drawn: \
     toolbar.button_icon(HOVER|CHECKED)'s colour is read instead";

/// The edit switch's icon while pressed, as [`EDIT_ICON_REST`].
pub(crate) const EDIT_ICON_PRESSED: &str = "egui: per call, native-theme-egui-widgets \
     button::Button tints the edit switch's icon, loaded white, while it is off and pressed in \
     this colour where stated, else in the colour it letters its label in \
     (Button::image_tint_follows_icon_color); while it is on (it opens on), not drawn: \
     toolbar.button_icon(PRESSED|CHECKED)'s colour is read instead";

/// Save's fill, the disabled tool button's, in the toolbar's Disabled cell.
pub(crate) const SAVE_DISABLED_FILL: &str = "egui: the toolbar scope's Disabled cell's resting \
     fill, visuals.widgets.inactive.weak_bg_fill, the entry egui draws a disabled button in, where \
     a rule states it for DISABLED (native-theme-egui style/variants.rs, disabled_cell); per call, \
     demo::disabled_toolbar_button keeps the cell's fill where the theme states one for \
     DISABLED, by a rule for the state or at rest, else transparent, as a Ghost; faded by the \
     scope's disabled_alpha (egui-0.37.0 src/ui.rs:523-529, Ui::disable)";

/// Save's corners, the Disabled cell's.
pub(crate) const SAVE_DISABLED_CORNERS: &str = "egui: the toolbar scope's Disabled cell's \
     corner_radius, where a rule states it for DISABLED; else the Normal cell's, \
     toolbar.button(NONE).corners where stated (native-theme-egui style/variants.rs, \
     disabled_cell)";

/// Save's fill where no rule states the disabled one: the rest capsule's, kept by the cell.
pub(crate) const SAVE_REST_FILL: &str = "egui: where no rule states \
     toolbar.button(DISABLED).fill, the disabled button's fill: the Disabled cell keeps the Normal \
     cell's resting fill, and demo::disabled_toolbar_button keeps it, the theme's answer \
     for DISABLED being the fill at rest (native-theme-egui style/variants.rs, disabled_cell)";

/// Save's corners where no rule states the disabled ones, as [`SAVE_REST_FILL`].
pub(crate) const SAVE_REST_CORNERS: &str = "egui: where no rule states \
     toolbar.button(DISABLED).corners, the Disabled cell's corner_radius, which it keeps from the \
     Normal cell's rest capsule (native-theme-egui style/variants.rs, disabled_cell; \
     style/roles.rs, the toolbar's rest capsule)";

/// Save's label disabled, which the Disabled cell writes where a rule states it.
pub(crate) const SAVE_DISABLED_LABEL: &str = "egui: the toolbar scope's Disabled cell's label \
     colour, visuals.widgets.inactive.fg_stroke and noninteractive.fg_stroke, where a rule \
     states it for DISABLED, as stated, disabled_alpha then being 1 (own_text): the label's where the set has no icon for \
     the button, and the colour the icon loads in where no rule states \
     toolbar.button_icon(DISABLED).color, the scope's text colour (native-theme-egui \
     style/variants.rs, disabled_cell; demo::disabled_tool_icon_color, demo::role_image; \
     egui-0.37.0 src/ui.rs:523-529, Ui::disable); an OS icon theme's icon is drawn in it over \
     a colour its own stylesheet sets where no rule states toolbar.button_icon(DISABLED).color \
     (demo::disabled_tool_tint, demo::role_image_in)";

/// Save's icon colour, per call.
pub(crate) const SAVE_ICON_DISABLED: &str = "egui: per call, at the icon's stated opacity; \
     where the theme states the grayscale rendering mode for the icon, not drawn: this is the \
     grey of an icon in a tool bar, and Save stands alone, so its picture is the enabled \
     button's in its greys, an icon of one colour loaded in the enabled one's \
     (demo::disabled_tool_gray_image, icons::custom_icon_to_gray_image); where it \
     states none, the colour the icon loads in where a rule states it for DISABLED; else the icon loads in the scope's text colour, \
     toolbar.button_label(DISABLED).color where a rule states it, else \
     toolbar.button_label(NONE).color where stated; faded with the button by the scope's \
     disabled_alpha, 1 where the theme states a disabled label of its own colour \
     (demo::disabled_tool_icon_color, demo::loaded_in; egui-0.37.0 \
     src/ui.rs:523-529, Ui::disable); an OS icon theme's icon is drawn in the disabled colour \
     a rule states over a colour its own stylesheet sets (demo::disabled_tool_tint, \
     demo::role_image_in)";

/// Save's label colour at rest, which the Disabled cell keeps where no rule states the disabled
/// one: its label's, and its icon's where no rule states the disabled icon colour.
pub(crate) const SAVE_REST_LABEL: &str = "egui: where no rule states \
     toolbar.button_label(DISABLED).color, the toolbar scope's label colour, which the Disabled \
     cell keeps, faded by its disabled_alpha: the label's where the set has no icon for the \
     button, and the colour the icon loads in where no rule states \
     toolbar.button_icon(DISABLED).color; where the theme states the grayscale rendering mode \
     for the disabled icon, the colour an icon of one colour loads in before it is greyed, \
     where no toolbar.button_icon(NONE).color is stated (demo::disabled_tool_gray_image) \
     (native-theme-egui next/build.rs, ToolbarCell panel; \
     style/variants.rs, disabled_cell; demo::disabled_tool_icon_color, demo::role_image; \
     egui-0.37.0 src/ui.rs:523-529, Ui::disable)";

/// The rows of tabs `demo::tab_bar` draws, each bar's element and its tabs': the Basic page's,
/// the page tabs and the inspector's tabs.
pub(crate) const TAB_ELEMENTS: [&str; 9] = [
    "basic.tabs.bar",
    "basic.tabs.one",
    "basic.tabs.two",
    "chrome.page_tabs",
    "chrome.page_tabs.basic",
    "chrome.page_tabs.buttons",
    "chrome.side_panel.inspector_tabs",
    "chrome.side_panel.inspector_tabs.widget",
    "chrome.side_panel.inspector_tabs.theme",
];

/// The homes a row of tabs draws per call from the installed 0.8.0 theme
/// (`demo::TabLook::of`), each with its route: what egui's `Button` and the tab scope's style
/// carry none of.
pub(crate) const TAB_PER_CALL_ROUTES: [(&str, &str); 6] = [
    (
        "tab.tab(NONE).min_size[0]",
        "egui: per call, the least tab width, which egui's Button never reads from the style \
         (demo::TabLook::of, demo::tab_bar)",
    ),
    (
        "tab.indicator(SELECTED).fill",
        "egui: per call, the colour of the selected tab's line (demo::indicator_line, \
         painted by demo::tab_bar)",
    ),
    (
        "tab.indicator(SELECTED).min_size[1]",
        "egui: per call, the thickness of the selected tab's line, the indicator's exact height \
         (demo::indicator_line)",
    ),
    (
        "tab.indicator(SELECTED).max_size[1]",
        "egui: per call, not read: the selected tab's line is min_size[1] thick, the \
         indicator's exact height (demo::indicator_line)",
    ),
    (
        "tab.indicator_side",
        "egui: per call, the edge of the selected tab its line lies along \
         (demo::indicator_line)",
    ),
    (
        "tab.active_outward_corner_radius",
        "egui: per call, the selected tab's outward corners, in its fill and outline \
         (demo::outward_radius, painted by demo::tab_bar)",
    ),
];

/// The fields of a tab's label a row of tabs applies per call (`demo::tab_label`), each with
/// its route after "per call, ": its weight, which no `TextStyle` carries.
pub(crate) const TAB_LABEL_PER_CALL: [(&str, &str); 1] = [(
    "tab.label(NONE).weight",
    "the face the showcase registers at the stated weight where the fonts hold one, else the \
     body's (demo::tab_label)",
)];

/// The homes of a switch's label and of its place the companion crate's switch reads from the
/// installed 0.8.0 theme at its home (`pages::basic::switches`), which no `mapping.toml` row
/// holds, each with its route.
pub(crate) const SWITCH_LABEL_ROUTES: [(&str, &str); 5] = [
    (
        "switch.label_gap",
        "egui: native-theme-egui-widgets Switch (docs/archive/todo_egui-widgets-spec.md §4.1) \
         paints it: the space between the track and the label where stated, else egui's own \
         spacing.icon_spacing; the two at the row's ends where switch.label_gap_stretches is \
         true (native-theme-egui-widgets switch.rs, Geometry::of, switch_ui)",
    ),
    (
        "switch.label(NONE)",
        "egui: native-theme-egui-widgets Switch (docs/archive/todo_egui-widgets-spec.md §4.1) \
         paints it: the label at its size_px where stated, lowered to the atlas's \
         text_size_cap, else egui's own, in egui's \
         Proportional family, which holds the body text's face; a stated family, weight or \
         slant is not drawn (native-theme-egui-widgets switch.rs, Geometry::of, Switch::ui)",
    ),
    (
        "switch.label(NONE).color",
        "egui: native-theme-egui-widgets Switch (docs/archive/todo_egui-widgets-spec.md §4.1) \
         paints it: the off label's colour where stated, else the body text's, \
         typography.body.color (native-theme-egui-widgets switch.rs, Look::of)",
    ),
    (
        "switch.label(CHECKED).color",
        "egui: native-theme-egui-widgets Switch (docs/archive/todo_egui-widgets-spec.md §4.1) \
         paints it: the on label's colour where a rule for CHECKED states it, else the off \
         label's, switch.label(NONE).color where stated, else the body text's, \
         typography.body.color (native-theme-egui-widgets switch.rs, Look::of)",
    ),
    (
        "switch.label(DISABLED|CHECKED).color",
        "egui: native-theme-egui-widgets Switch (docs/archive/todo_egui-widgets-spec.md §4.1) \
         paints it, a disabled on switch's label, where the theme states it for DISABLED \
         (switch.label(DISABLED), or switch.label(DISABLED|CHECKED) asking DISABLED); else \
         colors.disabled_text (native-theme-egui-widgets switch.rs, Look::of)",
    ),
];

/// The line under a listed element's row: the call that applies it where a page or the chrome
/// paints it per call ([`PER_CALL_ROUTES`], whose `row_` ids name every row by prefix and whose
/// other ids name one element each; [`TAB_PER_CALL_ROUTES`] on [`TAB_ELEMENTS`]), the companion
/// crate's button where it draws one ([`widget_button_route`], on [`WIDGET_BUTTONS`]), the
/// companion crate's switch where it reads a home of its label ([`SWITCH_LABEL_ROUTES`]), the toolbar
/// scope or the showcase where it applies a tool button's own ([`TOOL_BUTTON_ROUTES`], on a
/// tool button or its icon, [`TOOL_BUTTONS`]), the showcase where it pads a tool button
/// ([`TOOL_PADDING_ROUTES`], on those and on [`TOOL_PADDED`]), the chrome where it lays the side-panel toggle's
/// own looks or icon colour ([`TOGGLE_ROUTES`], on the toggle or its icon, [`TOGGLE`]), the
/// flat button's own states on the other flat buttons ([`FLAT_BUTTON_ROUTES`], [`FLAT_BUTTONS`]), else
/// [`how_line`]'s, from the `mapping.toml` row that holds the home, a tab's label with its
/// fields [`TAB_LABEL_PER_CALL`] names by their call.
pub(crate) fn listed_how(manifest: &Manifest, element: &str, home: &str, seams: &[Seam]) -> String {
    let names = |id: &str| {
        if id.ends_with("row_") {
            element.starts_with(id)
        } else {
            element == id
        }
    };
    let tab = TAB_ELEMENTS.contains(&element);
    let tab_route = tab
        .then(|| TAB_PER_CALL_ROUTES.iter().find(|(h, _)| *h == home))
        .flatten()
        .map(|(_, line)| *line);
    let switch_route = SWITCH_LABEL_ROUTES
        .iter()
        .find(|(h, _)| *h == home)
        .map(|(_, line)| *line);
    let widget = widget_button(element).is_some();
    let tool = TOOL_BUTTONS.iter().any(|id| button_or_icon(element, id));
    let tool_route = tool
        .then(|| TOOL_BUTTON_ROUTES.iter().find(|(h, _)| *h == home))
        .flatten()
        .map(|(_, line)| *line);
    let padding_route = ((tool && !widget) || TOOL_PADDED.contains(&element))
        .then(|| TOOL_PADDING_ROUTES.iter().find(|(h, _)| *h == home))
        .flatten()
        .map(|(_, line)| *line);
    let toggle_route = button_or_icon(element, TOGGLE)
        .then(|| TOGGLE_ROUTES.iter().find(|(h, _)| *h == home))
        .flatten()
        .map(|(_, line)| *line);
    let flat_route = FLAT_BUTTONS
        .contains(&element)
        .then(|| FLAT_BUTTON_ROUTES.iter().find(|(h, _)| *h == home))
        .flatten()
        .map(|(_, line)| *line);
    if let Some(line) = PER_CALL_ROUTES
        .iter()
        .find(|(id, h, _)| names(id) && *h == home)
        .map(|(_, _, line)| *line)
    {
        return line.to_string();
    }
    if let Some(line) = widget_button_route(element, home) {
        return line;
    }
    tab_route
        .or(switch_route)
        .or(tool_route)
        .or(padding_route)
        .or(toggle_route)
        .or(flat_route)
        .map_or_else(
            || {
                if tab {
                    how_line_with(manifest, home, seams, &TAB_LABEL_PER_CALL)
                } else {
                    how_line(manifest, home, seams)
                }
            },
            str::to_string,
        )
}

/// The line under a listed home of a toolbar's button of a label alone that the theme draws as a
/// push button (`toolbar.text_button_as_push_button`; `demo::InstanceInfo::pushed`), as the iced
/// showcase routes one: a home of the tool button's own parts (`toolbar.button`,
/// `.button_label`, `.button_icon`), the width of one of an icon alone and the flat variant's
/// padding not drawn; a push button's
/// home the widgets crate's push button's ([`kind_route`] of `ButtonKind::Push`, held as the
/// button is: Edit switched, Save disabled, the others off); any other home by its
/// `mapping.toml` row on `seams`, the push button's scope the widget opens ([`how_line`]).
pub(crate) fn pushed_tool_how(
    manifest: &Manifest,
    element: &str,
    home: &str,
    seams: &[Seam],
) -> String {
    let tool_part = [
        "toolbar.button(",
        "toolbar.button_label(",
        "toolbar.button_icon(",
        "toolbar.image_button_width",
    ]
    .iter()
    .any(|part| home.starts_with(part));
    if tool_part || home.starts_with("button.body(NONE; variant=Flat).") {
        return format!(
            "not drawn: the button shows its label alone and is drawn as a push button \
             (toolbar.text_button_as_push_button), in the push button's form, not by {home} \
             ({WIDGET_BUTTON_CALL})"
        );
    }
    let held = match widget_button(element) {
        Some((_, held)) => held,
        None if button_or_icon(element, "basic.icons.save") => Held::Disabled,
        None => Held::Off,
    };
    kind_route(ButtonKind::Push, held, home).unwrap_or_else(|| how_line(manifest, home, seams))
}

/// The rows of a `mapping.toml` row for an instance drawn with `seams` under `preset`: its home,
/// where the row holds on `preset` ([`Row::homes_on`]), with its value in `shown` in the listed
/// rows' text, a text style's family as `family` labels it, and the row's route.
pub(crate) fn manifest_rows(
    row: &Row,
    (shown, preset): (&InfoTheme, &str),
    family: &dyn Fn(&str, &StatedFont) -> String,
    seams: &[Seam],
) -> Vec<InfoRow<Color>> {
    row.homes_on(preset)
        .iter()
        .map(|home| {
            let (value, colour) = shown.value(home, family);
            InfoRow {
                leaf: home.clone(),
                value,
                colour,
                how: Route::of(row, home, seams).line(),
            }
        })
        .collect()
}

/// What Widget Info shows for the hovered instance (R11 §B), in the shared crate's form
/// (`info::ListedInfo`): its title, a "Theme" row per home, and what egui draws there that the
/// theme states nothing for.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct InfoView(ListedInfo<Color>);

impl std::ops::Deref for InfoView {
    type Target = ListedInfo<Color>;

    fn deref(&self) -> &ListedInfo<Color> {
        &self.0
    }
}

impl InfoView {
    /// The view of `shown`: for an element of `docs/showcase-elements.toml`, its name and state
    /// and a row per home of the list, in its order, each value read from the installed 0.8.0
    /// theme `info` as the three showcases read it (`info::listed_info`); for any other
    /// instance, its kind and a row per home of each `mapping.toml` row of its seams
    /// ([`manifest_rows`]). Each text style's family is named by the family egui draws
    /// (`demo::DrawnFamilies::home_label`, the fonts read from `ctx`, the atlas's notes from
    /// `atlas`).
    pub(crate) fn of(
        shown: &Shown,
        elements: &[crate::elements::ShowcaseElement],
        manifest: &Manifest,
        (info, preset): (&InfoTheme, &str),
        (atlas, ctx): (&OldAtlas, &egui::Context),
    ) -> Self {
        let families = crate::demo::DrawnFamilies::of(ctx, atlas);
        let family = |path: &str, font: &StatedFont| {
            families.as_ref().map_or_else(
                || "error: the atlas holds no 0.8.0 light theme, whose families egui draws".into(),
                |families| families.home_label(path, font),
            )
        };
        let seams = &shown.info.seams;
        // A row's route, with each note `mapping.toml` records on a row that holds its home or
        // a field of it, once, and each exception such a row records for the preset shown.
        let with_exceptions = |line: String, home: &str| {
            let rows = || manifest.rows.iter().filter(|r| r.holds_within(home));
            let mut notes: Vec<&str> = rows().filter_map(|r| r.note.as_deref()).collect();
            notes.dedup();
            let line = notes
                .into_iter()
                .fold(line, |line, note| format!("{line}; {note}"));
            rows()
                .flat_map(|r| r.exceptions.iter())
                .filter(|(p, _)| p == preset)
                .fold(line, |line, (_, why)| format!("{line}; on {preset}: {why}"))
        };
        let listed = shown
            .info
            .element
            .as_deref()
            .and_then(|id| elements.iter().find(|e| e.id == id));
        let not_themeable = shown
            .info
            .not_themeable
            .iter()
            .map(|(what, note)| format!("{what}: {note}"))
            .collect();
        if let Some(element) = listed {
            return InfoView(support_info::listed_info(
                element,
                &info.theme,
                &info.json,
                family,
                |home| {
                    let how = if shown.info.pushed {
                        pushed_tool_how(manifest, &element.id, home, seams)
                    } else {
                        listed_how(manifest, &element.id, home, seams)
                    };
                    with_exceptions(how, home)
                },
                not_themeable,
            ));
        }
        let mut rows: Vec<&Row> = seams.iter().flat_map(|s| manifest.rows_for(s)).collect();
        rows.sort_by(|a, b| a.home.cmp(&b.home));
        rows.dedup_by(|a, b| a.home == b.home);
        let mut shown_rows: Vec<InfoRow<Color>> = Vec::new();
        for row in rows {
            for mut home in manifest_rows(row, (info, preset), &family, seams) {
                if shown_rows.iter().any(|r| r.leaf == home.leaf) {
                    continue;
                }
                home.how = with_exceptions(home.how, &home.leaf);
                shown_rows.push(home);
            }
        }
        let rows = shown_rows;
        InfoView(ListedInfo {
            title: shown.info.kind.to_string(),
            rows,
            not_themeable,
        })
    }

    /// What Copy puts on the clipboard: the text the panel shows, in the three showcases'
    /// form (`ListedInfo::copy_text`).
    pub(crate) fn text(&self) -> String {
        self.0.copy_text()
    }
}

/// The values of a row's homes on `preset` in `shown` ([`Row::homes_on`]), each family as the
/// theme states it: the value alone for one home, else each `<home> <value>`, joined by "; ";
/// and the first colour among them.
fn homes_text(row: &Row, (shown, preset): (&InfoTheme, &str)) -> (String, Option<Color>) {
    let values: Vec<(&String, (String, Option<Color>))> = row
        .homes_on(preset)
        .iter()
        .map(|home| (home, shown.value(home, &as_stated)))
        .collect();
    let colour = values.iter().find_map(|(_, (_, colour))| *colour);
    let text = match values.as_slice() {
        [] => "(no home)".to_string(),
        [(_, (value, _))] => value.clone(),
        many => many
            .iter()
            .map(|(home, (value, _))| format!("{home} {value}"))
            .collect::<Vec<_>>()
            .join("; "),
    };
    (text, colour)
}

/// The Theme Map's four cells of one row (§10.4, the Theme Map row): the home, its value on the
/// 0.8.0 model now where the row holds on `preset` (`homes_text`), the verdict, and the sinks with their scope
/// or surface joined by "; " — for an `unmappable` row its `sub_tag` and `upstream` instead, for
/// a `tested_by` row its route; and beside them the first colour among the homes' values on
/// `preset` in `shown`, as egui's colour, for the row's swatch, `None` where no home holds a
/// colour.
pub(crate) fn row_cells(
    row: &Row,
    shown: (&InfoTheme, &str),
) -> ([String; 4], Option<egui::Color32>) {
    let (value, colour) = homes_text(row, shown);
    let sinks = if row.verdict == Verdict::Unmappable {
        format!(
            "{}: {}",
            row.sub_tag.as_deref().unwrap_or_default(),
            row.upstream.as_deref().unwrap_or_default()
        )
    } else if let Some(check) = &row.checked_by {
        format!("per call; {check}")
    } else {
        row.sinks
            .iter()
            .map(sink_text)
            .collect::<Vec<_>>()
            .join("; ")
    };
    (
        [
            row.home.clone(),
            value,
            row.verdict.name().to_string(),
            sinks,
        ],
        colour.map(native_theme_egui::to_color32),
    )
}

/// Text in the side panel's font (`sidebar.item_label(NONE)`: `Body` in the sidebar scope the inspector is
/// drawn in), wrapping at the width it is given.
fn note(ui: &mut egui::Ui, text: impl Into<String>, weak: bool) -> egui::Response {
    let mut text = egui::RichText::new(text);
    if weak {
        text = text.weak();
    }
    ui.add(egui::Label::new(text).wrap())
}

/// A name over its value, one label, the gpui showcase's inspector `row` and note line
/// (`showcase-gpui/inspector.rs:546-554`, `:930-931`): the name in the weak text colour
/// (gpui's `muted_foreground` is `colors.window.foreground_muted`, as egui's `weak_text_color` is, parity
/// rule R3), the value and each line after it in the text colour, all in the side panel's font
/// (`sidebar.item_label(NONE)`, `Body` in the sidebar scope), wrapping.
pub(crate) fn key_value(ui: &mut egui::Ui, key: &str, lines: &[String]) -> egui::Response {
    let font = egui::TextStyle::Body.resolve(ui.style());
    let (weak, strong) = (ui.visuals().weak_text_color(), ui.visuals().text_color());
    let mut job = egui::text::LayoutJob::default();
    job.append(key, 0.0, egui::TextFormat::simple(font.clone(), weak));
    for line in lines {
        job.append("\n", 0.0, egui::TextFormat::simple(font.clone(), strong));
        job.append(line, 0.0, egui::TextFormat::simple(font.clone(), strong));
    }
    ui.add(egui::Label::new(job).wrap())
}

/// A colour's cell in a one-line table column, the Theme Map's Value: a `SWATCH_SIZE` square of
/// the colour ([`paint_swatch`]), then `text` beside it in the cell's own wrap mode, so a column
/// narrower than the two cuts the text short with egui's ellipsis, its whole text on hover
/// (`pages::data::one_line_cells`), where a wrapping label with the swatch as its first row's
/// leading space moved a text with no room on that row onto rows the one-line cell clips away
/// (epaint 0.36.2 `src/text/text_layout.rs:668-684`, `line_break`). The two are laid out in the
/// cell's whole height, centred down it as a plain cell's text is
/// (`pages::data::centred_cells`), where `ui.horizontal` laid them in a row `interact_size.y`
/// tall (egui 0.36.2 `src/ui.rs:2376-2379`), at some text scales taller than the table's row,
/// which put the swatch and its text below the row's centre.
pub(crate) fn swatch_cell(
    ui: &mut egui::Ui,
    r: Option<&ResolvedTheme>,
    colour: egui::Color32,
    text: egui::RichText,
) -> egui::Response {
    ui.with_layout(crate::pages::data::centred_cells(), |ui| {
        let size = egui::Vec2::splat(crate::SWATCH_SIZE);
        let (square, _) = ui.allocate_exact_size(size, egui::Sense::hover());
        paint_swatch(ui, r, square, colour);
        ui.label(text);
    })
    .response
}

/// `rect` filled with `colour` and framed as the theme frames a plain box, of the installed
/// 0.8.0 theme `r`: `layout.border_width` wide, `layout.corner_radius` round, in
/// `colors.window.border`, as the gpui showcase's `demo_frame` frames it; where the theme states
/// no border colour, or without an installed 0.8.0 theme, egui's own line of a plain box,
/// `widgets.noninteractive.bg_stroke` (0.8.0 spec §10, rule 0), and no rounding without a theme.
fn paint_swatch(ui: &egui::Ui, r: Option<&ResolvedTheme>, rect: egui::Rect, colour: egui::Color32) {
    let own = ui.visuals().widgets.noninteractive.bg_stroke;
    let (radius, stroke) = r.map_or((egui::CornerRadius::ZERO, own), |r| {
        let line = r
            .colors
            .window
            .border
            .map_or(own.color, native_theme_egui::to_color32);
        (
            native_theme_egui::convert::to_corner_radius(
                egui::CornerRadius::ZERO,
                r.layout.corner_radius,
            ),
            egui::Stroke::new(r.layout.border_width, line),
        )
    });
    ui.painter()
        .rect(rect, radius, colour, stroke, egui::StrokeKind::Inside);
}

/// The text Widget Info shows before anything is hovered, the three showcases' own.
pub(crate) const INFO_HINT: &str = "Hover any widget to see what the theme sets on it.";

/// The fonts and colours Widget Info draws with (R11 §B), of the installed 0.8.0 theme: the
/// `Body` style of the sidebar scope the inspector is drawn in, the side panel's item text, in
/// `sidebar.item_label(NONE).color`, the title and the section names at `SEMIBOLD_WEIGHT`, the
/// lines under the rows in `colors.window.foreground_muted`; every line one line tall, the
/// text's size × `typography.line_height_multiplier`. Where the theme states no colour, or
/// without an installed 0.8.0 theme, egui's own text and weak text colours of the scope (0.8.0 spec
/// §10, rule 0); without one, egui's own line, the font's row height.
struct InfoText {
    regular: egui::FontId,
    semibold: egui::FontId,
    line: f32,
    colour: egui::Color32,
    muted: egui::Color32,
}

impl InfoText {
    fn of(ui: &egui::Ui, r: Option<&ResolvedTheme>) -> Self {
        let regular = egui::TextStyle::Body.resolve(ui.style());
        let visuals = ui.visuals();
        let (own_colour, own_muted) = (visuals.text_color(), visuals.weak_text_color());
        let line = r.map_or_else(
            || ui.fonts_mut(|f| f.row_height(&regular)),
            |r| regular.size * r.typography.line_height_multiplier,
        );
        let colour = r
            .and_then(|r| {
                native_theme_egui::text_color_of(&r.sidebar.item_label(WidgetState::NONE))
            })
            .unwrap_or(own_colour);
        let muted = r
            .and_then(|r| r.colors.window.foreground_muted)
            .map_or(own_muted, native_theme_egui::to_color32);
        Self {
            semibold: crate::demo::semibold_font(ui, regular.size),
            line,
            regular,
            colour,
            muted,
        }
    }

    /// `text` laid out on one line, never wrapped: a line wider than the panel is clipped.
    fn galley(
        &self,
        ui: &egui::Ui,
        text: &str,
        font: &egui::FontId,
        colour: egui::Color32,
    ) -> std::sync::Arc<egui::Galley> {
        let mut job =
            egui::text::LayoutJob::simple_singleline(text.to_string(), font.clone(), colour);
        if let Some(section) = job.sections.first_mut() {
            section.format.line_height = Some(self.line);
        }
        ui.fonts_mut(|f| f.layout_job(job))
    }

    /// `text` at the cursor, wrapped at the room there is, as gpui's panel wraps its hint; the
    /// rectangle it paints.
    fn wrapped(
        &self,
        ui: &mut egui::Ui,
        text: &str,
        font: &egui::FontId,
        colour: egui::Color32,
    ) -> egui::Rect {
        let mut job = egui::text::LayoutJob::simple(
            text.to_string(),
            font.clone(),
            colour,
            ui.available_width(),
        );
        if let Some(section) = job.sections.first_mut() {
            section.format.line_height = Some(self.line);
        }
        let galley = ui.fonts_mut(|f| f.layout_job(job));
        let (rect, response) = ui.allocate_exact_size(galley.size(), egui::Sense::hover());
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, text));
        let shown = painted(ui, rect, &galley);
        ui.painter().galley(rect.min, galley, colour);
        shown
    }

    /// `text` at the cursor, one line tall and as wide as it is, clipped at the room there is;
    /// the rectangle it paints (`painted`).
    fn line(
        &self,
        ui: &mut egui::Ui,
        text: &str,
        font: &egui::FontId,
        colour: egui::Color32,
    ) -> egui::Rect {
        let galley = self.galley(ui, text, font, colour);
        let size = egui::vec2(galley.size().x.min(ui.available_width()), self.line);
        let (rect, response) = ui.allocate_exact_size(size, egui::Sense::hover());
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, text));
        let shown = painted(ui, rect, &galley);
        ui.painter()
            .with_clip_rect(rect)
            .galley(rect.min, galley, colour);
        shown
    }
}

/// The rectangle `galley` paints when drawn at `rect`'s corner and clipped to its width: epaint
/// draws a galley on the pixel its corner rounds to (`round_text_to_pixels`, on by default,
/// `epaint/src/tessellator.rs:2024-2025`) and lays each row out a whole number of pixels tall
/// (`epaint/src/text/text_layout.rs:971`), so a line one line box tall where that box is a
/// fraction of a pixel (`sidebar.item_label(NONE)`'s size × `typography.line_height_multiplier`) paints the whole row
/// from the rounded corner.
fn painted(ui: &egui::Ui, rect: egui::Rect, galley: &egui::Galley) -> egui::Rect {
    use egui::emath::GuiRounding as _;
    egui::Rect::from_min_size(
        rect.min.round_to_pixels(ui.pixels_per_point()),
        egui::vec2(rect.width(), galley.size().y),
    )
}

/// Widget Info's Copy box's padding, top, right, bottom, left: each side
/// `button.body(NONE).padding` of the installed 0.8.0 theme `r` states, else the scope's own
/// button padding `own` (`Spacing::button_padding`, `y` above and below, `x` left and right), as
/// egui's other buttons keep it on a side the theme leaves unstated (0.8.0 spec §10, rule 0).
pub(crate) fn copy_padding(own: egui::Vec2, r: Option<&ResolvedTheme>) -> [f32; 4] {
    let [top, right, bottom, left] = r.map_or([None; 4], |r| {
        native_theme_egui::padding_of(&r.button.body(WidgetState::NONE))
    });
    [
        top.unwrap_or(own.y),
        right.unwrap_or(own.x),
        bottom.unwrap_or(own.y),
        left.unwrap_or(own.x),
    ]
}

/// The Widget tab (R11 §B), laid out as the three showcases lay it out: the title flush left
/// and Copy flush right on one row, `layout.section_gap` below it the "Theme" section's name,
/// then each row `layout.widget_gap` below the one before — a colour's swatch, a square one line
/// tall, `layout.widget_gap` before the text `<leaf> <value>`, and under the text the muted line
/// of how egui applies it — and, `layout.section_gap` below, "Not themeable" and its lines. A
/// section gap the theme leaves unstated is the showcase's own ([`crate::demo::section_gap`]), a
/// widget gap none. Copy is a flat button, padded by
/// `button.body(NONE).padding` ([`copy_padding`]) and rounded by its corners, unframed at rest, and under the
/// pointer and while pressed or focused filled, outlined and lettered as
/// `button.body(HOVER|PRESSED; variant=Flat)` and its label state, the outline focused
/// `FOCUS_VISIBLE`'s, where a rule states them for the state, else egui's own
/// (`flat_button`; 0.8.0 spec §10, rule 0). All of the installed 0.8.0 theme `r`. The content
/// records nothing (§10.4); it places the Widget Info elements of `docs/showcase-elements.toml`.
pub(crate) fn widget_tab(
    ui: &mut egui::Ui,
    r: Option<&ResolvedTheme>,
    view: Option<Result<InfoView, String>>,
    reg: &mut crate::demo::Registry,
) {
    use native_theme_egui as nx;
    let text = InfoText::of(ui, r);
    ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
    let view = match view {
        None => {
            let rect = text.wrapped(ui, INFO_HINT, &text.regular, text.muted);
            reg.place(ui, "chrome.info.hint", rect);
            return;
        }
        Some(Err(error)) => {
            text.line(
                ui,
                &format!("Widget Info is unavailable: {error}"),
                &text.regular,
                text.muted,
            );
            return;
        }
        Some(Ok(view)) => view,
    };
    let widget_gap = r.and_then(|r| r.layout.widget_gap).unwrap_or_default();
    let section_gap = r.map(crate::demo::section_gap).unwrap_or_default();

    // The title row: the title and Copy, centred on each other.
    let title = text.galley(ui, &view.title, &text.semibold, text.colour);
    let copy_text = text.galley(ui, "Copy", &text.regular, text.colour);
    let [top, right, bottom, left] = copy_padding(ui.spacing().button_padding, r);
    let copy_size = egui::vec2(copy_text.size().x + left + right, text.line + top + bottom);
    let row_height = copy_size.y.max(text.line);
    let (row, title_row) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), row_height),
        egui::Sense::hover(),
    );
    title_row.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &view.title));
    // A title wider than the room before Copy is clipped at its end, as the lines below it are.
    let title_room = (row.width() - copy_size.x - widget_gap).max(0.0);
    let title_rect = egui::Rect::from_min_size(
        egui::pos2(row.left(), row.center().y - 0.5 * text.line),
        egui::vec2(title.size().x.min(title_room), text.line),
    );
    let title_shown = painted(ui, title_rect, &title);
    ui.painter()
        .with_clip_rect(title_rect.intersect(ui.clip_rect()))
        .galley(title_rect.min, title, text.colour);
    reg.place(ui, "chrome.info.title", title_shown);
    let copy_rect = egui::Rect::from_min_size(
        egui::pos2(
            row.right() - copy_size.x,
            row.center().y - 0.5 * copy_size.y,
        ),
        copy_size,
    );
    let copy = ui.interact(
        copy_rect,
        ui.scope_id().with("info copy"),
        egui::Sense::click(),
    );
    copy.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, "Copy"));
    // A flat button, unframed at rest: under the pointer and pressed or focused, the flat
    // button's states laid over the scope's (`flat_button`, as `demo::flat` lays them),
    // egui's `active` entry for a press and a keyboard focus alike. The notes are the flat
    // button's homes', which the recorded flat buttons list; the Widget tab records nothing.
    let mut visuals = ui.visuals().clone();
    if let Some(r) = r {
        let _notes = nx::flat_button(r, ui.ctx().theme(), &mut visuals);
    }
    let widgets = &visuals.widgets;
    let entry = if copy.is_pointer_button_down_on() || copy.has_focus() {
        Some(&widgets.active)
    } else if copy.hovered() {
        Some(&widgets.hovered)
    } else {
        None
    };
    let colour = entry.map_or(text.colour, egui::style::WidgetVisuals::text_color);
    if let Some(entry) = entry {
        let radius = r
            .and_then(|r| nx::radius_of(&r.button.body(WidgetState::NONE)))
            .map_or(widgets.inactive.corner_radius, |radius| {
                native_theme_egui::convert::to_corner_radius(egui::CornerRadius::ZERO, radius)
            });
        ui.painter().rect(
            copy_rect,
            radius,
            entry.weak_bg_fill,
            entry.bg_stroke,
            egui::StrokeKind::Inside,
        );
    }
    let copy_label = text.galley(ui, "Copy", &text.regular, colour);
    let at = egui::pos2(
        copy_rect.left() + left,
        copy_rect.center().y - 0.5 * text.line,
    );
    ui.painter().galley(at, copy_label, colour);
    reg.place(ui, "chrome.info.copy", copy_rect);
    if copy.clicked() {
        ui.ctx().copy_text(view.text());
    }

    ui.add_space(section_gap);
    let section = text.line(ui, "Theme", &text.semibold, text.colour);
    reg.place(ui, "chrome.info.section.theme", section);
    for (index, row) in view.rows.iter().enumerate() {
        let [value_line, _] = row.lines();
        ui.add_space(widget_gap);
        let (rect, response) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), text.line + text.line),
            egui::Sense::hover(),
        );
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::Label, true, row.lines().join("\n"))
        });
        let mut x = rect.left();
        let swatch = row.colour.map(|colour| {
            let square = egui::Rect::from_min_size(rect.min, egui::Vec2::splat(text.line));
            paint_swatch(ui, r, square, nx::to_color32(colour));
            x += text.line + widget_gap;
            square
        });
        let line = text.galley(ui, &value_line, &text.regular, text.colour);
        // A line wider than the row is clipped at its end.
        let room = (rect.right() - x).max(0.0);
        let line_rect = egui::Rect::from_min_size(
            egui::pos2(x, rect.top()),
            egui::vec2(line.size().x.min(room), text.line),
        );
        let line_shown = painted(ui, line_rect, &line);
        ui.painter()
            .with_clip_rect(line_rect)
            .galley(line_rect.min, line, text.colour);
        let how = text.galley(ui, &row.how, &text.regular, text.muted);
        let how_rect = egui::Rect::from_min_size(
            egui::pos2(x, line_rect.bottom()),
            egui::vec2(how.size().x.min(room), text.line),
        );
        let how_shown = painted(ui, how_rect, &how);
        ui.painter()
            .with_clip_rect(how_rect)
            .galley(how_rect.min, how, text.muted);
        if index == 0 {
            // The row across the panel's text column, from the top of what it paints (its
            // swatch and its first line) to the foot of its second line.
            let top = swatch.map_or(line_shown.top(), |square| {
                square.top().min(line_shown.top())
            });
            let shown = egui::Rect::from_x_y_ranges(rect.x_range(), top..=how_shown.bottom());
            reg.place(ui, "chrome.info.row_1", shown);
            if let Some(square) = swatch {
                reg.place(ui, "chrome.info.row_1.swatch", square);
            }
            reg.place(ui, "chrome.info.row_1.text", line_shown);
            reg.place(ui, "chrome.info.row_1.how", how_shown);
        }
    }
    if !view.not_themeable.is_empty() {
        ui.add_space(section_gap);
        text.line(ui, "Not themeable", &text.semibold, text.colour);
        for line in &view.not_themeable {
            ui.add_space(widget_gap);
            text.line(ui, line, &text.regular, text.muted);
        }
    }
}

/// The Theme tab: `name()`, `os_mode()`, `accessibility()`, every `Note`, the atlas's, the
/// companion crate's widgets' (`native_theme_egui_widgets::fills_unmapped`) and the
/// showcase's drawing sites' (`demo::drawn_fills_unmapped`), and each face the
/// showcase did not add at another weight (`demo::Semibold::invalid`), the
/// fonts of the installed 0.8.0 theme, `typography.body` and `typography.monospace`, by the
/// families egui draws (`demo::DrawnFamilies`) in their defined units (§8.7), the window-frame
/// facts of §10.4, and the manifest's `[unwritten]` table; the theme is the one the pages draw
/// (`OldAtlas::shown`).
pub(crate) fn theme_tab(
    ui: &mut egui::Ui,
    atlas: &OldAtlas,
    semibold: &crate::demo::Semibold,
    manifest: &Result<Manifest, String>,
) {
    let r = atlas.shown(ui.ctx());
    // The section names as the Widget tab draws its own (`widget_tab`): one heading style in
    // the panel, whichever tab is shown.
    let text = InfoText::of(ui, r);
    let section = |ui: &mut egui::Ui, title: &str| {
        text.line(ui, title, &text.semibold, text.colour);
    };
    let row = |ui: &mut egui::Ui, key: &str, value: String| {
        key_value(ui, key, &[value]);
    };
    // Sections and rows as the gpui showcase's Theme tab (`showcase-gpui/inspector.rs:198-242`).
    section(ui, "Theme");
    row(ui, "name", atlas.name().to_string());
    row(ui, "os_mode", format!("{:?}", atlas.os_mode()));
    let prefs = atlas.accessibility();
    row(
        ui,
        "text_scaling_factor",
        prefs.text_scaling_factor.to_string(),
    );
    row(ui, "reduce_motion", prefs.reduce_motion.to_string());
    row(ui, "high_contrast", prefs.high_contrast.to_string());
    row(
        ui,
        "reduce_transparency",
        prefs.reduce_transparency.to_string(),
    );
    section(ui, "Notes");
    // The companion crate's widgets and the showcase's own drawing sites report a fill they
    // draw egui's own in place of on the atlas's channel
    // (`native_theme_egui_widgets::fills_unmapped`, `demo::drawn_fills_unmapped`); each note
    // is listed once, the atlas's first, then the widgets crate's, then the drawing sites': a
    // fill the atlas's own styles take, or one both a widget and a drawing site read, is one
    // note.
    let widget_notes = r.map(|r| {
        let mut notes: Vec<native_theme_egui::Note> = Vec::new();
        for n in native_theme_egui_widgets::fills_unmapped(r)
            .into_iter()
            .chain(crate::demo::drawn_fills_unmapped(r))
        {
            if !atlas.notes().contains(&n) && !notes.contains(&n) {
                notes.push(n);
            }
        }
        notes
    });
    let widget_notes = widget_notes.as_deref().unwrap_or_default();
    if atlas.notes().is_empty() && widget_notes.is_empty() && semibold.invalid().is_empty() {
        note(ui, "none", true);
    }
    for note in atlas.notes().iter().chain(widget_notes) {
        let kind: String = format!("{note:?}")
            .chars()
            .take_while(|c| c.is_alphanumeric())
            .collect();
        row(ui, &kind, crate::demo::note_text(note));
    }
    // The showcase's own faces at other weights that epaint cannot load (`Semibold::add_face`).
    for (family, weight) in semibold.invalid() {
        row(
            ui,
            "FontDataInvalid",
            format!(
                "the showcase's face of {family:?} at weight {weight} failed epaint's parse and \
                 is not added; text at weight {weight} is drawn in the body's face"
            ),
        );
    }
    section(ui, "Fonts");
    match r.zip(crate::demo::DrawnFamilies::of(ui.ctx(), atlas)) {
        Some((r, families)) => {
            let (body, mono) = (&r.typography.body, &r.typography.monospace);
            row(ui, "font_family", families.label(&body.family, false));
            row(ui, "font_size", support_status::defined_size(body));
            row(ui, "mono_font_family", families.label(&mono.family, true));
            row(ui, "mono_font_size", support_status::defined_size(mono));
        }
        None => {
            note(ui, "the atlas holds no 0.8.0 theme", true);
        }
    }
    section(ui, "Window");
    row(
        ui,
        "decorations",
        "on: the showcase asks for the OS's frame (ViewportBuilder::with_decorations(true))"
            .to_string(),
    );
    row(
        ui,
        "frame",
        "the OS's, or winit's Adwaita-styled one where the compositor leaves the frame to the application; the showcase draws no title bar (§10.4)"
            .to_string(),
    );
    section(ui, "Fields left at egui's own value");
    match manifest {
        Ok(manifest) => {
            for (path, why) in &manifest.unwritten {
                row(ui, path, why.clone());
            }
        }
        Err(error) => {
            note(ui, format!("the manifest did not parse: {error}"), true);
        }
    }
}
