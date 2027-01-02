//! §13 T3 (converse coverage), §5.7's totals and the typed reader of `mapping.toml`.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "a test fails by panicking"
)]

use std::collections::{BTreeMap, BTreeSet};

use crate::mapping_doc::{GROUPS, Group, Manifest, Row, Sink, Verdict, group_of, manifest};
use crate::{Role, RoleVariant, Surface};

/// A focus line's edges lie on whole physical pixels at a fractional scale, halves up, and it is
/// cut to the widget's box rounded the same way, down to nothing.
#[test]
fn a_focus_line_is_on_whole_pixels_and_cut_to_its_widget() {
    let scale = 1.25_f32;
    let line = crate::FocusUnderline {
        color: egui::Color32::RED,
        width: 1.0,
        offset: 1.0,
        keyboard_only: true,
        timeout_ms: None,
    };
    let text = egui::Rect::from_min_max(egui::pos2(10.3, 5.0), egui::pos2(30.7, 17.0));
    // the line in physical pixels in a widget of `right` and `bottom`
    let pixels = |right: f32, bottom: f32| {
        let widget = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(right, bottom));
        crate::focus_underline_rect(text, &line, widget, scale, QT).map(|r| {
            [r.left(), r.right(), r.top(), r.bottom()].map(|edge| {
                let pixel = edge * scale;
                assert!((pixel - pixel.round()).abs() < 1e-3, "{edge} is on a pixel");
                pixel.round()
            })
        })
    };
    // 9.8 to 31.2 and 17.5 to 18.5: 12.25, 39, 21.875 and 23.125 pixels
    assert_eq!(pixels(60.0, 30.0), Some([12.0, 39.0, 22.0, 23.0]));
    // the widget's right edge at 31.25 pixels, its lower at 22.5: halves up
    assert_eq!(pixels(25.0, 18.0), Some([12.0, 31.0, 22.0, 23.0]));
    // its lower edge at 21.5 pixels, so 22: the line lies below it
    assert_eq!(pixels(60.0, 17.2), None);
}

/// The ruling on scales below 1, part 2, section 4, and the measured amendments 2, item 3, with
/// KDE's geometry: the line 1 px wide, 2 below the label's box. K201's header 22 high at y 0,
/// its title's box x 24 to 109 and rows 2 to 19: closed, rows 19, 17, 16, 8 and 6 at 0.9, 0.8,
/// 0.75, 0.4 and 0.3, none at 0.7, 0.6, 0.5 and 0.2, columns 9 to 43 at 0.4 (kde-more.md K398,
/// K416); open, row `floor(22 s)` at every scale. K205's check box 22 high at y 50: row 64 at
/// 0.9, 57 at 0.8, none at 1, 0.75, 0.7, 0.6 and 0.5 (K417); a radio button at y 78 none. The
/// colour at alpha s.
#[test]
fn below_one_a_focus_line_is_one_device_row_inside_its_widgets_span() {
    let line = crate::FocusUnderline {
        color: egui::Color32::RED,
        width: 1.0,
        offset: 2.0,
        keyboard_only: true,
        timeout_ms: None,
    };
    let rect = |x0: f32, y0: f32, x1: f32, y1: f32| {
        egui::Rect::from_min_max(egui::pos2(x0, y0), egui::pos2(x1, y1))
    };
    // the line's device row, first column and the column past its last
    let drawn = |text: egui::Rect, widget: egui::Rect, ppp: f32| {
        crate::focus_underline_rect(text, &line, widget, ppp, QT).map(|r| {
            assert_eq!(
                ((r.bottom() - r.top()) * ppp).round(),
                1.0,
                "{r:?} at {ppp}"
            );
            [r.top(), r.left(), r.right()].map(|v| (v * ppp).round())
        })
    };
    let title = rect(24.0, 2.0, 109.0, 20.0);
    let (header, open) = (rect(0.0, 0.0, 300.0, 22.0), rect(0.0, 0.0, 300.0, 200.0));
    for (ppp, row) in [
        (0.9, Some(19.0)),
        (0.8, Some(17.0)),
        (0.75, Some(16.0)),
        (0.7, None),
        (0.6, None),
        (0.5, None),
        (0.4, Some(8.0)),
        (0.3, Some(6.0)),
        (0.2, None),
    ] {
        let rows = |widget| drawn(title, widget, ppp).map(|[row, ..]| row);
        assert_eq!(rows(header), row, "closed at {ppp}");
        let s = crate::pixels::device_scale(ppp);
        assert_eq!(rows(open), Some((22.0 * s).floor() as f32), "open at {ppp}");
        // Qt's whole pass of the pen: ⌊255 × ⌊256 × s⌋ / 256⌋ of 255 (K416)
        let whole = ((255.0 * (256.0 * s).floor() / 256.0).floor() / 255.0) as f32;
        assert_eq!(
            line.drawn_color(line.color, ppp, QT),
            egui::Color32::RED.gamma_multiply(whole)
        );
    }
    assert_eq!(drawn(title, header, 0.4), Some([8.0, 9.0, 44.0]));
    let check_box = (rect(24.0, 52.0, 57.0, 70.0), rect(0.0, 50.0, 60.0, 72.0));
    let radio = (rect(24.0, 80.0, 57.0, 98.0), rect(0.0, 78.0, 60.0, 100.0));
    for (ppp, row) in [
        (1.0, None),
        (0.9, Some(64.0)),
        (0.8, Some(57.0)),
        (0.75, None),
        (0.7, None),
        (0.6, None),
        (0.5, None),
    ] {
        let rows = |(text, widget)| drawn(text, widget, ppp).map(|[row, ..]| row);
        assert_eq!(rows(check_box), row, "check box at {ppp}");
        assert_eq!(rows(radio), None, "radio button at {ppp}");
    }
    assert_eq!(line.drawn_color(line.color, 1.0, QT), egui::Color32::RED);
}

/// Where the theme states no `layout.raster_rule` (adwaita's, every preset's but kde-breeze's),
/// the focus line is its own rectangle cut to the widget, as egui paints it, and its colour as
/// it is: at 0.8 not K417's one device row at alpha s.
#[test]
fn a_focus_line_is_its_own_rectangle_where_the_theme_states_no_raster_rule() {
    let adwaita = native_theme::Theme::preset(native_theme::Preset::Adwaita).resolve_current();
    let raster = adwaita.layout.raster_rule;
    assert_eq!(raster, None);
    let line = crate::FocusUnderline {
        color: egui::Color32::RED,
        width: 1.0,
        offset: 2.0,
        keyboard_only: true,
        timeout_ms: None,
    };
    let text = egui::Rect::from_min_max(egui::pos2(24.0, 52.0), egui::pos2(57.0, 70.0));
    let widget = egui::Rect::from_min_max(egui::pos2(0.0, 50.0), egui::pos2(60.0, 72.0));
    let own = egui::Rect::from_min_max(egui::pos2(23.5, 71.5), egui::pos2(57.5, 72.0));
    assert_eq!(
        crate::focus_underline_rect(text, &line, widget, 0.8, raster),
        Some(own)
    );
    assert_ne!(
        crate::focus_underline_rect(text, &line, widget, 0.8, QT),
        Some(own)
    );
    assert_eq!(
        line.drawn_color(line.color, 0.8, raster),
        egui::Color32::RED
    );
    assert_ne!(line.drawn_color(line.color, 0.8, QT), egui::Color32::RED);
}

/// The raster rule kde-breeze states, which the focus line tests above take.
const QT: Option<native_theme::RasterRule> = Some(native_theme::RasterRule::QtRaster);

/// `tested_by` names a clause §13's table defines: a test `T1` to `T18`, T1b, T10's T10b and
/// T10c, or one of the lettered clauses a test states — T4 (a)–(c), T6 (a)–(e), T8 (a)–(c),
/// T11 (a)–(d), T13 (a)–(d), T14 (a)–(d), T15 (a)–(c) and T18 (a)–(h); T6 (f), the
/// 0.8.3 spec's E2: a text style is drawn in a face of its own (`install_tests.rs`); and
/// T18 (i), its E13: the scroll bars as `native_scroll` draws them, and the wheel at a view's
/// end (`scroll/tests.rs`).
fn is_clause(s: &str) -> bool {
    const LETTERED: [(&str, &str); 8] = [
        ("T4", "abc"),
        ("T6", "abcdef"),
        ("T8", "abc"),
        ("T11", "abcd"),
        ("T13", "abcd"),
        ("T14", "abcd"),
        ("T15", "abc"),
        ("T18", "abcdefghi"),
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
        "T3(z)", "T13(q)", "T2(a)", "T19", "T0", "T5b", "T18(j)", "t6(d)", "T6(d) ",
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

/// What a row or a group of the verdict UNMAPPABLE lacks: its sub-tag and its upstream change.
fn unmappable_problems(home: &str, table: &toml::Table) -> Vec<String> {
    const SUB_TAGS: [&str; 4] = [
        "egui-limited",
        "widgets-crate",
        "source-void",
        "source-side gap",
    ];
    let mut problems = Vec::new();
    match table.get("sub_tag").and_then(toml::Value::as_str) {
        Some(tag) if SUB_TAGS.contains(&tag) => {}
        other => problems.push(format!("{home}: sub_tag {other:?}")),
    }
    if !table
        .get("upstream")
        .and_then(toml::Value::as_str)
        .is_some_and(|u| !u.trim().is_empty())
    {
        problems.push(format!(
            "{home}: an unmappable row names its upstream change"
        ));
    }
    problems
}

/// The homes a list of `table` names, each a non-empty string, `None` where `key` is no such
/// list or an empty one.
fn named_homes<'a>(table: &'a toml::Table, key: &str) -> Option<Vec<&'a str>> {
    let list = table.get(key)?.as_array()?;
    let homes: Vec<&str> = list
        .iter()
        .filter_map(toml::Value::as_str)
        .filter(|home| !home.trim().is_empty())
        .collect();
    (!homes.is_empty() && homes.len() == list.len()).then_some(homes)
}

/// The shape of the `[[groups]]` of homes no row holds (`mapping.toml`'s head): the patterns of
/// its homes, each pattern in one group, and what becomes of them, DERIVED with the clause that
/// tests it or UNMAPPABLE with its sub-tag and upstream change. A home the build writes has a
/// row with its sinks, so a group has none (`contract::t2` splices its homes).
#[test]
fn every_group_of_homes_is_well_formed() {
    let manifest = manifest();
    let groups = manifest
        .get("groups")
        .and_then(toml::Value::as_array)
        .map_or(&[][..], Vec::as_slice);
    assert!(!groups.is_empty(), "mapping.toml has no groups");
    let keys = [
        "homes",
        "verdict",
        "tested_by",
        "sub_tag",
        "upstream",
        "note",
    ];
    let mut problems = Vec::new();
    let mut named: BTreeSet<&str> = BTreeSet::new();
    for (n, group) in groups.iter().enumerate() {
        let Some(group) = group.as_table() else {
            problems.push(format!("group {n}: not a table"));
            continue;
        };
        let Some(homes) = named_homes(group, "homes") else {
            problems.push(format!("group {n}: homes is a non-empty list of patterns"));
            continue;
        };
        let name = format!("group {n} ({})", homes.join(", "));
        for home in homes {
            if !named.insert(home) {
                problems.push(format!("{name}: {home} is a pattern twice"));
            }
        }
        for (key, value) in group {
            if !keys.contains(&key.as_str()) {
                problems.push(format!("{name}: group key {key}"));
            } else if key != "homes" && !value.as_str().is_some_and(|v| !v.trim().is_empty()) {
                problems.push(format!("{name}: {key} is a non-empty string"));
            }
        }
        match group.get("verdict").and_then(toml::Value::as_str) {
            Some("unmappable") => {
                problems.extend(unmappable_problems(&name, group));
                if group.contains_key("tested_by") {
                    problems.push(format!("{name}: tested_by on an unmappable group"));
                }
            }
            Some("derived") => {
                match group.get("tested_by").and_then(toml::Value::as_str) {
                    Some(clause) if is_clause(clause) => {}
                    other => problems.push(format!("{name}: tested_by {other:?} names no clause")),
                }
                for key in ["sub_tag", "upstream"] {
                    if group.contains_key(key) {
                        problems.push(format!("{name}: {key} on a derived group"));
                    }
                }
            }
            other => problems.push(format!("{name}: verdict {other:?}")),
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// §13 T3, by home (the 0.8.0 spec §11 item 4): every row's home lies in one of §5's groups, a
/// home beside it (`also`) has no row of its own, and each row has the schema's shape (§13.1).
/// That every home a bundled preset states is held, and every row's key is a home of the model,
/// `contract::homes` walks from the model itself.
#[test]
fn every_row_is_well_formed() -> Result<(), Box<dyn std::error::Error>> {
    let manifest = manifest();

    let mut problems: Vec<String> = Vec::new();
    let keys: BTreeSet<&str> = manifest
        .keys()
        .map(String::as_str)
        .filter(|k| !["unwritten", "groups"].contains(k))
        .collect();
    let mut beside: BTreeSet<&str> = BTreeSet::new();
    for key in &keys {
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
    let presets: BTreeSet<&str> = native_theme::Preset::ALL
        .iter()
        .map(|p| p.as_str())
        .collect();
    let verdicts = ["direct", "scoped", "derived", "unmappable"];
    let sink_keys = ["path", "scope", "variant", "surface", "leaf", "when"];
    let row_keys = [
        "leaf",
        "only_on",
        "not_on",
        "also",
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
        // the 0.8.0 model alone, whose note says so and why.
        let model_only = !row.contains_key("leaf");
        let noted = row
            .get("note")
            .and_then(toml::Value::as_str)
            .is_some_and(|n| n.starts_with("a home of the 0.8.0 model alone: "));
        if model_only != noted {
            problems.push(format!(
                "{home}: a row has no leaf exactly where its note says why no 0.7.2 field is at \
                 the home"
            ));
        }
        if row.contains_key("also") {
            match named_homes(row, "also") {
                Some(homes) => {
                    for other in homes {
                        if keys.contains(other) || !beside.insert(other) {
                            problems.push(format!("{home}: also {other}, which another row holds"));
                        }
                    }
                }
                None => problems.push(format!("{home}: also is a non-empty list of homes")),
            }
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
            problems.extend(unmappable_problems(home, row));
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
/// the rows of the homes of the 0.8.0 model alone (no `leaf`), the homes the 0.8.0 build reads not UNMAPPABLE (the text area's,
/// the size bounds, the other coincidence rows, the menu bar's fill, its titles' corners, the open combo
/// box's outline width and the hovered open combo box's fill and outline colour, egui-limited), and the
/// sub-tags, each count as the assertions below and `mapping.md`'s totals hold it (no
/// source-side gap; the twenty widget text families DERIVED since the atlas draws each in a face
/// of its own, E2,
/// the text area's egui-limited as its sizes are; the
/// expander's shadows widgets-crate since the widget casts them, M5 B8; the ten widget parts'
/// shadows egui-limited, as egui's widgets cast none; the slider knob's scoped, as the slider's
/// scope draws them round egui's; the card's, the three panel parts' and the
/// menu panel's shadows DERIVED, as the frames and the popup shadow draw a stated drop layer);
/// the resting
/// slider knob's fill is widgets-crate once its hovered and pressed copies, which rule 0 leaves
/// egui's own, are gone (EM6); the tool bar separator's fill and width are scoped, the toolbar
/// scope's line where the bar draws none (kde-more.md K239, K951); the caret's blink time-out is
/// DERIVED once the plugin draws the blink that ends (K3), and so is the way in of a focus ring's
/// edges. The `[[groups]]` of homes no row holds
/// are not counted. Read through the typed reader.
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
        [29, 3, 56, 22],
        [8, 76, 53, 101],
        [15, 150, 46, 94],
        [3, 87, 63, 85],
        [5, 39, 56, 69],
        [0, 98, 39, 52],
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
    assert_eq!(tags.get("source-side gap").copied(), None);
    assert_eq!(tags.get("widgets-crate").copied(), Some(312));
    assert_eq!(tags.get("egui-limited").copied(), Some(109));
    assert_eq!(
        tags.get("source-void").copied(),
        Some(2),
        "two rows are source-void: layout.border_opacity, already folded into every border \
         colour, and typography.font_whole_pixels, which the model applies to every font size"
    );
}

/// A verdict as `mapping.toml` spells it.
fn spelling(verdict: Verdict) -> &'static str {
    match verdict {
        Verdict::Direct => "direct",
        Verdict::Scoped => "scoped",
        Verdict::Derived => "derived",
        Verdict::Unmappable => "unmappable",
    }
}

/// The typed reader carries every key of every row and of every group, as the raw table T3
/// validated states it. The destructurings name every field, so a field added to `Row`, `Sink`
/// or `Group` without a check fails to compile here.
#[test]
fn the_typed_reader_matches_the_raw_table() {
    let raw = manifest();
    let typed = Manifest::load();
    assert_eq!(
        typed.rows.len() + 2,
        raw.len(),
        "every key but [unwritten] and [[groups]] is a row"
    );
    let raw_groups = raw
        .get("groups")
        .and_then(toml::Value::as_array)
        .map_or(&[][..], Vec::as_slice);
    assert!(!raw_groups.is_empty(), "mapping.toml has no groups");
    assert_eq!(raw_groups.len(), typed.groups.len());
    for (
        raw_group,
        Group {
            patterns,
            verdict,
            tested_by,
            sub_tag,
            upstream,
            note,
        },
    ) in raw_groups.iter().zip(&typed.groups)
    {
        let text = |key: &str| raw_group.get(key).and_then(toml::Value::as_str);
        let homes = raw_group
            .as_table()
            .and_then(|group| named_homes(group, "homes"))
            .unwrap_or_default();
        assert_eq!(homes, *patterns);
        assert_eq!(text("verdict"), Some(spelling(*verdict)), "{homes:?}");
        assert_eq!(text("tested_by"), tested_by.as_deref(), "{homes:?}");
        assert_eq!(text("sub_tag"), sub_tag.as_deref(), "{homes:?}");
        assert_eq!(text("upstream"), upstream.as_deref(), "{homes:?}");
        assert_eq!(text("note"), note.as_deref(), "{homes:?}");
    }
    for (
        home,
        Row {
            leaves,
            only_on,
            not_on,
            also,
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
        assert_eq!(texts("also"), *also, "{home}");
        assert_eq!(text("verdict"), Some(spelling(*verdict)), "{home}");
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
/// `Disabled`; for `SelectedDisabled` the checkbox's and the radio's `Selected` cell, and every other role's
/// `Disabled` cell, which it shares but for the tool button's fade.
pub(crate) fn built_from(role: Role, variant: RoleVariant) -> Option<RoleVariant> {
    match variant {
        RoleVariant::Selected | RoleVariant::Disabled => Some(RoleVariant::Normal),
        RoleVariant::SelectedDisabled if matches!(role, Role::Checkbox | Role::Radio) => {
            Some(RoleVariant::Selected)
        }
        RoleVariant::SelectedDisabled => Some(RoleVariant::Disabled),
        _ => None,
    }
}

/// Whether §6 writes `path` in the cell (`role`, `variant`) with no manifest row.
pub(crate) fn no_row_write(role: Role, variant: RoleVariant, path: &str) -> bool {
    (role == Role::Expander
            && variant == RoleVariant::Normal
            && (path == "visuals.widgets.inactive.weak_bg_fill"
                || path == "visuals.widgets.open.weak_bg_fill"))
        // the header draws no outline: every interactive entry's stroke width is 0, whatever the
        // theme states (`style::roles::expander`, egui strokes the header alone)
        || (role == Role::Expander
            && variant == RoleVariant::Normal
            && [
                "visuals.widgets.inactive.bg_stroke.width",
                "visuals.widgets.hovered.bg_stroke.width",
                "visuals.widgets.active.bg_stroke.width",
                "visuals.widgets.open.bg_stroke.width",
            ]
            .contains(&path))
        || (role == Role::Menu
            && variant == RoleVariant::Normal
            && MENU_STYLE_PATHS.iter().any(|p| covers(p, path)))
        // §2 *Unstated sizes*: an unstated row height writes egui's own `interact_size.y`
        // (`style::roles::row_height`), so these cells never carry the base style's.
        || (matches!(role, Role::Menu | Role::List | Role::Toolbar)
            && variant == RoleVariant::Normal
            && path == "spacing.interact_size.y")
        // the 0.8.3 spec's E3: a drop-down's rows have no margin (`style::roles::combo_box_list`)
        || (role == Role::ComboBoxList
            && variant == RoleVariant::Normal
            && path == "spacing.item_spacing.y")
        // 0.8.0 spec §10, rule 0: the status bar's cell writes its hovered and pressed text colour
        // egui's own, its label having no state homes, so it never carries the base style's
        || (role == Role::StatusBar
            && variant == RoleVariant::Normal
            && (path == "visuals.widgets.hovered.fg_stroke.color"
                || path == "visuals.widgets.active.fg_stroke.color"))
        // the slider's number is a button whose text has no line spacing, whatever the theme
        // states of the body's (`style::roles::slider`)
        || (role == Role::Slider
            && variant == RoleVariant::Normal
            && path == "spacing.extra_text_line_spacing")
}

/// The homes the table of homes (`native-theme/tests/next_homes.toml`, removed at the 0.8.0
/// cut) named only in its rows written by hand (`hand = true`), which serialise no leaf of the
/// 0.7.2 `ResolvedTheme`, so no row here holds them: each with the 0.7.2 field it stood for.
pub(crate) const HAND_ONLY: [(&str, &str); 8] = [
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
/// reason; showcase-support's `the_model_only_homes_are_named_once_and_listed` holds them).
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
