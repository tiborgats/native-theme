//! §13 T3 (converse coverage), §5.7's totals and the typed reader of `mapping.toml`.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "a test fails by panicking"
)]

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use native_theme::theme::{ColorMode, Theme};

use crate::install_tests::{pass, resolved};
use crate::mapping_doc::{
    GROUPS, Manifest, Row, Sink, Verdict, below, group_of, manifest, preset_reads, surface_by_key,
};
use crate::style_diff::{Change, Location, all_frames, all_styles, atlas_diff, self_equal};
use crate::{LayoutTheme, Note, ThemeAtlas};
use crate::{ResolvedTheme, Role, RoleVariant, Surface};

/// `tested_by` names a clause §13's table defines: a test `T1` to `T18`, T1b, T10's T10b and
/// T10c, or one of the lettered clauses a test states — T4 (a)–(c), T6 (a)–(e), T8 (a)–(c),
/// T11 (a)–(d), T13 (a)–(d), T14 (a)–(d), T15 (a)–(c) and T18 (a)–(h).
fn is_clause(s: &str) -> bool {
    const LETTERED: [(&str, &str); 8] = [
        ("T4", "abc"),
        ("T6", "abcde"),
        ("T8", "abc"),
        ("T11", "abcd"),
        ("T13", "abcd"),
        ("T14", "abcd"),
        ("T15", "abc"),
        ("T18", "abcdefgh"),
    ];
    let mut clauses: BTreeSet<String> = (1..=18).map(|n| format!("T{n}")).collect();
    clauses.extend(["T1b", "T10b", "T10c"].map(str::to_owned));
    for (test, letters) in LETTERED {
        clauses.extend(letters.chars().map(|c| format!("{test}({c})")));
    }
    clauses.contains(s)
}

#[test]
fn is_clause_accepts_only_the_clauses_section_13_defines() {
    for s in [
        "T1", "T1b", "T10b", "T10c", "T14(b)", "T6(d)", "T18(h)", "T18",
    ] {
        assert!(is_clause(s), "{s}");
    }
    for s in [
        "T3(z)", "T13(q)", "T2(a)", "T19", "T0", "T5b", "T18(i)", "t6(d)", "T6(d) ",
    ] {
        assert!(!is_clause(s), "{s}");
    }
}

fn rows(manifest: &toml::Table) -> impl Iterator<Item = (&String, &toml::Table)> {
    manifest
        .iter()
        .filter(|(key, _)| key.as_str() != "unwritten")
        .filter_map(|(key, row)| row.as_table().map(|row| (key, row)))
}

/// §13 T3, by home (the 0.8.0 spec §11 item 4): every home of [`HOMES`] and [`MODEL_ONLY`] has
/// exactly one row,
/// every row is one of them, each lies in one of §5's groups, and each row has the schema's
/// shape (§13.1).
#[test]
fn every_home_has_exactly_one_row_and_every_row_is_well_formed()
-> Result<(), Box<dyn std::error::Error>> {
    let manifest = manifest();
    let homes: BTreeSet<&str> = HOMES.iter().chain(MODEL_ONLY).copied().collect();
    assert_eq!(
        HOMES.len(),
        652,
        "the homes the rows held when they were re-keyed"
    );
    assert_eq!(MODEL_ONLY.len(), 26, "the homes of the 0.8.0 model alone");
    assert_eq!(homes.len(), 678, "HOMES and MODEL_ONLY name each home once");

    let mut problems: Vec<String> = Vec::new();
    // A TOML table holds a key once, so presence is "exactly once".
    let keys: BTreeSet<&str> = manifest
        .keys()
        .map(String::as_str)
        .filter(|k| *k != "unwritten")
        .collect();
    for home in &homes {
        if !keys.contains(home) {
            problems.push(format!("home with no row: {home}"));
        }
    }
    for key in &keys {
        if !homes.contains(*key) {
            problems.push(format!("row that is no home of HOMES or MODEL_ONLY: {key}"));
        }
        if group_of(key).is_none() {
            problems.push(format!("{key}: a home of no §5 group"));
        }
        if manifest.get(*key).and_then(toml::Value::as_table).is_none() {
            problems.push(format!("{key}: a row is a table"));
        }
    }

    let role_keys: BTreeSet<&str> = Role::all().iter().map(|r| r.key()).collect();
    let surface_keys: BTreeSet<&str> = Surface::all().iter().map(|s| s.key()).collect();
    let variant_keys: BTreeSet<&str> = [
        RoleVariant::Selected,
        RoleVariant::Disabled,
        RoleVariant::SelectedDisabled,
    ]
    .iter()
    .map(|v| v.key())
    .collect();
    let presets: BTreeSet<&str> = native_theme::next::Preset::ALL
        .iter()
        .map(|p| p.as_str())
        .collect();
    let sub_tags = [
        "egui-limited",
        "widgets-crate",
        "source-void",
        "source-side gap",
    ];
    let verdicts = ["direct", "scoped", "derived", "unmappable"];
    let sink_keys = ["path", "scope", "variant", "surface", "leaf", "when"];
    let row_keys = [
        "leaf",
        "only_on",
        "not_on",
        "verdict",
        "sinks",
        "tested_by",
        "probe",
        "exceptions",
        "sub_tag",
        "upstream",
        "note",
    ];

    let mut declared_paths: BTreeSet<String> = BTreeSet::new();
    for (home, row) in rows(&manifest) {
        let Some(verdict) = row.get("verdict").and_then(toml::Value::as_str) else {
            problems.push(format!("{home}: no verdict"));
            continue;
        };
        if !verdicts.contains(&verdict) {
            problems.push(format!("{home}: verdict {verdict:?}"));
        }
        // The 0.7.2 label: one field, or a list of two or more distinct ones; absent on a home of
        // the 0.8.0 model alone (`MODEL_ONLY`), whose note says so.
        let model_only = MODEL_ONLY.contains(&home.as_str());
        if model_only != !row.contains_key("leaf") {
            problems.push(format!(
                "{home}: a row has no leaf exactly where its home is of MODEL_ONLY"
            ));
        }
        if model_only
            && !row
                .get("note")
                .and_then(toml::Value::as_str)
                .is_some_and(|n| n.starts_with("a home of the 0.8.0 model alone: "))
        {
            problems.push(format!(
                "{home}: its note says why no 0.7.2 field is at the home"
            ));
        }
        let leaves: Vec<&str> = match row.get("leaf") {
            Some(toml::Value::String(one)) => vec![one.as_str()],
            Some(toml::Value::Array(many)) => {
                let strings: Vec<&str> = many.iter().filter_map(toml::Value::as_str).collect();
                let distinct: BTreeSet<&str> = strings.iter().copied().collect();
                if strings.len() >= 2 && strings.len() == many.len() && distinct.len() == many.len()
                {
                    strings
                } else {
                    Vec::new()
                }
            }
            _ => Vec::new(),
        };
        if !model_only && (leaves.is_empty() || leaves.iter().any(|l| l.trim().is_empty())) {
            problems.push(format!(
                "{home}: leaf is a 0.7.2 field, or a list of two or more distinct ones"
            ));
        }
        if row.contains_key("only_on") && row.contains_key("not_on") {
            problems.push(format!("{home}: only_on beside not_on"));
        }
        for key in ["only_on", "not_on"] {
            let Some(list) = row.get(key) else { continue };
            match list.as_array().filter(|l| !l.is_empty()) {
                Some(list) => {
                    for preset in list {
                        if !preset.as_str().is_some_and(|p| presets.contains(p)) {
                            problems.push(format!("{home}: {key} names no preset: {preset}"));
                        }
                    }
                }
                None => problems.push(format!("{home}: {key} is a non-empty list of presets")),
            }
        }
        for key in row.keys() {
            if !row_keys.contains(&key.as_str()) {
                problems.push(format!("{home}: row key {key}"));
            }
        }
        let has = |key: &str| row.contains_key(key);
        if has("note")
            && !row
                .get("note")
                .and_then(toml::Value::as_str)
                .is_some_and(|n| !n.trim().is_empty())
        {
            problems.push(format!("{home}: a note is a non-empty string"));
        }
        if verdict == "unmappable" {
            match row.get("sub_tag").and_then(toml::Value::as_str) {
                Some(tag) if sub_tags.contains(&tag) => {}
                other => problems.push(format!("{home}: sub_tag {other:?}")),
            }
            if !row
                .get("upstream")
                .and_then(toml::Value::as_str)
                .is_some_and(|u| !u.trim().is_empty())
            {
                problems.push(format!(
                    "{home}: an unmappable row names its upstream change"
                ));
            }
            for key in ["sinks", "tested_by", "exceptions", "probe"] {
                if has(key) {
                    problems.push(format!("{home}: {key} on an unmappable row"));
                }
            }
            continue;
        }
        for key in ["sub_tag", "upstream"] {
            if has(key) {
                problems.push(format!("{home}: {key} on a {verdict} row"));
            }
        }
        if has("sinks") == has("tested_by") {
            problems.push(format!("{home}: exactly one of sinks and tested_by"));
        }
        if let Some(t) = row.get("tested_by") {
            match t.as_str() {
                Some(t) if is_clause(t) => {}
                other => problems.push(format!("{home}: tested_by {other:?} names no clause")),
            }
        }
        if let Some(sinks) = row.get("sinks") {
            let Some(sinks) = sinks.as_array() else {
                problems.push(format!("{home}: sinks is an array"));
                continue;
            };
            if sinks.is_empty() {
                problems.push(format!("{home}: no sink"));
            }
            for sink in sinks {
                let Some(sink) = sink.as_table() else {
                    problems.push(format!("{home}: a sink is an inline table"));
                    continue;
                };
                match sink.get("path").and_then(toml::Value::as_str) {
                    Some(path) if !path.is_empty() => {
                        declared_paths.insert(path.to_owned());
                    }
                    _ => problems.push(format!("{home}: a sink names its path")),
                }
                for key in sink.keys() {
                    if !sink_keys.contains(&key.as_str()) {
                        problems.push(format!("{home}: sink key {key}"));
                    }
                }
                let scope = sink.get("scope").and_then(toml::Value::as_str);
                if let Some(scope) = scope {
                    if !role_keys.contains(scope) {
                        problems.push(format!("{home}: scope {scope:?} is no Role::key()"));
                    }
                    if sink.contains_key("surface") {
                        problems.push(format!("{home}: scope beside surface"));
                    }
                }
                if let Some(variant) = sink.get("variant").and_then(toml::Value::as_str) {
                    if scope.is_none() {
                        problems.push(format!("{home}: variant without scope"));
                    }
                    if !variant_keys.contains(variant) {
                        problems.push(format!("{home}: variant {variant:?}"));
                    }
                }
                if let Some(surface) = sink.get("surface").and_then(toml::Value::as_str)
                    && !surface_keys.contains(surface)
                {
                    problems.push(format!("{home}: surface {surface:?} is no Surface::key()"));
                }
                match (leaves.len() > 1, sink.get("leaf").map(toml::Value::as_str)) {
                    (true, Some(Some(leaf))) if leaves.contains(&leaf) => {}
                    (false, None) => {}
                    _ => problems.push(format!(
                        "{home}: a sink names one of its row's leaves, exactly on a row of two"
                    )),
                }
                if sink.contains_key("when")
                    && !sink
                        .get("when")
                        .and_then(toml::Value::as_str)
                        .is_some_and(|w| !w.trim().is_empty())
                {
                    problems.push(format!("{home}: when is a sentence"));
                }
            }
        }
        if let Some(exceptions) = row.get("exceptions") {
            let Some(exceptions) = exceptions.as_array() else {
                problems.push(format!("{home}: exceptions is an array"));
                continue;
            };
            for pair in exceptions {
                let pair = pair.as_array().map(|p| (p.first(), p.get(1), p.len()));
                match pair {
                    Some((Some(preset), Some(reason), 2)) => {
                        let preset = preset.as_str().unwrap_or("");
                        if !presets.contains(preset) {
                            problems.push(format!("{home}: exception names no preset: {preset:?}"));
                        }
                        if !reason.as_str().is_some_and(|r| !r.trim().is_empty()) {
                            problems.push(format!("{home}: an exception gives its reason"));
                        }
                    }
                    _ => problems.push(format!("{home}: an exception is [preset, reason]")),
                }
            }
        }
    }

    match manifest.get("unwritten").and_then(toml::Value::as_table) {
        Some(unwritten) => {
            for (path, reason) in unwritten {
                if !reason.as_str().is_some_and(|r| !r.trim().is_empty()) {
                    problems.push(format!("[unwritten] {path}: a reason"));
                }
                if declared_paths.contains(path) {
                    problems.push(format!("[unwritten] {path}: also a declared sink"));
                }
            }
        }
        None => problems.push("no [unwritten] table".to_owned()),
    }

    assert!(problems.is_empty(), "{}", problems.join("\n"));
    Ok(())
}

/// §5.7: the verdicts per group of homes (`mapping_doc::GROUPS`, by the home's first segment),
/// as the rows held them when they were re-keyed from the 0.7.2 leaves to the 0.8.0 homes, with
/// the 26 SCOPED rows of [`MODEL_ONLY`] (Buttons 11, Inputs 2, Indicators 1, Chrome 12), the
/// radio's fill and dot, which the 0.8.0 build reads not, UNMAPPABLE (Buttons, widgets-crate),
/// and the sub-tags (16 source-side gap, 44 widgets-crate, 62 egui-limited, 2 source-void). Read
/// through the typed reader.
#[test]
fn verdict_totals_match_the_specification() {
    let column = |v: Verdict| match v {
        Verdict::Direct => 0,
        Verdict::Scoped => 1,
        Verdict::Derived => 2,
        Verdict::Unmappable => 3,
    };
    let manifest = Manifest::load();
    let mut counts: BTreeMap<Option<usize>, [usize; 4]> = BTreeMap::new();
    let mut tags: BTreeMap<&str, usize> = BTreeMap::new();
    for (home, row) in &manifest.rows {
        let group = counts.entry(group_of(home)).or_insert([0; 4]);
        if let Some(n) = group.get_mut(column(row.verdict)) {
            *n += 1;
        }
        if let Some(tag) = &row.sub_tag {
            *tags.entry(tag.as_str()).or_default() += 1;
        }
    }
    // [direct, scoped, derived, unmappable] per group, in `GROUPS`' order: foundation,
    // surfaces, buttons, inputs, indicators, chrome.
    let expected = [
        [19, 3, 43, 10],
        [8, 62, 38, 17],
        [19, 73, 44, 49],
        [4, 51, 43, 14],
        [9, 19, 18, 15],
        [0, 71, 30, 19],
    ];
    assert_eq!(expected.len(), GROUPS.len());
    for ((title, _), (group, want)) in GROUPS.iter().zip(expected.iter().enumerate()) {
        assert_eq!(
            counts.get(&Some(group)),
            Some(want),
            "{title}: [direct, scoped, derived, unmappable]"
        );
    }
    assert!(!counts.contains_key(&None), "a home outside the six groups");
    assert_eq!(tags.get("source-side gap").copied(), Some(16));
    assert_eq!(tags.get("widgets-crate").copied(), Some(44));
    assert_eq!(tags.get("egui-limited").copied(), Some(62));
    assert_eq!(
        tags.get("source-void").copied(),
        Some(2),
        "two rows are source-void: layout.border_opacity, already folded into every border \
         colour, and typography.font_whole_pixels, which the model applies to every font size"
    );
}

/// The typed reader carries every key of every row, as the raw table T3 validated states
/// it. The destructurings name every field, so a field added to `Row` or `Sink` without a
/// check fails to compile here.
#[test]
fn the_typed_reader_matches_the_raw_table() {
    let raw = manifest();
    let typed = Manifest::load();
    assert_eq!(
        typed.rows.len() + 1,
        raw.len(),
        "every key but [unwritten] is a row"
    );
    for (
        home,
        Row {
            leaves,
            only_on,
            not_on,
            verdict,
            sinks,
            tested_by,
            probe,
            sub_tag,
            upstream,
            exceptions,
            note,
        },
    ) in &typed.rows
    {
        let row = raw
            .get(home)
            .and_then(toml::Value::as_table)
            .expect("a raw row");
        let text = |key: &str| row.get(key).and_then(toml::Value::as_str);
        let spelled = match verdict {
            Verdict::Direct => "direct",
            Verdict::Scoped => "scoped",
            Verdict::Derived => "derived",
            Verdict::Unmappable => "unmappable",
        };
        let texts = |key: &str| -> Vec<&str> {
            match row.get(key) {
                Some(toml::Value::String(one)) => vec![one.as_str()],
                Some(toml::Value::Array(many)) => {
                    many.iter().filter_map(toml::Value::as_str).collect()
                }
                _ => Vec::new(),
            }
        };
        assert_eq!(texts("leaf"), *leaves, "{home}");
        assert_eq!(texts("only_on"), *only_on, "{home}");
        assert_eq!(texts("not_on"), *not_on, "{home}");
        assert_eq!(text("verdict"), Some(spelled), "{home}");
        assert_eq!(text("tested_by"), tested_by.as_deref(), "{home}");
        assert_eq!(text("sub_tag"), sub_tag.as_deref(), "{home}");
        assert_eq!(text("upstream"), upstream.as_deref(), "{home}");
        assert_eq!(text("note"), note.as_deref(), "{home}");
        assert_eq!(row.get("probe"), probe.as_ref(), "{home}");
        let raw_exceptions = row
            .get("exceptions")
            .and_then(toml::Value::as_array)
            .map(Vec::len)
            .unwrap_or_default();
        assert_eq!(raw_exceptions, exceptions.len(), "{home}");
        let raw_sinks = row
            .get("sinks")
            .and_then(toml::Value::as_array)
            .map_or(&[][..], Vec::as_slice);
        assert_eq!(raw_sinks.len(), sinks.len(), "{home}");
        for (
            raw_sink,
            Sink {
                path,
                scope,
                variant,
                surface,
                leaf,
                when,
            },
        ) in raw_sinks.iter().zip(sinks)
        {
            let field = |key: &str| raw_sink.get(key).and_then(toml::Value::as_str);
            assert_eq!(
                (
                    field("path"),
                    field("scope"),
                    field("variant"),
                    field("surface"),
                    field("leaf"),
                    field("when")
                ),
                (
                    Some(path.as_str()),
                    scope.as_deref(),
                    variant.as_deref(),
                    surface.as_deref(),
                    leaf.as_deref(),
                    when.as_deref()
                ),
                "{home}"
            );
        }
    }
    let unwritten = raw
        .get("unwritten")
        .and_then(toml::Value::as_table)
        .expect("an [unwritten] table");
    assert_eq!(unwritten.len(), typed.unwritten.len());
}

/// T4 (a)'s six values.
const HOSTILE: [f32; 6] = [
    f32::NAN,
    f32::INFINITY,
    f32::NEG_INFINITY,
    -0.0,
    1e30,
    -1e30,
];

/// Mutated leaf by leaf: the two presets that state the most optional leaves — kde-breeze's
/// paddings and sizes, adwaita's checkbox padding (§6.11).
const PER_LEAF: [&str; 2] = ["kde-breeze", "adwaita"];

/// Mutated all at once, and walked through `dnd_drop_zone`.
const PLATFORM: [&str; 5] = [
    "kde-breeze",
    "adwaita",
    "macos-monterey",
    "macos-tahoe",
    "windows-11",
];

const MODES: [ColorMode; 2] = [ColorMode::Light, ColorMode::Dark];

fn as_table(t: &ResolvedTheme) -> toml::Table {
    toml::from_str(&toml::to_string(t).expect("serialises")).expect("parses back")
}

fn collect_floats(v: &toml::Value, path: &str, out: &mut Vec<String>) {
    match v {
        toml::Value::Table(t) => {
            for (k, v) in t {
                let p = if path.is_empty() {
                    k.clone()
                } else {
                    format!("{path}.{k}")
                };
                collect_floats(v, &p, out);
            }
        }
        toml::Value::Float(_) => out.push(path.to_owned()),
        _ => {}
    }
}

/// Every `f32` leaf of `t`, as a TOML path. A colour is a string
/// (`native-theme/src/color.rs:306-310`) and a weight an integer, so only the theme's `f32`s
/// are floats; an `Option<f32>` that is `None` is absent.
fn float_leaves(t: &ResolvedTheme) -> Vec<String> {
    let mut out = Vec::new();
    collect_floats(&toml::Value::Table(as_table(t)), "", &mut out);
    out
}

/// The `mapping.toml` leaf of a TOML path: the walk stops at `defined_size` (§13.1).
fn leaf_of(toml_path: &str) -> &str {
    toml_path
        .strip_suffix(".Pt")
        .or_else(|| toml_path.strip_suffix(".Px"))
        .unwrap_or(toml_path)
}

fn set_floats(v: &mut toml::Value, path: &str, only: Option<&str>, to: f64) {
    match v {
        toml::Value::Table(t) => {
            for (k, v) in t.iter_mut() {
                let p = if path.is_empty() {
                    k.clone()
                } else {
                    format!("{path}.{k}")
                };
                set_floats(v, &p, only, to);
            }
        }
        toml::Value::Float(f) if only.is_none_or(|o| o == path) => *f = to,
        _ => {}
    }
}

/// `t` with every unstated `Option<f32>` leaf — a `null` that deserialises from a number: the
/// padding sides and rationale §3.23's optional sizes — stated as `0.0`, so that the all-at-once
/// legs write their hostile `Some` into every one, including those no platform preset states.
fn with_every_option_stated(t: &ResolvedTheme) -> ResolvedTheme {
    fn nulls(pointer: &str, v: &serde_json::Value, out: &mut Vec<String>) {
        match v {
            serde_json::Value::Object(o) => {
                for (k, v) in o {
                    nulls(&format!("{pointer}/{k}"), v, out);
                }
            }
            serde_json::Value::Null => out.push(pointer.to_owned()),
            _ => {}
        }
    }
    let mut json = serde_json::to_value(t).expect("ResolvedTheme serialises");
    let mut pointers = Vec::new();
    nulls("", &json, &mut pointers);
    for p in pointers {
        let mut trial = json.clone();
        *trial.pointer_mut(&p).expect("the walk found it") = serde_json::json!(0.0);
        if serde_json::from_value::<ResolvedTheme>(trial.clone()).is_ok() {
            json = trial;
        }
    }
    serde_json::from_value(json).expect("a ResolvedTheme with every option stated")
}

/// Every padding side of every widget border is an `f32` leaf of the stated theme, and some were
/// unstated before (T4 (a)'s "every `Some`" reaches them only this way).
#[test]
fn every_option_stated_states_every_padding_side() {
    let mut newly = BTreeSet::new();
    for preset in PLATFORM {
        for mode in MODES {
            let t = resolved(preset, mode);
            let before: BTreeSet<String> = float_leaves(&t).into_iter().collect();
            let after: BTreeSet<String> = float_leaves(&with_every_option_stated(&t))
                .into_iter()
                .collect();
            assert!(before.is_subset(&after), "{preset} {mode:?}");
            let json = serde_json::to_value(&t).expect("ResolvedTheme serialises");
            let widgets = json.as_object().expect("an object");
            for (widget, v) in widgets {
                if v.pointer("/border/padding").is_some() {
                    for side in ["top", "right", "bottom", "left"] {
                        let leaf = format!("{widget}.border.padding.{side}");
                        assert!(after.contains(&leaf), "{preset} {mode:?} {leaf}");
                        if !before.contains(&leaf) {
                            newly.insert(leaf);
                        }
                    }
                }
            }
        }
    }
    assert!(
        !newly.is_empty(),
        "no platform preset leaves a padding side unstated"
    );
}

/// `t` with the float at `only` set to `v`, or every float when `only` is `None`.
fn with_hostile(t: &ResolvedTheme, only: Option<&str>, v: f32) -> ResolvedTheme {
    let mut root = toml::Value::Table(as_table(t));
    set_floats(&mut root, "", only, f64::from(v));
    root.try_into()
        .expect("a ResolvedTheme with hostile floats")
}

fn build(t: &ResolvedTheme) -> ThemeAtlas {
    ThemeAtlas::builder("t4", t, t).build()
}

/// The `tested_by` leaves `Builder::build` itself reads and sanitises (§7.2 does not exempt a
/// `tested_by` row): the focus ring's width and offset, which `build_focus_ring` reports when
/// non-finite (§6.18), and the menu bar's title padding, which the menu cell reports for
/// `menu_bar_modifier` (E3). `focus_ring_color` is a colour, not an `f32` leaf.
const BUILD_READ_TESTED_BY: &[&str] = &[
    "defaults.focus_ring_width",
    "defaults.focus_ring_offset",
    "menu.bar_padding_horizontal",
    "menu.bar_padding_vertical",
];

/// What §7.2's emission rule predicts for one leaf set to `v`: `ValueSanitised` and
/// `ValueSaturated` only — the two kinds a hostile float causes.
fn predicted(m: &Manifest, leaf: &str, v: f32) -> Vec<Note> {
    let row = m
        .rows
        .get(leaf)
        .unwrap_or_else(|| panic!("no mapping row for {leaf}"));
    let path: &'static str = leaf.to_owned().leak();
    let read_by_build = !row.sinks.is_empty() || BUILD_READ_TESTED_BY.contains(&leaf);
    let unread = row.verdict == Verdict::Unmappable || !read_by_build;
    let text_size = row
        .sinks
        .iter()
        .any(|s| s.path.starts_with("text_styles[") || s.path.starts_with("override_font_id"));
    let i8_sink = row.sinks.iter().any(|s| {
        s.path.contains("inner_margin.")
            || s.path.starts_with("spacing.window_margin.")
            || s.path.starts_with("spacing.menu_margin.")
    });
    let mut out = Vec::new();
    if !unread {
        // §8.5: a text size that is not a positive normal `f32`; §6: any other non-finite leaf.
        let sanitised = if text_size {
            !(v.is_normal() && v > 0.0)
        } else {
            !v.is_finite()
        };
        if sanitised {
            out.push(Note::ValueSanitised { path });
        }
        if v.is_finite() && i8_sink && crate::style::saturates_i8(v) {
            out.push(Note::ValueSaturated { path });
        }
    }
    out
}

fn dedup(notes: &[Note]) -> Vec<&Note> {
    let mut out: Vec<&Note> = Vec::new();
    for n in notes {
        if !out.contains(&n) {
            out.push(n);
        }
    }
    out
}

/// `got` equals the unmutated atlas's notes (`baseline`) plus `predicted`, as sets, over every
/// note kind: a kind a hostile float does not cause — `TransparentFill` (windows-11's
/// `#f9f9f900` checkbox, `native-theme/src/presets/windows-11.toml:210`), the font notes — must
/// be exactly the baseline's.
fn assert_same_notes(got: &[Note], baseline: &[Note], predicted: Vec<Note>, ctx: &str) {
    let mut want = baseline.to_vec();
    want.extend(predicted);
    let (got, want) = (dedup(got), dedup(&want));
    for n in &got {
        assert!(want.contains(n), "{ctx}: unexpected {n:?}");
    }
    for n in &want {
        assert!(got.contains(n), "{ctx}: missing {n:?}");
    }
}

/// Every produced `Style` and `Frame` equals itself: a `NaN` in a scalar field makes a value
/// unequal to itself, and one in a `Vec2` panics inside `Style`'s derived `PartialEq`
/// (`egui/src/style.rs:241`) through `Vec2::eq`'s debug assert (`emath/src/vec2.rs:349-359`) —
/// either way the test fails, the panic naming the vectors rather than the location.
fn assert_nan_free(atlas: &ThemeAtlas, ctx: &str) {
    for (loc, s) in all_styles(atlas) {
        assert!(self_equal(&*s), "{ctx}: {loc:?} is not equal to itself");
    }
    for (loc, fr) in all_frames(atlas) {
        assert!(self_equal(&fr), "{ctx}: {loc:?} is not equal to itself");
    }
}

/// T4 (a): hostile values in every `f32` leaf — one at a time for `NaN` and `+∞`, all at once
/// for the six — build, produce `NaN`-free styles and emit exactly the predicted notes.
#[test]
fn t4a_hostile_leaves_build_nan_free_and_report_exactly_the_predicted_notes() {
    let m = Manifest::load().by_leaf();
    for preset in PER_LEAF {
        for mode in MODES {
            let t = resolved(preset, mode);
            let baseline = build(&t);
            for toml_path in float_leaves(&t) {
                let leaf = leaf_of(&toml_path);
                for v in [f32::NAN, f32::INFINITY] {
                    let ctx = format!("{preset} {mode:?} {leaf} = {v}");
                    let atlas = build(&with_hostile(&t, Some(&toml_path), v));
                    assert_nan_free(&atlas, &ctx);
                    assert_same_notes(
                        atlas.notes(),
                        baseline.notes(),
                        predicted(&m, leaf, v),
                        &ctx,
                    );
                }
            }
        }
    }
    for preset in PLATFORM {
        for mode in MODES {
            let t = with_every_option_stated(&resolved(preset, mode));
            let baseline = build(&t);
            for v in HOSTILE {
                let ctx = format!("{preset} {mode:?} every leaf = {v}");
                let atlas = build(&with_hostile(&t, None, v));
                assert_nan_free(&atlas, &ctx);
                let want: Vec<Note> = float_leaves(&t)
                    .iter()
                    .flat_map(|p| predicted(&m, leaf_of(p), v))
                    .collect();
                assert_same_notes(atlas.notes(), baseline.notes(), want, &ctx);
            }
        }
    }
}

/// T4 (b): every `Visuals` the all-at-once atlases produce goes through `Ui::dnd_drop_zone`
/// while a payload of another type is being dragged — the only path to `Visuals::disable`
/// (`egui/src/ui.rs:2726-2727`) and `Color32::gamma_multiply`'s
/// `debug_assert!(0.0 <= factor && factor.is_finite())` (`ecolor/src/color32.rs:270-273`).
/// `Ui::disable` never reaches it (§7.4).
#[test]
fn t4b_every_hostile_visuals_survives_egui_s_own_disable_assert() {
    let mut styles: Vec<(Location, Arc<egui::Style>)> = Vec::new();
    for preset in PLATFORM {
        for mode in MODES {
            let t = with_every_option_stated(&resolved(preset, mode));
            for v in HOSTILE {
                styles.extend(all_styles(&build(&with_hostile(&t, None, v))));
            }
        }
    }
    let ctx = egui::Context::default();
    let _ = pass(&ctx, egui::RawInput::default(), |ui| {
        // `DragAndDrop` is registered with every `Context` (`egui/src/context.rs:751`);
        // a `u8` payload is not the `String` the zone accepts, so it disables its colours.
        egui::DragAndDrop::set_payload(ui.ctx(), 1_u8);
        for (loc, s) in &styles {
            // The label's text sizes stay egui's: a finite size such as `1e30` outgrows the font
            // atlas, the stated residual of §8.5 and §14 item 44, which is not this test's.
            let mut style = (**s).clone();
            style.text_styles = egui::Style::default().text_styles;
            style.override_font_id = None;
            ui.scope_builder(egui::UiBuilder::new().style(style), |ui| {
                let _ = ui.dnd_drop_zone::<String, _>(egui::Frame::NONE, |ui| {
                    ui.label(format!("{loc:?}"));
                });
            });
        }
    });
}

/// The preset pairs T2 splices between, in both modes: the five platform presets pairwise,
/// and two community pairs.
const PAIRS: [(&str, &str); 12] = [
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
    ("material-3", "catppuccin-mocha"),
    ("dracula", "solarized"),
];

/// What `menu_style` sets in the `Role::Menu` cells before the role's writes
/// (`egui/src/containers/menu.rs:22-29`, §3.4).
const MENU_STYLE_PATHS: [&str; 6] = [
    "spacing.button_padding",
    "visuals.widgets.active.bg_stroke",
    "visuals.widgets.open.bg_stroke",
    "visuals.widgets.hovered.bg_stroke",
    "visuals.widgets.inactive.weak_bg_fill",
    "visuals.widgets.inactive.bg_stroke",
];

/// `path` is `sink` itself or a field inside it.
pub(crate) fn covers(sink: &str, path: &str) -> bool {
    path == sink
        || path
            .strip_prefix(sink)
            .is_some_and(|rest| rest.starts_with('.'))
}

pub(crate) fn role_by_key(key: &str) -> Role {
    *Role::all()
        .iter()
        .find(|r| r.key() == key)
        .unwrap_or_else(|| panic!("no role {key}"))
}

pub(crate) fn variant_by_key(key: &str) -> RoleVariant {
    *RoleVariant::all()
        .iter()
        .find(|v| v.key() == key)
        .unwrap_or_else(|| panic!("no variant {key}"))
}

/// The cell a role's `variant` cell is built from (§3.4; §13.1, *Inheritance*): `None` for a
/// `Normal` cell, which is built from the base style; the `Normal` cell for `Selected` and
/// `Disabled`; for `SelectedDisabled` the checkbox's `Selected` cell, and every other role's
/// `Disabled` cell, which it shares.
pub(crate) fn built_from(role: Role, variant: RoleVariant) -> Option<RoleVariant> {
    match variant {
        RoleVariant::Selected | RoleVariant::Disabled => Some(RoleVariant::Normal),
        RoleVariant::SelectedDisabled if role == Role::Checkbox => Some(RoleVariant::Selected),
        RoleVariant::SelectedDisabled => Some(RoleVariant::Disabled),
        _ => None,
    }
}

/// One preset in one mode, as T2 splices into it.
struct Cached {
    json: serde_json::Value,
    theme: ResolvedTheme,
    layout: LayoutTheme,
    atlas: ThemeAtlas,
}

/// Whether `a` states `leaf`: a `null` is an unstated padding side or a `None` option.
fn stated(a: &Cached, leaf: &str) -> bool {
    match leaf.strip_prefix("layout.") {
        Some(key) => layout_field(&a.layout, key).is_some(),
        None => a.json.pointer(&pointer(leaf)).is_some_and(|v| !v.is_null()),
    }
}

/// How a location built from another one writes a field itself (§13.1, *Inheritance*).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Own {
    /// Nothing declared there, or only sinks whose leaf the theme leaves unstated: the location
    /// carries what it is built from.
    Carries,
    /// A `when` sink, or a stated and an unstated leaf together (§5's mean of two targets): the
    /// starting value can still show through, so a change there is allowed, not required.
    Partly,
    /// Every sink declared there without a `when` has its leaf stated, or §6 writes the field
    /// with no row: the location holds its own value.
    Overrides,
}

/// `Own` from the sinks `at` selects, read against the theme `a` spliced into.
fn own_write(m: &Manifest, a: &Cached, at: impl Fn(&Sink) -> bool) -> Own {
    let (mut any_stated, mut any_unstated, mut any_when) = (false, false, false);
    for (leaf, row) in &m.rows {
        for s in row.sinks.iter().filter(|s| at(s)) {
            if s.when.is_some() {
                any_when = true;
            } else if stated(a, leaf) {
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

/// Whether §6 writes `path` in the cell (`role`, `variant`) with no manifest row.
pub(crate) fn no_row_write(role: Role, variant: RoleVariant, path: &str) -> bool {
    (role == Role::Expander
            && variant == RoleVariant::Normal
            && (path == "visuals.widgets.inactive.weak_bg_fill"
                || path == "visuals.widgets.open.weak_bg_fill"))
        || (role == Role::Menu
            && variant == RoleVariant::Normal
            && MENU_STYLE_PATHS.iter().any(|p| covers(p, path)))
        // §2 *Unstated sizes*: an unstated row height writes egui's own `interact_size.y`
        // (`style::roles::row_height`), so these cells never carry the base style's.
        || (matches!(role, Role::Menu | Role::List | Role::Toolbar)
            && variant == RoleVariant::Normal
            && path == "spacing.interact_size.y")
}

/// Whether the cell (`role`, `variant`) writes `path` itself: the sinks the manifest declares
/// at that cell, or one of the no-row writes §6 makes there.
fn cell_own(m: &Manifest, a: &Cached, role: Role, variant: RoleVariant, path: &str) -> Own {
    if no_row_write(role, variant, path) {
        return Own::Overrides;
    }
    own_write(m, a, |s| {
        s.scope.as_deref() == Some(role.key())
            && s.variant.as_deref().unwrap_or("normal") == variant.key()
            && covers(&s.path, path)
    })
}

/// Whether `surface`'s frame writes `field` itself.
fn frame_own(m: &Manifest, a: &Cached, surface: Surface, field: &str) -> Own {
    own_write(m, a, |s| {
        s.surface.as_deref() == Some(surface.key()) && covers(&s.path, field)
    })
}

/// Every location that carries one declared sink (§13.1, *Inheritance*) in one scheme of an
/// atlas built from `a`, and whether a change of the leaf must move it there.
fn carried_by(
    m: &Manifest,
    a: &Cached,
    s: &Sink,
    theme: egui::Theme,
) -> Vec<(Location, String, bool)> {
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
                    (theme, *role, RoleVariant::Normal),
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
            carried_from_cell(m, a, (theme, role, variant), &s.path, required, &mut out);
        }
        (None, Some(surface)) => {
            out.push((
                Location::Frame(theme, surface_by_key(surface)),
                s.path.clone(),
                required,
            ));
        }
        (Some(scope), Some(surface)) => {
            panic!("a sink names both a scope ({scope}) and a surface ({surface})")
        }
    }
    out
}

/// The cell `at` carrying `path`, and every cell built from it (`built_from`) that does not
/// write `path` itself, `required` there only where nothing between writes it either.
fn carried_from_cell(
    m: &Manifest,
    a: &Cached,
    at: (egui::Theme, Role, RoleVariant),
    path: &str,
    required: bool,
    out: &mut Vec<(Location, String, bool)>,
) {
    let (theme, role, variant) = at;
    out.push((
        Location::Cell(theme, role, variant),
        path.to_owned(),
        required,
    ));
    for v in RoleVariant::all() {
        if built_from(role, *v) != Some(variant) {
            continue;
        }
        let own = cell_own(m, a, role, *v, path);
        if own != Own::Overrides {
            carried_from_cell(
                m,
                a,
                (theme, role, *v),
                path,
                required && own == Own::Carries,
                out,
            );
        }
    }
}

fn json(t: &ResolvedTheme) -> serde_json::Value {
    serde_json::to_value(t).expect("serialises")
}

fn pointer(leaf: &str) -> String {
    format!("/{}", leaf.replace('.', "/"))
}

/// `a` with `leaf` replaced by `value`; `None` where they already agree.
fn spliced(a: &serde_json::Value, leaf: &str, value: &serde_json::Value) -> Option<ResolvedTheme> {
    let p = pointer(leaf);
    let current = a
        .pointer(&p)
        .unwrap_or_else(|| panic!("{leaf} is not a leaf of ResolvedTheme"));
    if current == value {
        return None;
    }
    let mut b = a.clone();
    *b.pointer_mut(&p).expect("the same leaf") = value.clone();
    Some(serde_json::from_value(b).expect("a ResolvedTheme with one leaf replaced"))
}

fn toml_to_json(v: &toml::Value) -> serde_json::Value {
    match v {
        toml::Value::String(s) => serde_json::json!(s),
        toml::Value::Integer(i) => serde_json::json!(i),
        toml::Value::Float(f) => serde_json::json!(f),
        toml::Value::Boolean(b) => serde_json::json!(b),
        toml::Value::Datetime(d) => serde_json::json!(d.to_string()),
        toml::Value::Array(a) => serde_json::Value::Array(a.iter().map(toml_to_json).collect()),
        toml::Value::Table(t) => serde_json::Value::Object(
            t.iter()
                .map(|(k, v)| (k.clone(), toml_to_json(v)))
                .collect(),
        ),
    }
}

/// The four `LayoutTheme` leaves are not in `ResolvedTheme` (§13.1); a `layout.*` row is
/// spliced on the builder's layout instead.
fn layout_field(l: &LayoutTheme, key: &str) -> Option<f32> {
    match key {
        "widget_gap" => l.widget_gap,
        "container_margin" => l.container_margin,
        "window_margin" => l.window_margin,
        "section_gap" => l.section_gap,
        _ => panic!("no layout leaf {key}"),
    }
}

fn with_layout_field(l: &LayoutTheme, key: &str, v: Option<f32>) -> LayoutTheme {
    let mut out = l.clone();
    match key {
        "widget_gap" => out.widget_gap = v,
        "container_margin" => out.container_margin = v,
        "window_margin" => out.window_margin = v,
        "section_gap" => out.section_gap = v,
        _ => panic!("no layout leaf {key}"),
    }
    out
}

fn build_with(t: &ResolvedTheme, layout: &LayoutTheme) -> ThemeAtlas {
    ThemeAtlas::builder("t2", t, t).layout(layout).build()
}

fn loc_name(loc: Location) -> String {
    match loc {
        Location::Base(t) => format!("base[{t:?}]"),
        Location::Cell(t, r, v) => format!("{}[{t:?},{}]", r.key(), v.key()),
        Location::Frame(t, s) => format!("{}[{t:?}]", s.key()),
    }
}

impl Change {
    fn location_name(&self) -> String {
        loc_name(self.location)
    }
}

/// One splice of one row into `a`: every change must be carried by a declared sink (a
/// `tested_by` row allows none), and the changes that are not are returned; each required
/// location, keyed by its name and sink, is marked moved or not in `moved`.
fn check_splice(
    m: &Manifest,
    leaf: &str,
    row: &Row,
    a: &Cached,
    changes: &[Change],
    ctx: &str,
    moved: &mut BTreeMap<(String, String), bool>,
) -> Vec<String> {
    let mut problems = Vec::new();
    if row.tested_by.is_some() {
        for c in changes {
            problems.push(format!(
                "{ctx}: {leaf} is tested_by and moved {}:{}",
                c.location_name(),
                c.path
            ));
        }
        return problems;
    }
    let mut carried: Vec<(Location, String, bool)> = Vec::new();
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        for s in &row.sinks {
            carried.extend(carried_by(m, a, s, theme));
        }
    }
    for c in changes {
        if !carried
            .iter()
            .any(|(loc, sink, _)| *loc == c.location && covers(sink, &c.path))
        {
            problems.push(format!(
                "{ctx}: {leaf} moved {}:{} which no declared sink carries",
                c.location_name(),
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
    problems
}

/// T2: for every row that is not `unmappable`, splicing its leaf from preset B into preset A —
/// every pair that differentiates it, in both modes, and its `probe` — moves only sinks the
/// row declares, at a location that carries them, and moves each required one under at least
/// one splice (two presets can agree on a sink's value by chance); a row with neither a
/// differentiating pair nor a `probe` fails by name.
#[test]
fn t2_every_row_s_declared_sinks_are_exactly_what_its_leaf_moves() {
    let m = Manifest::load().by_leaf();
    let mut cache: Vec<((&str, ColorMode), Cached)> = Vec::new();
    for (a, b) in PAIRS {
        for name in [a, b] {
            for mode in MODES {
                if cache.iter().any(|(k, _)| *k == (name, mode)) {
                    continue;
                }
                let theme = resolved(name, mode);
                let layout = Theme::preset(name)
                    .expect("a bundled preset")
                    .layout
                    .clone();
                let atlas = build_with(&theme, &layout);
                cache.push((
                    (name, mode),
                    Cached {
                        json: json(&theme),
                        theme,
                        layout,
                        atlas,
                    },
                ));
            }
        }
    }
    let get = |name: &str, mode: ColorMode| -> &Cached {
        &cache
            .iter()
            .find(|(k, _)| *k == (name, mode))
            .expect("cached")
            .1
    };

    let mut problems: Vec<String> = Vec::new();
    let mut unexercised = Vec::new();
    for (leaf, row) in &m.rows {
        if row.verdict == Verdict::Unmappable {
            continue;
        }
        let mut moved: BTreeMap<(String, String), bool> = BTreeMap::new();
        let mut splices = 0_usize;
        for mode in MODES {
            for (a_name, b_name) in PAIRS {
                let (a, b) = (get(a_name, mode), get(b_name, mode));
                let ctx = format!("{a_name} <- {b_name} [{mode:?}]");
                let spliced_atlas = if let Some(key) = leaf.strip_prefix("layout.") {
                    let (va, vb) = (layout_field(&a.layout, key), layout_field(&b.layout, key));
                    if va == vb {
                        continue;
                    }
                    build_with(&a.theme, &with_layout_field(&a.layout, key, vb))
                } else {
                    let value = b.json.pointer(&pointer(leaf)).expect("a leaf T3 walked");
                    let Some(t) = spliced(&a.json, leaf, value) else {
                        continue;
                    };
                    build_with(&t, &a.layout)
                };
                let changes = atlas_diff(&a.atlas, &spliced_atlas);
                problems.extend(check_splice(&m, leaf, row, a, &changes, &ctx, &mut moved));
                splices += 1;
            }
        }
        if let Some(probe) = &row.probe {
            let &(a_name, _) = PAIRS.first().expect("PAIRS is not empty");
            let a = get(a_name, ColorMode::Light);
            let ctx = format!("{a_name} <- probe [Light]");
            let spliced_atlas = if let Some(key) = leaf.strip_prefix("layout.") {
                let v = probe
                    .as_float()
                    .map(|f| f as f32)
                    .expect("a float probe for a layout leaf");
                build_with(&a.theme, &with_layout_field(&a.layout, key, Some(v)))
            } else {
                let t = spliced(&a.json, leaf, &toml_to_json(probe))
                    .unwrap_or_else(|| panic!("{leaf}: the probe equals {a_name}'s value"));
                build_with(&t, &a.layout)
            };
            let changes = atlas_diff(&a.atlas, &spliced_atlas);
            problems.extend(check_splice(&m, leaf, row, a, &changes, &ctx, &mut moved));
            splices += 1;
        }
        if splices == 0 {
            unexercised.push(leaf.clone());
        }
        for ((loc, sink), hit) in moved {
            if !hit {
                problems.push(format!("{leaf} did not move its declared sink {loc}:{sink} under any of its {splices} splices"));
            }
        }
    }
    assert!(
        problems.is_empty(),
        "{} findings:\n{}",
        problems.len(),
        problems.join("\n")
    );
    assert!(
        unexercised.is_empty(),
        "no preset pair differentiates these rows and they have no `probe`; give each one in mapping.toml: {unexercised:?}"
    );
}

/// The homes the table of homes (`native-theme/tests/next_homes.toml`, removed at the 0.8.0
/// cut) named only in its rows written by hand (`hand = true`), which serialise no leaf of the
/// 0.7.2 `ResolvedTheme`, so no row here holds them: each with the 0.7.2 field it stood for.
const HAND_ONLY: [(&str, &str); 8] = [
    ("context.scheme", "Resolved.mode"),
    ("icons.set", "Resolved.icon_set"),
    ("icons.theme", "Resolved.icon_theme"),
    ("icons.theme_explicit", "Resolved.icon_theme_explicit"),
    ("snapshot.context.contrast", "accessibility.high_contrast"),
    ("snapshot.context.motion", "accessibility.reduce_motion"),
    (
        "snapshot.context.reduced_transparency",
        "accessibility.reduce_transparency",
    ),
    (
        "snapshot.context.text_scale",
        "accessibility.text_scaling_factor",
    ),
];

/// Every home `docs/showcase-elements.toml` lists for Widget Info has a row: the home itself, a
/// home named whole by its fields (a text part or style: `button.label(NONE)` by
/// `button.label(NONE).size_px`, ...), a home of [`HAND_ONLY`], which no row holds, or a home of
/// the 0.8.0 model alone, which no 0.7.2 leaf has (the list's `model_only_homes`, each with its
/// reason; showcase-support's `the_model_only_homes_have_no_row_and_are_listed` holds them).
#[test]
fn every_listed_home_has_a_row() -> Result<(), Box<dyn std::error::Error>> {
    let manifest = manifest();
    let mut problems = Vec::new();
    let held: BTreeSet<&str> = rows(&manifest).map(|(home, _)| home.as_str()).collect();
    for (home, field) in HAND_ONLY {
        if held.contains(home) {
            problems.push(format!("{home} ({field}): a row holds a hand-only home"));
        }
    }
    let elements: toml::Table =
        toml::from_str(include_str!("../../../docs/showcase-elements.toml"))?;
    let model_only: BTreeSet<&str> = elements
        .get("model_only_homes")
        .and_then(toml::Value::as_array)
        .ok_or("showcase-elements.toml has no model_only_homes list")?
        .iter()
        .map(|entry| {
            entry
                .get("home")
                .and_then(toml::Value::as_str)
                .ok_or("showcase-elements.toml: a model_only_homes entry names no home")
        })
        .collect::<Result<_, _>>()?;
    let listed: BTreeSet<&str> = elements
        .get("element")
        .and_then(toml::Value::as_array)
        .ok_or("showcase-elements.toml has no elements")?
        .iter()
        .filter_map(|element| element.get("homes").and_then(toml::Value::as_array))
        .flatten()
        .filter_map(toml::Value::as_str)
        .collect();
    assert!(!listed.is_empty(), "showcase-elements.toml lists no homes");
    for home in listed {
        let whole = format!("{home}.");
        let by_fields = held.iter().any(|h| h.starts_with(&whole));
        if !held.contains(home)
            && !by_fields
            && !HAND_ONLY.iter().any(|(h, _)| *h == home)
            && !model_only.contains(home)
        {
            problems.push(format!(
                "{home}: listed in showcase-elements.toml, held by no row"
            ));
        }
    }
    assert!(
        problems.is_empty(),
        "{} findings:\n{}",
        problems.len(),
        problems.join("\n")
    );
    Ok(())
}

/// The homes T3 holds the rows to: the 652 distinct homes the 0.7.2 rows held (their `homes` and
/// `homes_by_preset`, the table of homes' placement of each 0.7.2 leaf) when `mapping.toml` was
/// re-keyed by home at the 0.8.0 cut, frozen here. Widening it to the golden snapshots' field
/// list is a 0.8.x item.
///
/// The homes of the 0.8.0 model alone that the 0.8.0 build writes ([`MODEL_ONLY`]) are T3's
/// homes too.
const HOMES: &[&str] = &[
    "button.body(CHECKED).fill",
    "button.body(DEFAULT).fill",
    "button.body(DEFAULT).stroke.color",
    "button.body(DISABLED).fill",
    "button.body(FOCUS_VISIBLE).stroke.color",
    "button.body(HOVER).fill",
    "button.body(HOVER).stroke.color",
    "button.body(NONE).corners",
    "button.body(NONE).fill",
    "button.body(NONE).min_size[0]",
    "button.body(NONE).min_size[1]",
    "button.body(NONE).padding.bottom",
    "button.body(NONE).padding.left",
    "button.body(NONE).padding.right",
    "button.body(NONE).padding.top",
    "button.body(NONE).shadows",
    "button.body(NONE).stroke.color",
    "button.body(NONE).stroke.width",
    "button.body(NONE; variant=Primary).fill",
    "button.body(PRESSED).fill",
    "button.body(PRESSED).stroke.color",
    "button.disabled_opacity",
    "button.icon_text_gap",
    "button.label(CHECKED).color",
    "button.label(DEFAULT).color",
    "button.label(DISABLED).color",
    "button.label(HOVER).color",
    "button.label(NONE).color",
    "button.label(NONE).defined_size",
    "button.label(NONE).family",
    "button.label(NONE).size_px",
    "button.label(NONE).style",
    "button.label(NONE).weight",
    "button.label(NONE; variant=Primary).color",
    "button.label(PRESSED).color",
    "card.container(NONE).corners",
    "card.container(NONE).fill",
    "card.container(NONE).padding.bottom",
    "card.container(NONE).padding.left",
    "card.container(NONE).padding.right",
    "card.container(NONE).padding.top",
    "card.container(NONE).shadows",
    "card.container(NONE).stroke.color",
    "card.container(NONE).stroke.width",
    "caret.blink_off_ms",
    "caret.blink_on_ms",
    "caret.blink_timeout_ms",
    "checkbox.checkmark(CHECKED).color",
    "checkbox.checkmark(NONE).stroke_width",
    "checkbox.disabled_opacity",
    "checkbox.indicator(CHECKED).fill",
    "checkbox.indicator(CHECKED).stroke.color",
    "checkbox.indicator(DISABLED).fill",
    "checkbox.indicator(DISABLED|CHECKED).fill",
    "checkbox.indicator(HOVER).fill",
    "checkbox.indicator(HOVER).stroke.color",
    "checkbox.indicator(HOVER|CHECKED).stroke.color",
    "checkbox.indicator(NONE).corners",
    "checkbox.indicator(NONE).fill",
    "checkbox.indicator(NONE).max_size[0]",
    "checkbox.indicator(NONE).max_size[1]",
    "checkbox.indicator(NONE).min_size[0]",
    "checkbox.indicator(NONE).min_size[1]",
    "checkbox.indicator(NONE).padding.bottom",
    "checkbox.indicator(NONE).padding.left",
    "checkbox.indicator(NONE).padding.right",
    "checkbox.indicator(NONE).padding.top",
    "checkbox.indicator(NONE).shadows",
    "checkbox.indicator(NONE).stroke.color",
    "checkbox.indicator(NONE).stroke.width",
    "checkbox.label(DISABLED).color",
    "checkbox.label(NONE).color",
    "checkbox.label(NONE).defined_size",
    "checkbox.label(NONE).family",
    "checkbox.label(NONE).size_px",
    "checkbox.label(NONE).style",
    "checkbox.label(NONE).weight",
    "checkbox.label_gap",
    "colors.accent.fill",
    "colors.accent.foreground",
    "colors.caret",
    "colors.disabled_opacity",
    "colors.disabled_text",
    "colors.error.fill",
    "colors.error.foreground",
    "colors.focus_ring",
    "colors.info.fill",
    "colors.info.foreground",
    "colors.link",
    "colors.selection.background",
    "colors.selection.foreground",
    "colors.selection.unfocused_background",
    "colors.selection.unfocused_foreground",
    "colors.shadow",
    "colors.success.fill",
    "colors.success.foreground",
    "colors.text_selection.background",
    "colors.text_selection.foreground",
    "colors.view.background",
    "colors.warning.fill",
    "colors.warning.foreground",
    "colors.window.background",
    "colors.window.border",
    "colors.window.foreground",
    "colors.window.foreground_muted",
    "combo_box.arrow_area_width",
    "combo_box.chevron(NONE).size",
    "combo_box.disabled_opacity",
    "combo_box.field(DISABLED).fill",
    "combo_box.field(HOVER).fill",
    "combo_box.field(HOVER).stroke.color",
    "combo_box.field(NONE).corners",
    "combo_box.field(NONE).fill",
    "combo_box.field(NONE).min_size[0]",
    "combo_box.field(NONE).min_size[1]",
    "combo_box.field(NONE).padding.bottom",
    "combo_box.field(NONE).padding.left",
    "combo_box.field(NONE).padding.right",
    "combo_box.field(NONE).padding.top",
    "combo_box.field(NONE).shadows",
    "combo_box.field(NONE).stroke.color",
    "combo_box.field(NONE).stroke.width",
    "combo_box.field(OPEN).fill",
    "combo_box.field(OPEN).stroke.color",
    "combo_box.field(OPEN|HOVER).fill",
    "combo_box.field(OPEN|HOVER).stroke.color",
    "combo_box.label(DISABLED).color",
    "combo_box.label(NONE).color",
    "combo_box.label(NONE).defined_size",
    "combo_box.label(NONE).family",
    "combo_box.label(NONE).size_px",
    "combo_box.label(NONE).style",
    "combo_box.label(NONE).weight",
    "dialog.body.color",
    "dialog.body.defined_size",
    "dialog.body.family",
    "dialog.body.size_px",
    "dialog.body.style",
    "dialog.body.weight",
    "dialog.button_gap",
    "dialog.button_order",
    "dialog.entrance",
    "dialog.icon.size",
    "dialog.panel.corners",
    "dialog.panel.fill",
    "dialog.panel.max_size[0]",
    "dialog.panel.max_size[1]",
    "dialog.panel.min_size[0]",
    "dialog.panel.min_size[1]",
    "dialog.panel.padding.bottom",
    "dialog.panel.padding.left",
    "dialog.panel.padding.right",
    "dialog.panel.padding.top",
    "dialog.panel.shadows",
    "dialog.panel.stroke.color",
    "dialog.panel.stroke.width",
    "dialog.title.color",
    "dialog.title.defined_size",
    "dialog.title.family",
    "dialog.title.size_px",
    "dialog.title.style",
    "dialog.title.weight",
    "expander.arrow(NONE).color",
    "expander.arrow(NONE).size",
    "expander.arrow_gap",
    "expander.arrow_side",
    "expander.container(NONE).corners",
    "expander.container(NONE).shadows",
    "expander.container(NONE).stroke.color",
    "expander.container(NONE).stroke.width",
    "expander.content_indent",
    "expander.frame_enabled",
    "expander.header(HOVER).fill",
    "expander.header(NONE).min_size[1]",
    "expander.header(NONE).padding.bottom",
    "expander.header(NONE).padding.left",
    "expander.header(NONE).padding.right",
    "expander.header(NONE).padding.top",
    "expander.header_label(NONE).color",
    "expander.header_label(NONE).defined_size",
    "expander.header_label(NONE).family",
    "expander.header_label(NONE).size_px",
    "expander.header_label(NONE).style",
    "expander.header_label(NONE).weight",
    "focus_ring.offset",
    "focus_ring.stroke.color",
    "focus_ring.stroke.width",
    "focus_ring.trigger",
    "icons.sizes.dialog",
    "icons.sizes.large",
    "icons.sizes.panel",
    "icons.sizes.small",
    "icons.sizes.toolbar",
    "input.disabled_opacity",
    "input.field(DISABLED).fill",
    "input.field(FOCUSED).stroke.color",
    "input.field(HOVER).stroke.color",
    "input.field(NONE).corners",
    "input.field(NONE).fill",
    "input.field(NONE).min_size[1]",
    "input.field(NONE).padding.bottom",
    "input.field(NONE).padding.left",
    "input.field(NONE).padding.right",
    "input.field(NONE).padding.top",
    "input.field(NONE).shadows",
    "input.field(NONE).stroke.color",
    "input.field(NONE).stroke.width",
    "input.placeholder(NONE).color",
    "input.text(DISABLED).color",
    "input.text(NONE).color",
    "input.text(NONE).defined_size",
    "input.text(NONE).family",
    "input.text(NONE).size_px",
    "input.text(NONE).style",
    "input.text(NONE).weight",
    "layout.border_opacity",
    "layout.border_width",
    "layout.container_margin",
    "layout.corner_radius",
    "layout.corner_radius_lg",
    "layout.section_gap",
    "layout.shadow_enabled",
    "layout.widget_gap",
    "layout.window_margin",
    "link.container(HOVER).fill",
    "link.container(NONE).fill",
    "link.label(DISABLED).color",
    "link.label(HOVER).color",
    "link.label(NONE).color",
    "link.label(NONE).decoration",
    "link.label(NONE).defined_size",
    "link.label(NONE).family",
    "link.label(NONE).size_px",
    "link.label(NONE).style",
    "link.label(NONE).weight",
    "link.label(PRESSED).color",
    "link.label(VISITED).color",
    "list.container(NONE).corners",
    "list.container(NONE).fill",
    "list.container(NONE).shadows",
    "list.container(NONE).stroke.color",
    "list.container(NONE).stroke.width",
    "list.grid_color",
    "list.header(HOVER).fill",
    "list.header(NONE).fill",
    "list.header(NONE).min_size[1]",
    "list.header(PRESSED).fill",
    "list.header_label(NONE).color",
    "list.header_label(NONE).defined_size",
    "list.header_label(NONE).family",
    "list.header_label(NONE).size_px",
    "list.header_label(NONE).style",
    "list.header_label(NONE).weight",
    "list.header_separator(NONE).fill",
    "list.highlight(HOVER).fill",
    "list.highlight(HOVER).stroke.color",
    "list.highlight(NONE).margin.bottom",
    "list.highlight(NONE).margin.left",
    "list.highlight(NONE).margin.right",
    "list.highlight(NONE).margin.top",
    "list.highlight(SELECTED).fill",
    "list.item_label(DISABLED).color",
    "list.item_label(HOVER).color",
    "list.item_label(NONE).color",
    "list.item_label(NONE).defined_size",
    "list.item_label(NONE).family",
    "list.item_label(NONE).size_px",
    "list.item_label(NONE).style",
    "list.item_label(NONE).weight",
    "list.item_label(SELECTED).color",
    "list.row(NONE).min_size[1]",
    "list.row(NONE).padding.bottom",
    "list.row(NONE).padding.left",
    "list.row(NONE).padding.right",
    "list.row(NONE).padding.top",
    "list.row(NONE; alternate=true).fill",
    "menu.icon(NONE).size",
    "menu.icon_text_gap",
    "menu.item(HOVER).fill",
    "menu.item(HOVER).stroke.color",
    "menu.item(NONE).corners",
    "menu.item(NONE).max_size[1]",
    "menu.item(NONE).min_size[1]",
    "menu.item(NONE).padding.bottom",
    "menu.item(NONE).padding.left",
    "menu.item(NONE).padding.right",
    "menu.item(NONE).padding.top",
    "menu.item(NONE).stroke.color",
    "menu.item(NONE).stroke.width",
    "menu.item(PRESSED).fill",
    "menu.item_label(DISABLED).color",
    "menu.item_label(HOVER).color",
    "menu.item_label(NONE).color",
    "menu.item_label(NONE).defined_size",
    "menu.item_label(NONE).family",
    "menu.item_label(NONE).size_px",
    "menu.item_label(NONE).style",
    "menu.item_label(NONE).weight",
    "menu.item_label(PRESSED).color",
    "menu.panel(NONE).corners",
    "menu.panel(NONE).fill",
    "menu.panel(NONE).padding.bottom",
    "menu.panel(NONE).padding.left",
    "menu.panel(NONE).padding.right",
    "menu.panel(NONE).padding.top",
    "menu.panel(NONE).shadows",
    "menu.separator(NONE).fill",
    "menu_bar.bar(NONE).fill",
    "menu_bar.item(HOVER).fill",
    "menu_bar.item(NONE).padding.bottom",
    "menu_bar.item(NONE).padding.left",
    "menu_bar.item(NONE).padding.right",
    "menu_bar.item(NONE).padding.top",
    "menu_bar.item(OPEN).fill",
    "menu_bar.item_label(HOVER).color",
    "menu_bar.item_label(OPEN).color",
    "popover.panel.corners",
    "popover.panel.fill",
    "popover.panel.padding.bottom",
    "popover.panel.padding.left",
    "popover.panel.padding.right",
    "popover.panel.padding.top",
    "popover.panel.shadows",
    "popover.panel.stroke.color",
    "popover.panel.stroke.width",
    "popover.text.color",
    "popover.text.defined_size",
    "popover.text.family",
    "popover.text.size_px",
    "popover.text.style",
    "popover.text.weight",
    "progress_bar.fill(NONE).fill",
    "progress_bar.track(NONE).corners",
    "progress_bar.track(NONE).fill",
    "progress_bar.track(NONE).max_size[1]",
    "progress_bar.track(NONE).min_size[0]",
    "progress_bar.track(NONE).min_size[1]",
    "progress_bar.track(NONE).padding.bottom",
    "progress_bar.track(NONE).padding.left",
    "progress_bar.track(NONE).padding.right",
    "progress_bar.track(NONE).padding.top",
    "progress_bar.track(NONE).shadows",
    "progress_bar.track(NONE).stroke.color",
    "progress_bar.track(NONE).stroke.width",
    "radio.disabled_opacity",
    "radio.dot(CHECKED).fill",
    "radio.dot(NONE).max_size[0]",
    "radio.dot(NONE).max_size[1]",
    "radio.dot(NONE).min_size[0]",
    "radio.dot(NONE).min_size[1]",
    "radio.indicator(CHECKED).fill",
    "radio.indicator(CHECKED).stroke.color",
    "radio.indicator(DISABLED).fill",
    "radio.indicator(DISABLED|CHECKED).fill",
    "radio.indicator(HOVER).fill",
    "radio.indicator(HOVER).stroke.color",
    "radio.indicator(HOVER|CHECKED).stroke.color",
    "radio.indicator(NONE).fill",
    "radio.indicator(NONE).max_size[0]",
    "radio.indicator(NONE).max_size[1]",
    "radio.indicator(NONE).min_size[0]",
    "radio.indicator(NONE).min_size[1]",
    "radio.indicator(NONE).padding.bottom",
    "radio.indicator(NONE).padding.left",
    "radio.indicator(NONE).padding.right",
    "radio.indicator(NONE).padding.top",
    "radio.indicator(NONE).shadows",
    "radio.indicator(NONE).stroke.color",
    "radio.indicator(NONE).stroke.width",
    "radio.label(DISABLED).color",
    "radio.label(NONE).color",
    "radio.label(NONE).defined_size",
    "radio.label(NONE).family",
    "radio.label(NONE).size_px",
    "radio.label(NONE).style",
    "radio.label(NONE).weight",
    "radio.label_gap",
    "scrollbar.min_thumb_length",
    "scrollbar.overlay_mode",
    "scrollbar.thumb(HOVER).fill",
    "scrollbar.thumb(NONE).fill",
    "scrollbar.thumb(NONE; orientation=Horizontal).max_size[1]",
    "scrollbar.thumb(NONE; orientation=Horizontal).min_size[1]",
    "scrollbar.thumb(NONE; orientation=Vertical).max_size[0]",
    "scrollbar.thumb(NONE; orientation=Vertical).min_size[0]",
    "scrollbar.thumb(PRESSED).fill",
    "scrollbar.thumb(UNFOCUSED_VIEW).fill",
    "scrollbar.track(NONE).fill",
    "scrollbar.track(NONE; orientation=Horizontal).max_size[1]",
    "scrollbar.track(NONE; orientation=Horizontal).min_size[1]",
    "scrollbar.track(NONE; orientation=Vertical).max_size[0]",
    "scrollbar.track(NONE; orientation=Vertical).min_size[0]",
    "segmented_control.disabled_opacity",
    "segmented_control.label(NONE).color",
    "segmented_control.label(NONE).defined_size",
    "segmented_control.label(NONE).family",
    "segmented_control.label(NONE).size_px",
    "segmented_control.label(NONE).style",
    "segmented_control.label(NONE).weight",
    "segmented_control.label(SELECTED).color",
    "segmented_control.segment(HOVER).fill",
    "segmented_control.segment(NONE).min_size[1]",
    "segmented_control.segment(NONE).padding.bottom",
    "segmented_control.segment(NONE).padding.left",
    "segmented_control.segment(NONE).padding.right",
    "segmented_control.segment(NONE).padding.top",
    "segmented_control.segment(SELECTED).fill",
    "segmented_control.separator_width",
    "segmented_control.track(NONE).corners",
    "segmented_control.track(NONE).fill",
    "segmented_control.track(NONE).shadows",
    "segmented_control.track(NONE).stroke.color",
    "segmented_control.track(NONE).stroke.width",
    "separator.color",
    "separator.thickness",
    "sidebar.container(NONE).corners",
    "sidebar.container(NONE).fill",
    "sidebar.container(NONE).padding.bottom",
    "sidebar.container(NONE).padding.left",
    "sidebar.container(NONE).padding.right",
    "sidebar.container(NONE).padding.top",
    "sidebar.container(NONE).shadows",
    "sidebar.container(NONE).stroke.color",
    "sidebar.container(NONE).stroke.width",
    "sidebar.item(HOVER).fill",
    "sidebar.item(SELECTED).fill",
    "sidebar.item_label(NONE).color",
    "sidebar.item_label(NONE).defined_size",
    "sidebar.item_label(NONE).family",
    "sidebar.item_label(NONE).size_px",
    "sidebar.item_label(NONE).style",
    "sidebar.item_label(NONE).weight",
    "sidebar.item_label(SELECTED).color",
    "slider.active_track(DISABLED).fill",
    "slider.active_track(NONE).fill",
    "slider.disabled_opacity",
    "slider.thumb(DISABLED).fill",
    "slider.thumb(FOCUSED).stroke.color",
    "slider.thumb(HOVER).fill",
    "slider.thumb(HOVER).stroke.color",
    "slider.thumb(HOVER|FOCUSED).stroke.color",
    "slider.thumb(NONE).fill",
    "slider.thumb(NONE).max_size[0]",
    "slider.thumb(NONE).max_size[1]",
    "slider.thumb(NONE).min_size[0]",
    "slider.thumb(NONE).min_size[1]",
    "slider.thumb(NONE).stroke.color",
    "slider.thumb(NONE).stroke.width",
    "slider.thumb(PRESSED).stroke.color",
    "slider.tick_length",
    "slider.track(DISABLED).fill",
    "slider.track(NONE).fill",
    "slider.track(NONE; orientation=Horizontal).max_size[1]",
    "slider.track(NONE; orientation=Horizontal).min_size[1]",
    "slider.track(NONE; orientation=Vertical).max_size[0]",
    "slider.track(NONE; orientation=Vertical).min_size[0]",
    "spinner.color",
    "spinner.diameter",
    "spinner.min_diameter",
    "spinner.stroke_width",
    "splitter.divider_width",
    "splitter.handle(HOVER).fill",
    "splitter.handle(NONE).fill",
    "status_bar.bar.corners",
    "status_bar.bar.fill",
    "status_bar.bar.padding.bottom",
    "status_bar.bar.padding.left",
    "status_bar.bar.padding.right",
    "status_bar.bar.padding.top",
    "status_bar.bar.shadows",
    "status_bar.bar.stroke.color",
    "status_bar.bar.stroke.width",
    "status_bar.label.color",
    "status_bar.label.defined_size",
    "status_bar.label.family",
    "status_bar.label.size_px",
    "status_bar.label.style",
    "status_bar.label.weight",
    "switch.disabled_opacity",
    "switch.label(CHECKED).color",
    "switch.label(DISABLED).color",
    "switch.label(DISABLED|CHECKED).color",
    "switch.label(NONE).color",
    "switch.label(NONE).defined_size",
    "switch.label(NONE).family",
    "switch.label(NONE).size_px",
    "switch.label(NONE).style",
    "switch.label(NONE).weight",
    "switch.thumb(CHECKED).fill",
    "switch.thumb(CHECKED).max_size[0]",
    "switch.thumb(CHECKED).max_size[1]",
    "switch.thumb(CHECKED).min_size[0]",
    "switch.thumb(CHECKED).min_size[1]",
    "switch.thumb(CHECKED).stroke.color",
    "switch.thumb(DISABLED).fill",
    "switch.thumb(DISABLED|CHECKED).fill",
    "switch.thumb(NONE).fill",
    "switch.thumb(NONE).max_size[0]",
    "switch.thumb(NONE).max_size[1]",
    "switch.thumb(NONE).min_size[0]",
    "switch.thumb(NONE).min_size[1]",
    "switch.thumb(NONE).stroke.color",
    "switch.thumb(NONE).stroke.width",
    "switch.track(CHECKED).fill",
    "switch.track(CHECKED).stroke.color",
    "switch.track(DISABLED).fill",
    "switch.track(DISABLED).stroke.color",
    "switch.track(DISABLED|CHECKED).fill",
    "switch.track(DISABLED|CHECKED).stroke.color",
    "switch.track(HOVER).fill",
    "switch.track(HOVER|CHECKED).fill",
    "switch.track(NONE).corners",
    "switch.track(NONE).fill",
    "switch.track(NONE).max_size[0]",
    "switch.track(NONE).max_size[1]",
    "switch.track(NONE).min_size[0]",
    "switch.track(NONE).min_size[1]",
    "switch.track(NONE).stroke.color",
    "switch.track(NONE).stroke.width",
    "tab.active_outward_corner_radius",
    "tab.bar(NONE).fill",
    "tab.indicator(SELECTED).fill",
    "tab.indicator(SELECTED).max_size[1]",
    "tab.indicator(SELECTED).min_size[1]",
    "tab.indicator_side",
    "tab.item_gap",
    "tab.label(HOVER).color",
    "tab.label(NONE).color",
    "tab.label(NONE).defined_size",
    "tab.label(NONE).family",
    "tab.label(NONE).size_px",
    "tab.label(NONE).style",
    "tab.label(NONE).weight",
    "tab.label(SELECTED).color",
    "tab.tab(HOVER).fill",
    "tab.tab(NONE).fill",
    "tab.tab(NONE).min_size[0]",
    "tab.tab(NONE).min_size[1]",
    "tab.tab(NONE).padding.bottom",
    "tab.tab(NONE).padding.left",
    "tab.tab(NONE).padding.right",
    "tab.tab(NONE).padding.top",
    "tab.tab(NONE).shadows",
    "tab.tab(SELECTED).corners",
    "tab.tab(SELECTED).fill",
    "tab.tab(SELECTED).stroke.color",
    "tab.tab(SELECTED).stroke.width",
    "text_area.disabled_opacity",
    "text_area.field(DISABLED).fill",
    "text_area.field(FOCUSED).stroke.color",
    "text_area.field(HOVER).stroke.color",
    "text_area.field(NONE).corners",
    "text_area.field(NONE).fill",
    "text_area.field(NONE).padding.bottom",
    "text_area.field(NONE).padding.left",
    "text_area.field(NONE).padding.right",
    "text_area.field(NONE).padding.top",
    "text_area.field(NONE).shadows",
    "text_area.field(NONE).stroke.color",
    "text_area.field(NONE).stroke.width",
    "text_area.placeholder(NONE).color",
    "text_area.text(DISABLED).color",
    "text_area.text(NONE).color",
    "text_area.text(NONE).defined_size",
    "text_area.text(NONE).family",
    "text_area.text(NONE).size_px",
    "text_area.text(NONE).style",
    "text_area.text(NONE).weight",
    "timings.tooltip_show_ms",
    "toolbar.bar(NONE).corners",
    "toolbar.bar(NONE).fill",
    "toolbar.bar(NONE).min_size[1]",
    "toolbar.bar(NONE).padding.bottom",
    "toolbar.bar(NONE).padding.left",
    "toolbar.bar(NONE).padding.right",
    "toolbar.bar(NONE).padding.top",
    "toolbar.bar(NONE).shadows",
    "toolbar.bar(NONE).stroke.color",
    "toolbar.bar(NONE).stroke.width",
    "toolbar.button(CHECKED).fill",
    "toolbar.button(CHECKED).stroke.color",
    "toolbar.button(HOVER).fill",
    "toolbar.button(HOVER).stroke.color",
    "toolbar.button(HOVER|CHECKED).stroke.color",
    "toolbar.button(PRESSED).fill",
    "toolbar.button(PRESSED).stroke.color",
    "toolbar.button_icon(NONE).size",
    "toolbar.button_label(NONE).color",
    "toolbar.button_label(NONE).defined_size",
    "toolbar.button_label(NONE).family",
    "toolbar.button_label(NONE).size_px",
    "toolbar.button_label(NONE).style",
    "toolbar.button_label(NONE).weight",
    "toolbar.item_gap",
    "tooltip.panel.corners",
    "tooltip.panel.fill",
    "tooltip.panel.max_size[0]",
    "tooltip.panel.padding.bottom",
    "tooltip.panel.padding.left",
    "tooltip.panel.padding.right",
    "tooltip.panel.padding.top",
    "tooltip.panel.shadows",
    "tooltip.panel.stroke.color",
    "tooltip.panel.stroke.width",
    "tooltip.text.color",
    "tooltip.text.defined_size",
    "tooltip.text.family",
    "tooltip.text.size_px",
    "tooltip.text.style",
    "tooltip.text.weight",
    "typography.body.color",
    "typography.body.defined_size",
    "typography.body.family",
    "typography.body.size_px",
    "typography.body.style",
    "typography.body.weight",
    "typography.caption.line_height",
    "typography.caption.size_px",
    "typography.caption.weight",
    "typography.display.line_height",
    "typography.display.size_px",
    "typography.display.weight",
    "typography.font_whole_pixels",
    "typography.headline.line_height",
    "typography.headline.size_px",
    "typography.headline.weight",
    "typography.line_height_multiplier",
    "typography.monospace.color",
    "typography.monospace.defined_size",
    "typography.monospace.family",
    "typography.monospace.size_px",
    "typography.monospace.style",
    "typography.monospace.weight",
    "typography.title1.line_height",
    "typography.title1.size_px",
    "typography.title1.weight",
    "window.frame(normal).corners",
    "window.frame(normal).fill",
    "window.frame(normal).padding.bottom",
    "window.frame(normal).padding.left",
    "window.frame(normal).padding.right",
    "window.frame(normal).padding.top",
    "window.frame(normal).shadows",
    "window.frame(normal).stroke.color",
    "window.frame(normal).stroke.width",
    "window.title(normal).color",
    "window.title(normal).defined_size",
    "window.title(normal).family",
    "window.title(normal).size_px",
    "window.title(normal).style",
    "window.title(normal).weight",
    "window.title_bar(normal).fill",
];

/// The homes of the 0.8.0 model alone, which no 0.7.2 field has, that the 0.8.0 build writes:
/// the six T10c found moved on a bundled preset (EM2); the thirteen hovered and pressed text
/// colours it found once T10 dropped the resting text colours' hovered and pressed sinks, which
/// rule 0 leaves to egui's own (the check mark's, the combo box's, the expander's, the segmented
/// control's, the sidebar's and the tool button's hovered and pressed, the tab's pressed); and
/// the seven it writes that no bundled preset states yet (the disabled push button's and check
/// box's outline, the disabled tool button's capsule, the dragged splitter), so that a preset
/// stating one is mapped. Each row has no `leaf` and notes why.
const MODEL_ONLY: &[&str] = &[
    "button.body(DISABLED).stroke.color",
    "button.body(DISABLED).stroke.width",
    "checkbox.checkmark(HOVER).color",
    "checkbox.checkmark(PRESSED).color",
    "checkbox.indicator(CHECKED).stroke.width",
    "checkbox.indicator(DISABLED).stroke.color",
    "checkbox.indicator(DISABLED).stroke.width",
    "checkbox.indicator(DISABLED|CHECKED).stroke.color",
    "checkbox.indicator(DISABLED|CHECKED).stroke.width",
    "combo_box.label(HOVER).color",
    "combo_box.label(PRESSED).color",
    "expander.header_label(HOVER).color",
    "expander.header_label(PRESSED).color",
    "segmented_control.label(HOVER).color",
    "segmented_control.label(PRESSED).color",
    "sidebar.item_label(HOVER).color",
    "sidebar.item_label(PRESSED).color",
    "splitter.handle(PRESSED).fill",
    "tab.label(PRESSED).color",
    "toolbar.button(DISABLED).corners",
    "toolbar.button(DISABLED).fill",
    "toolbar.button(NONE).corners",
    "toolbar.button(NONE).fill",
    "toolbar.button_label(DISABLED).color",
    "toolbar.button_label(HOVER).color",
    "toolbar.button_label(PRESSED).color",
];
