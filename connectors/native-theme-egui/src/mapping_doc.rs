//! The mapping document (spec §5.7, §5.9): `src/mapping.md`, rendered from `mapping.toml`,
//! so the rows, the totals and the base-owner table the rustdoc shows cannot drift from the
//! manifest. `mapping_md_is_current` fails when the committed file differs from the render;
//! `regenerate_mapping_md` (ignored) rewrites it. The typed reader of `mapping.toml`
//! ([`Manifest`]) and the location keys it names live here, beside the file.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "a test fails by panicking"
)]

use std::collections::BTreeMap;
use std::fmt::Write as _;

use native_theme_showcase_support::homes::{canonical, names};

use crate::Surface;

const CURRENT: &str = include_str!("mapping.md");
const REGENERATE: &str = "cargo test -p native-theme-egui --lib -- --ignored regenerate_mapping_md";

/// The manifest, parsed. `include_str!` binds the test to the committed file.
pub(crate) fn manifest() -> toml::Table {
    toml::from_str(include_str!("../mapping.toml")).expect("mapping.toml parses")
}

/// A row's verdict (§2, §13.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Verdict {
    Direct,
    Scoped,
    Derived,
    Unmappable,
}

/// One sink of a row (§13.1): `{ path, scope?, variant?, surface?, leaf?, when? }`.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Sink {
    pub(crate) path: String,
    pub(crate) scope: Option<String>,
    pub(crate) variant: Option<String>,
    pub(crate) surface: Option<String>,
    /// On a row with two leaves: the one whose value the sink carries.
    pub(crate) leaf: Option<String>,
    pub(crate) when: Option<String>,
}

/// One row of the manifest, keyed by its 0.8.0 home in [`Manifest::rows`].
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Row {
    /// The row's `leaf`: the 0.7.2 field (or the two) the row described before the 0.8.0 cut, a
    /// label only.
    pub(crate) leaves: Vec<String>,
    /// The row's `only_on`: the presets the row holds on alone, where the 0.7.2 table of homes
    /// placed its leaf at this home only there.
    pub(crate) only_on: Vec<String>,
    /// The row's `not_on`: the presets the row does not hold on.
    pub(crate) not_on: Vec<String>,
    /// The row's `also`: homes of the same property its sinks carry with its own.
    pub(crate) also: Vec<String>,
    pub(crate) verdict: Verdict,
    pub(crate) sinks: Vec<Sink>,
    pub(crate) tested_by: Option<String>,
    pub(crate) probe: Option<toml::Value>,
    pub(crate) sub_tag: Option<String>,
    pub(crate) upstream: Option<String>,
    pub(crate) exceptions: Vec<(String, String)>,
    pub(crate) note: Option<String>,
}

/// One of the manifest's `[[groups]]`: homes no row holds that share one route, which no sink
/// carries.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Group {
    /// The group's `homes`: the patterns its homes are named by
    /// (`native_theme_showcase_support::homes::names`).
    pub(crate) patterns: Vec<String>,
    pub(crate) verdict: Verdict,
    pub(crate) tested_by: Option<String>,
    pub(crate) sub_tag: Option<String>,
    pub(crate) upstream: Option<String>,
    pub(crate) note: Option<String>,
}

/// What holds a home ([`Holders::of`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Holder<'a> {
    /// The row of the home, of a home beside it (`also`) or of the entry it is a field of, by the
    /// row's key.
    Row(&'a str),
    /// The group at this place of [`Manifest::groups`], by this pattern of it.
    Group(usize, &'a str),
}

/// What holds each home: the rows by their homes, each query in one order
/// (`native_theme_showcase_support::homes::canonical`), then the groups.
pub(crate) struct Holders<'a> {
    rows: BTreeMap<String, &'a str>,
    groups: &'a [Group],
}

impl<'a> Holders<'a> {
    pub(crate) fn new(manifest: &'a Manifest) -> Self {
        let homes = manifest.rows.iter().flat_map(|(home, row)| {
            std::iter::once(home)
                .chain(&row.also)
                .map(move |h| (canonical(h), home.as_str()))
        });
        Self {
            rows: homes.collect(),
            groups: &manifest.groups,
        }
    }

    /// What holds `home`: its row, else the row of an entry it is a field of
    /// (`dialog.header_padding` of its `.top`), else the first group one of whose patterns names
    /// it; `None` where nothing does.
    pub(crate) fn of(&self, home: &str) -> Option<Holder<'a>> {
        let home = canonical(home);
        let entries = home
            .rmatch_indices(['.', '['])
            .map(|(i, _)| &home[..i])
            .filter(|entry| !entry.contains('(') || entry.contains(')'));
        if let Some(row) = std::iter::once(home.as_str())
            .chain(entries)
            .find_map(|h| self.rows.get(h).copied())
        {
            return Some(Holder::Row(row));
        }
        self.groups.iter().enumerate().find_map(|(n, group)| {
            let pattern = group.patterns.iter().find(|p| names(p, &home))?;
            Some(Holder::Group(n, pattern))
        })
    }
}

/// `mapping.toml`, typed: the rows by home, the `[[groups]]` of the homes no row holds and the
/// `[unwritten]` table (§13.1).
pub(crate) struct Manifest {
    pub(crate) rows: BTreeMap<String, Row>,
    pub(crate) groups: Vec<Group>,
    pub(crate) unwritten: BTreeMap<String, String>,
}

impl Manifest {
    /// The committed manifest, typed. A row whose sinks or exceptions it cannot type fails the
    /// calling test; a row or a group of no verdict is left out, which
    /// `the_typed_reader_matches_the_raw_table` counts. T3 reports each with its reason.
    pub(crate) fn load() -> Manifest {
        fn text(table: &toml::Table, key: &str) -> Option<String> {
            table
                .get(key)
                .and_then(toml::Value::as_str)
                .map(str::to_owned)
        }
        /// A string or a list of strings, as a list; T3 rejects any other shape on the raw table.
        fn texts(table: &toml::Table, key: &str) -> Vec<String> {
            match table.get(key) {
                Some(toml::Value::String(one)) => vec![one.clone()],
                Some(toml::Value::Array(many)) => many
                    .iter()
                    .filter_map(toml::Value::as_str)
                    .map(str::to_owned)
                    .collect(),
                _ => Vec::new(),
            }
        }
        fn verdict_of(table: &toml::Table) -> Option<Verdict> {
            match table.get("verdict")?.as_str()? {
                "direct" => Some(Verdict::Direct),
                "scoped" => Some(Verdict::Scoped),
                "derived" => Some(Verdict::Derived),
                "unmappable" => Some(Verdict::Unmappable),
                _ => None,
            }
        }
        let mut rows = BTreeMap::new();
        let mut groups = Vec::new();
        let mut unwritten = BTreeMap::new();
        for (key, value) in &manifest() {
            if key == "groups" {
                let tables = value.as_array().into_iter().flatten();
                groups.extend(
                    tables
                        .filter_map(toml::Value::as_table)
                        .filter_map(|group| {
                            Some(Group {
                                patterns: texts(group, "homes"),
                                verdict: verdict_of(group)?,
                                tested_by: text(group, "tested_by"),
                                sub_tag: text(group, "sub_tag"),
                                upstream: text(group, "upstream"),
                                note: text(group, "note"),
                            })
                        }),
                );
                continue;
            }
            let Some(row) = value.as_table() else {
                panic!("{key}: a row is a table")
            };
            if key == "unwritten" {
                for (path, reason) in row {
                    let reason = reason.as_str().expect("an [unwritten] reason is a string");
                    unwritten.insert(path.clone(), reason.to_owned());
                }
                continue;
            }
            let Some(verdict) = verdict_of(row) else {
                continue;
            };
            let sinks = row
                .get("sinks")
                .and_then(toml::Value::as_array)
                .map_or_else(Vec::new, |sinks| {
                    sinks
                        .iter()
                        .map(|sink| {
                            let sink = sink.as_table().expect("a sink is an inline table");
                            Sink {
                                path: text(sink, "path").expect("a sink names its path"),
                                scope: text(sink, "scope"),
                                variant: text(sink, "variant"),
                                surface: text(sink, "surface"),
                                leaf: text(sink, "leaf"),
                                when: text(sink, "when"),
                            }
                        })
                        .collect()
                });
            let exceptions = row
                .get("exceptions")
                .and_then(toml::Value::as_array)
                .map_or_else(Vec::new, |pairs| {
                    pairs
                        .iter()
                        .map(|pair| match pair.as_array().map(Vec::as_slice) {
                            Some([preset, reason]) => (
                                preset
                                    .as_str()
                                    .expect("an exception's preset is a string")
                                    .to_owned(),
                                reason
                                    .as_str()
                                    .expect("an exception's reason is a string")
                                    .to_owned(),
                            ),
                            _ => panic!("{key}: an exception is [preset, reason]"),
                        })
                        .collect()
                });
            rows.insert(
                key.clone(),
                Row {
                    leaves: texts(row, "leaf"),
                    only_on: texts(row, "only_on"),
                    not_on: texts(row, "not_on"),
                    also: texts(row, "also"),
                    verdict,
                    sinks,
                    tested_by: text(row, "tested_by"),
                    probe: row.get("probe").cloned(),
                    sub_tag: text(row, "sub_tag"),
                    upstream: text(row, "upstream"),
                    exceptions,
                    note: text(row, "note"),
                },
            );
        }
        Manifest {
            rows,
            groups,
            unwritten,
        }
    }
}

/// Which frame field each surface's preset reads from which base-style field (§3.2;
/// `egui/src/containers/frame.rs:178-221`).
pub(crate) fn preset_reads(surface: Surface) -> &'static [(&'static str, &'static str)] {
    match surface {
        Surface::Window | Surface::WindowTitleBar => &[
            ("inner_margin", "spacing.window_margin"),
            ("corner_radius", "visuals.window_corner_radius"),
            ("shadow", "visuals.window_shadow"),
            ("fill", "visuals.window_fill"),
            ("stroke", "visuals.window_stroke"),
        ],
        Surface::Dialog | Surface::Popover | Surface::Tooltip => &[
            ("inner_margin", "spacing.menu_margin"),
            ("corner_radius", "visuals.menu_corner_radius"),
            ("shadow", "visuals.popup_shadow"),
            ("fill", "visuals.window_fill"),
            ("stroke", "visuals.window_stroke"),
        ],
        Surface::Card | Surface::GroupBox => &[
            (
                "corner_radius",
                "visuals.widgets.noninteractive.corner_radius",
            ),
            ("stroke", "visuals.widgets.noninteractive.bg_stroke"),
        ],
        Surface::Panel(_) | Surface::ToolbarAtFoot | Surface::CentralPanel => {
            &[("fill", "visuals.panel_fill")]
        }
    }
}

/// The rest of `path` below `prefix`: `""` when equal, `.x` when a field inside it.
pub(crate) fn below<'a>(prefix: &str, path: &'a str) -> Option<&'a str> {
    if path == prefix {
        Some("")
    } else {
        path.strip_prefix(prefix)
            .filter(|rest| rest.starts_with('.'))
    }
}

pub(crate) fn surface_by_key(key: &str) -> Surface {
    *Surface::all()
        .iter()
        .find(|s| s.key() == key)
        .unwrap_or_else(|| panic!("no surface {key}"))
}

/// §5's six groups, by a home's first path segment (§5.1–§5.6; the 0.8.0 spec §11 item 4), in
/// §5.7's order: the foundation holds the model's global groups, every other group its widgets.
pub(crate) const GROUPS: &[(&str, &[&str])] = &[
    (
        "Foundation (`colors`, `typography`, `rich_text`, `layout`, `focus_ring`, `icons`, `caret`, `timings`, `motion_tokens`, `marks`)",
        &[
            "colors",
            "typography",
            "rich_text",
            "layout",
            "focus_ring",
            "icons",
            "caret",
            "timings",
            "motion_tokens",
            "marks",
        ],
    ),
    (
        "Surfaces (window, dialog, popover, card, group box, tooltip, menu, menu bar)",
        &[
            "window",
            "dialog",
            "popover",
            "card",
            "group_box",
            "tooltip",
            "menu",
            "menu_bar",
        ],
    ),
    (
        "Buttons (button, link, switch, checkbox, radio, segmented control)",
        &[
            "button",
            "link",
            "switch",
            "checkbox",
            "radio",
            "segmented_control",
        ],
    ),
    (
        "Inputs (input, text area, combo box, list)",
        &["input", "text_area", "combo_box", "list"],
    ),
    (
        "Indicators (scrollbar, slider, progress bar, splitter, separator, spinner)",
        &[
            "scrollbar",
            "slider",
            "progress_bar",
            "splitter",
            "separator",
            "spinner",
        ],
    ),
    (
        "Chrome (tab, sidebar, toolbar, status bar, expander)",
        &["tab", "sidebar", "toolbar", "status_bar", "expander"],
    ),
];
/// §2's four verdicts, in §5.7's column order.
const VERDICTS: [Verdict; 4] = [
    Verdict::Direct,
    Verdict::Scoped,
    Verdict::Derived,
    Verdict::Unmappable,
];

fn verdict_name(verdict: Verdict) -> &'static str {
    match verdict {
        Verdict::Direct => "DIRECT",
        Verdict::Scoped => "SCOPED",
        Verdict::Derived => "DERIVED",
        Verdict::Unmappable => "UNMAPPABLE",
    }
}

/// The §5 group of `home` ([`GROUPS`]), by its first path segment.
pub(crate) fn group_of(home: &str) -> Option<usize> {
    let head = home.split('.').next().unwrap_or("");
    GROUPS.iter().position(|(_, heads)| heads.contains(&head))
}

/// Where a sink lives (§13.1): nothing for a base-style field, «scope» or «scope:variant» for a
/// role cell's field, \[surface\] — escaped, as rustdoc would read `[surface]` as a link — for a
/// `Frame`'s.
fn sink_location(sink: &Sink) -> String {
    match (&sink.scope, &sink.surface) {
        (Some(scope), _) => match &sink.variant {
            Some(variant) => format!("«{scope}:{variant}»"),
            None => format!("«{scope}»"),
        },
        (None, Some(surface)) => format!("\\[{surface}\\]"),
        (None, None) => String::new(),
    }
}

/// Free text from `mapping.toml` in a table cell: outside `code` spans, `[`, `]`, `<` and `>`
/// are escaped, since rustdoc would read a link or an HTML tag; `|` is escaped everywhere,
/// since a GFM table splits a row on it even inside a code span.
fn md_text(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_code = false;
    for c in s.chars() {
        match c {
            '`' => {
                in_code = !in_code;
                out.push(c);
            }
            '|' => out.push_str("\\|"),
            '[' | ']' | '<' | '>' if !in_code => {
                out.push('\\');
                out.push(c);
            }
            _ => out.push(c),
        }
    }
    out
}

/// One sink as the document spells it: its location, its path, the leaf it carries on a row of
/// two, and its `when`.
fn sink_text(sink: &Sink) -> String {
    let location = sink_location(sink);
    let mut out = if location.is_empty() {
        format!("`{}`", sink.path)
    } else {
        format!("{location} `{}`", sink.path)
    };
    if let Some(leaf) = &sink.leaf {
        let _ = write!(out, " (of `{leaf}`)");
    }
    if let Some(when) = &sink.when {
        let _ = write!(out, " (when: {})", md_text(when));
    }
    out
}

/// A row of the base-owner table: a `Style` field, or a `Frame` field no preset reads from
/// the `Style` (§3.2), keyed by its surface. `Style` rows sort first.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum FieldKey {
    Style(String),
    Frame(String, String),
}

/// Who writes one field. Owners: the base-style sinks with no `when`, and those whose `when`
/// is "stated; …" — the leaf holds the field whenever it is stated (§6.4); a DERIVED row's
/// sink beside a non-DERIVED owner is a fold into that owner's value (§6.13), so an input.
/// Inputs: every other `when` sink, a formula's other input or a fallback (§13.1). Forced:
/// `when = "never: …"`. Displaced: the scoped and frame sinks.
#[derive(Default)]
struct Field {
    /// The home, and whether its row is DERIVED.
    owners: Vec<(String, bool)>,
    inputs: Vec<String>,
    forced: Vec<String>,
    displaced: Vec<String>,
}

/// A `Frame` sink's row: the `Style` field its surface's preset reads for that frame field,
/// or the frame field itself.
fn frame_field(surface: &str, path: &str) -> FieldKey {
    preset_reads(surface_by_key(surface))
        .iter()
        .find_map(|(frame, style)| below(frame, path).map(|rest| format!("{style}{rest}")))
        .map_or_else(
            || FieldKey::Frame(surface.to_owned(), path.to_owned()),
            FieldKey::Style,
        )
}

/// `value` as an inline TOML value with every table's keys in sorted order,
/// so the render does not depend on whether the `toml` crate keeps a table's
/// source order: its `preserve_order` feature, which another workspace member
/// (`tools/os-probe`) turns on in a build of the whole workspace.
fn inline_sorted(value: &toml::Value) -> String {
    match value {
        toml::Value::Table(table) => {
            let mut keys: Vec<&String> = table.keys().collect();
            keys.sort();
            let entries: Vec<String> = keys
                .into_iter()
                .filter_map(|key| {
                    let item = table.get(key)?;
                    let bare = !key.is_empty()
                        && key
                            .chars()
                            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
                    let name = if bare {
                        key.clone()
                    } else {
                        toml::Value::String(key.clone()).to_string()
                    };
                    Some(format!("{name} = {}", inline_sorted(item)))
                })
                .collect();
            if entries.is_empty() {
                "{}".to_owned()
            } else {
                format!("{{ {} }}", entries.join(", "))
            }
        }
        toml::Value::Array(items) => format!(
            "[{}]",
            items
                .iter()
                .map(inline_sorted)
                .collect::<Vec<_>>()
                .join(", ")
        ),
        other => other.to_string(),
    }
}

pub(crate) fn render() -> String {
    let manifest = Manifest::load();

    let mut md = String::new();
    let _ = writeln!(md, "# The mapping\n");
    let _ = writeln!(
        md,
        "<!-- Generated from `mapping.toml` by `mapping_doc::render`; regenerate with `{REGENERATE}`. Do not edit. -->\n"
    );
    let _ = writeln!(
        md,
        "One row per 0.8.0 home (spec §5, §13.1), grouped by the home's first segment; the 0.7.2 leaf the row described before the 0.8.0 cut beside it, a label. A `§N` that names no document cites the connector's design specification, `docs/archive/todo_v0.6.0_egui-connector-spec.md` in the repository. A sink is a base-style field; «scope» or «scope:variant» a role cell's field; \\[surface\\] a `Frame`'s; (of `leaf`) the leaf whose value it carries, on a row of two. \"No style field\": none holds the value; the font plan, the plugin or a helper of the connector carries it, or a widget or the application reads it where it draws.\n"
    );
    let _ = writeln!(
        md,
        "The window manager draws the title bar and the frame: `ThemeContext::decoration_direction`, `window.window_icon_rule`, `window.frame_borders`, `window.tiled`, its line included, `window.inactive_content_opacity` (egui lays nothing of an application's in a title bar) and the caption buttons' looks (`WindowChrome::caption_button`, `WindowChrome::caption_icon`) are not read (an `egui::Window` is an in-app window, not the window manager's title bar; its close and collapse buttons are egui's own).\n"
    );

    // ---- §5.7 totals, recomputed from the rows ---------------------------------------
    let mut totals = vec![[0usize; 5]; GROUPS.len() + 1]; // per group + TOTAL: homes, then the four verdicts
    let mut tags: BTreeMap<&str, usize> = BTreeMap::new();
    for (home, row) in &manifest.rows {
        let v = VERDICTS
            .iter()
            .position(|x| *x == row.verdict)
            .expect("one of the four verdicts");
        // T3 fails on a home of no group, and on an unmappable row without its sub_tag.
        let Some(g) = group_of(home) else { continue };
        for t in [g, GROUPS.len()] {
            totals[t][0] += 1;
            totals[t][v + 1] += 1;
        }
        if row.verdict == Verdict::Unmappable
            && let Some(tag) = row.sub_tag.as_deref()
        {
            *tags.entry(tag).or_default() += 1;
        }
    }
    let _ = writeln!(
        md,
        "## Totals\n\n| group | homes | DIRECT | SCOPED | DERIVED | UNMAPPABLE |\n|---|---:|---:|---:|---:|---:|"
    );
    for (g, (title, _)) in GROUPS.iter().enumerate() {
        let t = totals[g];
        let _ = writeln!(
            md,
            "| {title} | {} | {} | {} | {} | {} |",
            t[0], t[1], t[2], t[3], t[4]
        );
    }
    let t = totals[GROUPS.len()];
    let _ = writeln!(
        md,
        "| **TOTAL** | **{}** | **{}** | **{}** | **{}** | **{}** |\n",
        t[0], t[1], t[2], t[3], t[4]
    );
    let tag_text: Vec<String> = tags.iter().map(|(tag, n)| format!("`{tag}` {n}")).collect();
    let _ = writeln!(md, "UNMAPPABLE sub-tags (§2): {}.\n", tag_text.join(", "));

    // ---- the rows, by §5's groups --------------------------------------------------------
    let _ = writeln!(md, "## Rows\n");
    for (g, (title, _)) in GROUPS.iter().enumerate() {
        let _ = writeln!(
            md,
            "### {title}\n\n| home | 0.7.2 leaf | verdict | sinks | note |\n|---|---|---|---|---|"
        );
        for (home, row) in manifest
            .rows
            .iter()
            .filter(|(home, _)| group_of(home) == Some(g))
        {
            let home = md_text(&format!("`{home}`"));
            let mut route: Vec<String> = row.sinks.iter().map(sink_text).collect();
            if row.tested_by.is_some() {
                route.push("no style field".to_owned());
            }
            let mut note = Vec::new();
            if !row.only_on.is_empty() {
                note.push(format!("only on `{}`", row.only_on.join("`, `")));
            }
            if !row.not_on.is_empty() {
                note.push(format!("not on `{}`", row.not_on.join("`, `")));
            }
            if !row.also.is_empty() {
                note.push(format!("also `{}`", row.also.join("`, `")));
            }
            if row.verdict == Verdict::Unmappable
                && let (Some(tag), Some(upstream)) = (&row.sub_tag, &row.upstream)
            {
                note.push(format!("`{tag}`: {}", md_text(upstream)));
            }
            if let Some(text) = &row.note {
                note.push(md_text(text));
            }
            if let Some(probe) = &row.probe {
                note.push(format!("probe `{}`", inline_sorted(probe)));
            }
            for (preset, reason) in &row.exceptions {
                note.push(format!("exception on `{preset}`: {}", md_text(reason)));
            }
            let leaves = if row.leaves.is_empty() {
                "— (a home of the 0.8.0 model alone)".to_owned()
            } else {
                format!("`{}`", row.leaves.join("`, `"))
            };
            let _ = writeln!(
                md,
                "| {home} | {leaves} | {} | {} | {} |",
                verdict_name(row.verdict),
                route.join("; "),
                note.join("; ")
            );
        }
        let _ = writeln!(md);
    }

    // ---- the homes no row holds -----------------------------------------------------------
    let _ = writeln!(
        md,
        "## Homes in groups\n\nEvery other home a bundled preset states, by what becomes of it: no field of egui's `Style` or of a `Frame` takes it. `*` stands for any text; of two patterns that name one home the first holds it.\n\n| homes | verdict | what draws it, or why nothing does |\n|---|---|---|"
    );
    for group in &manifest.groups {
        let homes: Vec<String> = group.patterns.iter().map(|p| format!("`{p}`")).collect();
        let why: Vec<String> = group
            .sub_tag
            .iter()
            .zip(&group.upstream)
            .map(|(tag, upstream)| format!("`{tag}`: {}", md_text(upstream)))
            .chain(group.note.as_deref().map(md_text))
            .collect();
        let _ = writeln!(
            md,
            "| {} | {} | {} |",
            md_text(&homes.join(", ")),
            verdict_name(group.verdict),
            why.join("; ")
        );
    }
    let _ = writeln!(md);

    // ---- §5.9: base owners and what displaces them, from the sink locations ----------------
    let mut fields: BTreeMap<FieldKey, Field> = BTreeMap::new();
    for (home, row) in &manifest.rows {
        let home = md_text(&format!("`{home}`"));
        for sink in &row.sinks {
            match (&sink.scope, &sink.surface) {
                (None, None) => {
                    let field = fields
                        .entry(FieldKey::Style(sink.path.clone()))
                        .or_default();
                    let derived = row.verdict == Verdict::Derived;
                    match sink.when.as_deref() {
                        None => field.owners.push((home.clone(), derived)),
                        Some(when) if when.starts_with("stated; ") => {
                            field.owners.push((home.clone(), derived));
                        }
                        Some(when) => match when.strip_prefix("never: ") {
                            Some(why) => field
                                .forced
                                .push(format!("{home} forces it: {}", md_text(why))),
                            None => field.inputs.push(home.clone()),
                        },
                    }
                }
                (_, surface) => {
                    let key = match surface {
                        Some(surface) if sink.scope.is_none() => frame_field(surface, &sink.path),
                        _ => FieldKey::Style(sink.path.clone()),
                    };
                    fields
                        .entry(key)
                        .or_default()
                        .displaced
                        .push(format!("{home} {}", sink_location(sink)));
                }
            }
        }
    }
    let _ = writeln!(
        md,
        "## Base owners (§5.9)\n\nThe home that wins an egui field globally; the homes that only feed its formula (a fold, a composite, a fallback), or force it to a constant; and the homes that displace it inside a role scope or a `Surface` frame. A frame's field is listed under the `Style` field its egui preset reads (`egui/src/containers/frame.rs:178-221`), or by itself where the preset reads none.\n\n| egui field | base owner | formula inputs and forced constants | displaced to a scope or a surface |\n|---|---|---|---|"
    );
    for field in fields.values_mut() {
        if field.owners.iter().any(|(_, derived)| !derived) {
            let (owners, folds): (Vec<_>, Vec<_>) =
                field.owners.drain(..).partition(|(_, derived)| !derived);
            field.owners = owners;
            field.inputs.extend(folds.into_iter().map(|(leaf, _)| leaf));
            field.inputs.sort_unstable();
        }
    }
    for (key, field) in &fields {
        let (name, unowned) = match key {
            FieldKey::Style(path) => (format!("`{path}`"), "— (egui's own value stands)"),
            FieldKey::Frame(surface, path) => (
                format!("\\[{surface}\\] `{path}`"),
                "— (the `Frame` preset's own value)",
            ),
        };
        let owner = if !field.owners.is_empty() {
            let owners: Vec<&str> = field.owners.iter().map(|(leaf, _)| leaf.as_str()).collect();
            owners.join(", ")
        } else if !field.forced.is_empty() {
            "— (a constant this crate writes)".to_owned()
        } else if !field.inputs.is_empty() {
            "— (a formula's result)".to_owned()
        } else {
            unowned.to_owned()
        };
        let mut formula = field.inputs.clone();
        formula.extend(field.forced.iter().cloned());
        let _ = writeln!(
            md,
            "| {name} | {owner} | {} | {} |",
            formula.join(", "),
            field.displaced.join(", ")
        );
    }
    let _ = writeln!(
        md,
        "\n## Left to egui (`[unwritten]`)\n\n| egui field | why egui's own value stands |\n|---|---|"
    );
    for (field, why) in &manifest.unwritten {
        let _ = writeln!(md, "| `{field}` | {} |", md_text(why));
    }
    md
}

#[test]
fn mapping_md_is_current() {
    let want = render();
    assert!(
        CURRENT == want,
        "src/mapping.md differs from the render of mapping.toml; run `{REGENERATE}`"
    );
}

/// The table names no clause of the connector's tests (`T18(a)`, `mapping.toml`'s `tested_by`),
/// which a reader of the crate's documentation cannot look up; a row without sinks says so.
#[test]
fn mapping_md_names_no_test_clause() {
    let md = render();
    let clause = |word: &str| {
        let digits = word.strip_prefix('T').unwrap_or_default();
        digits.starts_with(|c: char| c.is_ascii_digit())
    };
    let named: Vec<&str> = md
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| clause(word))
        .collect();
    assert!(named.is_empty(), "{named:?}");
    let tested = Manifest::load().rows;
    let tested = tested.values().filter(|row| row.tested_by.is_some());
    assert_eq!(md.matches("| no style field |").count(), tested.count());
}

#[test]
#[ignore = "rewrites src/mapping.md; run on purpose"]
fn regenerate_mapping_md() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/src/mapping.md");
    std::fs::write(path, render()).expect("write src/mapping.md");
}
