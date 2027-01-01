//! §13 T3 (converse coverage), §5.7's totals and the typed reader of `mapping.toml`.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "a test fails by panicking"
)]

use std::collections::{BTreeMap, BTreeSet};

use crate::mapping_doc::{GROUPS, Manifest, Row, Sink, Verdict, group_of, manifest};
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
    assert_eq!(MODEL_ONLY.len(), 580, "the homes of the 0.8.0 model alone");
    assert_eq!(
        homes.len(),
        1232,
        "HOMES and MODEL_ONLY name each home once"
    );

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
    let presets: BTreeSet<&str> = native_theme::Preset::ALL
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
/// the rows of [`MODEL_ONLY`], the homes the 0.8.0 build reads not UNMAPPABLE (the text area's,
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
/// DERIVED once the plugin draws the blink that ends (K3). Read through the typed reader.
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
        [29, 3, 55, 21],
        [8, 76, 53, 95],
        [15, 150, 46, 94],
        [3, 87, 63, 81],
        [5, 39, 54, 68],
        [0, 98, 39, 50],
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
    assert_eq!(tags.get("widgets-crate").copied(), Some(302));
    assert_eq!(tags.get("egui-limited").copied(), Some(105));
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
/// the nine it writes that no bundled preset stated before 0.8.3 (the disabled push button's,
/// check box's and text field's outline, which kde-breeze states since, kde.md B13 and B14; the
/// disabled tool button's capsule, the dragged splitter), so that a preset stating one is
/// mapped; the fifteen T10c found moved once T2 dropped the resting outline widths' and fills'
/// hovered and pressed sinks (the hovered and pressed outline widths of the
/// push button, focus ring included, the check box, the combo box, the text field and the
/// segmented control, the checked box's hovered and pressed fill, the pressed list row's and
/// sidebar item's fill); and the open combo box's outline width, which a stated open outline
/// states with its colour and the build reads not (unmappable); and the twenty-two that bundled
/// presets state and the build reads outside the atlas (EM5): the flat button's hovered, pressed
/// and focused fill, label and outline, which `flat_button` lays over a scope's visuals,
/// and the mixed check box's fill, outline and dash at rest, hovered and pressed, which
/// `mixed_checkbox` lays (each `tested_by` T18 (a), no atlas cell holding it); and the text
/// field's hovered and pressed text colour, which its cell writes; and the twenty-six more the
/// atlas reads that bundled presets state (EM5's measurement): the disabled primary button's
/// fill and label, the check box's pressed fill and outline, the checked box's hovered and
/// pressed outline, the checked disabled box's mark and label, the pressed fill of the combo
/// box, the expander header, the segmented control, the slider knob, the switch track and the
/// tab, the pressed outline of the combo box, the text field and the segmented control, the
/// segmented control's hovered outline, the menu item's hovered outline width, the hovered and
/// pressed outline widths of the tab and the tool button, and the scroll bar thumb's corners;
/// with the tab's hovered and pressed outline colour, which no bundled preset states, but which
/// a probe of the outline width states with it; and the six homes adwaita states that
/// native-theme-egui-widgets draws (M5 B8): the expander frame's fill, the segments' own
/// corners and the segmented control's track padding on each side, unmappable widgets-crate,
/// as no egui `Style` field holds them; and the menu item's resting shortcut colour, which
/// kde-breeze states since 0.8.1 and the menu's cell writes; and the six of a tool button's
/// padding and its resting line: the padding and the line's width, which the toolbar's cell
/// writes into its `button_padding` by the pair rule (§5 intro), and the line's colour,
/// widgets-crate; and the three marks kde-breeze states since 0.8.3 (K36, K37, K42), the
/// check, the half-checked mark and the arrow, which native-theme-egui-widgets draws
/// (`marks::shape`, the 0.8.3 spec's E12), unmappable widgets-crate; and the seven of a slider's
/// tick mark it draws (`Slider::ticks`, `RangeSlider::ticks`, E6): its fill at rest, passed,
/// disabled and both, its width and its margin on each side of a horizontal rail, unmappable
/// widgets-crate, egui drawing no tick marks, with the three of the E10 batch: the margin on
/// each side of a vertical rail (`Slider::vertical`) and the length of marks above the rail
/// alone, and the four of the handle's space, the knob's margin on each side (kde-more.md
/// K130); and the twenty-five of a popup's frame and the
/// drop-down's open list the 0.8.3 spec's E3 reads (`Role::Menu`'s and `Role::ComboBoxList`'s
/// cells, `combo_height`, the grace time): the menu panel's line, colour and width, the list's
/// fill, line, corners, shadows and padding on each side, the current row's fill, line and
/// corners hovered and pressed, the rows' padding on each side, the rows the list shows, and
/// the reshow window; the fifteen of the scroll bars (the 0.8.3 spec's E13): the three
/// switches of a view's ends and edges, the handle's curve in egui's highlight, and what
/// `native_scroll` draws, the handle's lines, its fill with the pointer on the bar, its fades
/// and the line beside the content; the eighteen of the radio button that `Role::Radio`'s
/// cells read by state (the 0.8.3 spec's E11), as the check box's; and the seven of a drop-down
/// of colours, its box and its rows, unmappable widgets-crate, egui having none; and the five a
/// disabled view, a short header, a submenu, an Enter in an open list and a row's image take,
/// unmappable, read by the companion crate and the showcase; and the two of a tool bar's
/// separator, its fill and its width, scoped, the toolbar scope's line where the bar draws none
/// (kde-more.md K239, K951); and the window's tools area's fill, scoped, the top panel's under a bar that
/// paints none (datums-decision §16.4); and the resting
/// tab's line, whose width a tab's padding counts and whose colour egui cannot draw apart from
/// the selected tab's; and the eighteen of a side bar's rows (the 0.8.3 spec's E22, K167): their
/// margin, padding, least height and corners at rest, the hovered outline, the selected fill
/// without the focus, the icon's size, inset and room, the gap to the text and between rows,
/// unmappable widgets-crate, egui having no such rows; and the six of the lines round a slider's
/// rail and its value (kde.md B1, B2) and the two of a progress bar's fill's own line (B3),
/// unmappable widgets-crate, egui's Slider and ProgressBar drawing none; and the four of a tool
/// button's margin (kde-more.md K149) and the four of a drop-down's round its frame (K250, K254),
/// unmappable widgets-crate, egui's button and drop-down having none; and whether a dialog's
/// header and footer count from the panel's outer edge (K255) and the room a text-only tool
/// button keeps beside its label (K258), unmappable widgets-crate; and the sixteen of the frame
/// round a focused view's current item, its line, width, fill, corners and margin on each side,
/// enabled and disabled (K267, K275), unmappable widgets-crate, egui having no current item
/// apart from its focus; and the nine of inline code's box and colour (`rich_text.code`,
/// `rich_text.code_label.color`), direct, the base style's `visuals.code`; and the slider rail's
/// radius (`slider.track(NONE).corners`), scoped; and a table's grid width and its header's
/// line width (K818), scoped, egui_extras' own where unstated; and the six of a check box's
/// and a radio button's row (K824), scoped; and the eighteen 0.8.4 reads for egui's own widgets
/// (its plan's unit E2), scoped: the resting flat button's outline stated as none, the disabled
/// drop-down's outline, the selected tab's outline hovered, pressed and disabled, a disabled tab
/// bar's fills and labels, and a drop zone's line and fill (`drop_zone`); and the eight widths of
/// a check box's mark by state (backlog 6081), the checked box's and the hovered and pressed ones
/// in its cells, the mixed box's laid by `mixed_checkbox`, which no bundled preset states; and
/// those of 0.8.4's unit K6: the strip a splitter is taken hold of in, scoped, the width a scroll
/// bar's groove is painted in, derived, and unmappable a drop-down row's icon, a number field's
/// two buttons in a row, where a dialog, a title's menu and a drop-down's list stand, a menu's own
/// marks (widgets-crate), where a window's title stands, a side bar's width, a search match, a
/// misspelled word, a tooltip's glide and the mark on a splitter's handle (egui-limited); and the
/// thirteen small parts of its unit K1, unmappable widgets-crate: the bar beside a selected row,
/// item or entry, a slider's dot, a dialog's button row, a drop-down's own chevron and its box, an
/// expander's own arrow and its box, the lines between two segments, under the chosen one, between
/// two tabs and along a tab bar; the margin and padding of a drop-down's row, derived; and the
/// thirty-four of 0.8.4's unit B2: what shows a scroll bar, derived, and unmappable (widgets-crate)
/// a dialog's own buttons, their row and its texts' place, a menu's and a drop-down row's mark, a
/// drop-down's greatest height, a spinner's greatest size and its line's, and the margins a tab's
/// and a segment's box is drawn by; and the six of a slider's handle's outline by state, scoped;
/// and the six fills of a hovered, pressed and focused text field and text area, derived; and the
/// four widths of a scroll bar and its handle under the pointer, derived; and the fill of a
/// drop-down's chosen row, scoped; and the two of a slider's least thickness, scoped; and the fill
/// of a scroll bar's groove under the pointer and its transition, derived; and the two of 0.8.4's
/// GN-92, unmappable: from when the tooltips' reshow window counts, and which lines a dialog
/// draws; and the six distances of a scroll handle from the view's edge, derived; and the focus
/// ring's coming and going, derived. Each row has no `leaf` and notes why.
const MODEL_ONLY: &[&str] = &[
    // how the focus ring comes and goes
    "focus_ring.exit_transition",
    "focus_ring.transition",
    // how far a scroll bar's handle stands from the view's edge
    "scrollbar.thumb(HOVER|HOVER_WITHIN; orientation=Horizontal).margin.bottom",
    "scrollbar.thumb(HOVER|HOVER_WITHIN; orientation=Vertical).margin.left",
    "scrollbar.thumb(HOVER|HOVER_WITHIN; orientation=Vertical).margin.right",
    "scrollbar.thumb(NONE; orientation=Horizontal).margin.bottom",
    "scrollbar.thumb(NONE; orientation=Vertical).margin.left",
    "scrollbar.thumb(NONE; orientation=Vertical).margin.right",
    "scrollbar.track(HOVER_WITHIN).fill",
    "scrollbar.track(NONE).transition",
    "scrollbar.thumb(HOVER|HOVER_WITHIN; orientation=Horizontal).min_size[1]",
    "scrollbar.thumb(HOVER|HOVER_WITHIN; orientation=Vertical).min_size[0]",
    "scrollbar.track(HOVER|HOVER_WITHIN; orientation=Horizontal).min_size[1]",
    "scrollbar.track(HOVER|HOVER_WITHIN; orientation=Vertical).min_size[0]",
    "input.field(FOCUSED).fill",
    "input.field(HOVER).fill",
    "input.field(PRESSED).fill",
    "text_area.field(FOCUSED).fill",
    "text_area.field(HOVER).fill",
    "text_area.field(PRESSED).fill",
    "button.body(DISABLED).stroke.color",
    "button.body(DISABLED).stroke.width",
    "button.body(FOCUS_VISIBLE).stroke.width",
    "button.body(FOCUS_VISIBLE; variant=Flat).stroke.color",
    "button.body(FOCUS_VISIBLE; variant=Flat).stroke.width",
    "button.body(HOVER).stroke.width",
    "button.body(HOVER; variant=Flat).fill",
    "button.body(HOVER; variant=Flat).stroke.color",
    "button.body(HOVER; variant=Flat).stroke.width",
    "button.body(NONE; variant=Flat).stroke.color",
    "button.body(NONE; variant=Flat).stroke.width",
    "button.body(PRESSED).stroke.width",
    "button.body(PRESSED; variant=Flat).fill",
    "button.body(PRESSED; variant=Flat).stroke.color",
    "button.body(PRESSED; variant=Flat).stroke.width",
    "button.label(HOVER; variant=Flat).color",
    "button.label(PRESSED; variant=Flat).color",
    "button.body(DISABLED; variant=Primary).fill",
    "button.label(DISABLED; variant=Primary).color",
    "checkbox.checkmark(DISABLED).color",
    "checkbox.checkmark(DISABLED|CHECKED).color",
    "checkbox.indicator(HOVER|CHECKED).stroke.width",
    "checkbox.indicator(PRESSED).fill",
    "checkbox.indicator(PRESSED).stroke.color",
    "checkbox.indicator(PRESSED|CHECKED).stroke.color",
    "checkbox.indicator(PRESSED|CHECKED).stroke.width",
    "checkbox.label(DISABLED|CHECKED).color",
    "combo_box.field(DISABLED).stroke.color",
    "combo_box.field(DISABLED).stroke.width",
    "combo_box.field(PRESSED).fill",
    "combo_box.field(PRESSED).stroke.color",
    "expander.header(PRESSED).fill",
    "input.field(DISABLED).stroke.color",
    "input.field(DISABLED).stroke.width",
    "input.field(PRESSED).stroke.color",
    "list.drop_indicator(NONE).stroke.color",
    "list.drop_indicator(NONE).stroke.width",
    "list.row(DROP_TARGET).fill",
    "menu.item(HOVER).stroke.width",
    "menu.shortcut(NONE).color",
    "scrollbar.thumb(NONE).corners",
    "layout.overscroll",
    "layout.scroll_chaining",
    "layout.scroll_edge_fade",
    "scrollbar.idle_line_weight",
    "scrollbar.thumb(HOVER).stroke.color",
    "scrollbar.thumb(HOVER_WITHIN).fill",
    "scrollbar.thumb(NONE).fades",
    "scrollbar.thumb(NONE).shadows",
    "scrollbar.thumb(NONE).stroke.color",
    "scrollbar.thumb(NONE).stroke.width",
    "scrollbar.thumb(NONE).transition",
    "scrollbar.thumb(NONE; orientation=Horizontal).margin.left",
    "scrollbar.thumb(NONE; orientation=Horizontal).margin.right",
    "scrollbar.thumb(NONE; orientation=Vertical).margin.bottom",
    "scrollbar.thumb(NONE; orientation=Vertical).margin.top",
    "scrollbar.thumb(UNFOCUSED_VIEW).stroke.color",
    "scrollbar.track(NONE; orientation=Horizontal).margin.left",
    "scrollbar.track(NONE; orientation=Horizontal).margin.right",
    "scrollbar.track(NONE; orientation=Horizontal).padding.left",
    "scrollbar.track(NONE; orientation=Horizontal).padding.right",
    "scrollbar.track(NONE; orientation=Horizontal).stroke.color",
    "scrollbar.track(NONE; orientation=Horizontal).stroke.width",
    "scrollbar.track(NONE; orientation=Vertical).margin.bottom",
    "scrollbar.track(NONE; orientation=Vertical).margin.top",
    "scrollbar.track(NONE; orientation=Vertical).padding.bottom",
    "scrollbar.track(NONE; orientation=Vertical).padding.top",
    "scrollbar.track(NONE; orientation=Vertical).stroke.color",
    "scrollbar.track(NONE; orientation=Vertical).stroke.width",
    "segmented_control.label(DISABLED).color",
    "segmented_control.label(DISABLED|SELECTED).color",
    "segmented_control.segment(DISABLED).fill",
    "segmented_control.segment(DISABLED).stroke.color",
    "segmented_control.segment(DISABLED|SELECTED).fill",
    "segmented_control.segment(DISABLED|SELECTED).stroke.color",
    "segmented_control.segment(FOCUS_VISIBLE).stroke.color",
    "segmented_control.segment(NONE).fill",
    "segmented_control.segment(NONE).shadows",
    "segmented_control.segment(NONE).stroke.color",
    "segmented_control.segment(NONE).stroke.width",
    "segmented_control.segment(SELECTED).stroke.color",
    "segmented_control.segment_at_least_square",
    "segmented_control.segment_gap",
    "segmented_control.separator(DISABLED).fill",
    "segmented_control.track(DISABLED).fill",
    "segmented_control.track(DISABLED).stroke.color",
    "switch.thumb(DISABLED).stroke.color",
    "switch.thumb(FOCUS_VISIBLE).stroke.color",
    "switch.thumb(HOVER).stroke.color",
    "switch.track(FOCUS_VISIBLE).stroke.color",
    "switch.track(HOVER).stroke.color",
    "segmented_control.segment(HOVER).stroke.color",
    "segmented_control.segment(PRESSED).fill",
    "segmented_control.segment(PRESSED).stroke.color",
    "slider.thumb(NONE).shadows",
    "slider.thumb(PRESSED).fill",
    "switch.slide_fill",
    "switch.thumb(NONE).shadows",
    "switch.thumb(NONE).transition",
    "switch.track(NONE).transition",
    "switch.track(PRESSED).fill",
    "tab.bar(DISABLED).fill",
    "tab.label(DISABLED).color",
    "tab.label(DISABLED|SELECTED).color",
    "tab.tab(DISABLED).fill",
    "tab.tab(DISABLED|SELECTED).fill",
    "tab.tab(DISABLED|SELECTED).stroke.color",
    "tab.tab(DISABLED|SELECTED).stroke.width",
    "tab.tab(HOVER).stroke.color",
    "tab.tab(HOVER).stroke.width",
    "tab.tab(HOVER|SELECTED).stroke.color",
    "tab.tab(HOVER|SELECTED).stroke.width",
    "tab.tab(PRESSED).fill",
    "tab.tab(PRESSED).stroke.color",
    "tab.tab(PRESSED).stroke.width",
    "tab.tab(PRESSED|SELECTED).stroke.color",
    "tab.tab(PRESSED|SELECTED).stroke.width",
    "toolbar.button(HOVER).stroke.width",
    "toolbar.button(PRESSED).stroke.width",
    "checkbox.checkmark(CHECKED).stroke_width",
    "checkbox.checkmark(HOVER).color",
    "checkbox.checkmark(HOVER).stroke_width",
    "checkbox.checkmark(HOVER|CHECKED).stroke_width",
    "checkbox.checkmark(HOVER|INDETERMINATE).color",
    "checkbox.checkmark(HOVER|INDETERMINATE).stroke_width",
    "checkbox.checkmark(INDETERMINATE).color",
    "checkbox.checkmark(INDETERMINATE).stroke_width",
    "checkbox.checkmark(PRESSED).color",
    "checkbox.checkmark(PRESSED).stroke_width",
    "checkbox.checkmark(PRESSED|CHECKED).stroke_width",
    "checkbox.checkmark(PRESSED|INDETERMINATE).color",
    "checkbox.checkmark(PRESSED|INDETERMINATE).stroke_width",
    "checkbox.indicator(CHECKED).stroke.width",
    "checkbox.indicator(HOVER|INDETERMINATE).fill",
    "checkbox.indicator(HOVER|INDETERMINATE).stroke.color",
    "checkbox.indicator(HOVER|INDETERMINATE).stroke.width",
    "checkbox.indicator(INDETERMINATE).fill",
    "checkbox.indicator(INDETERMINATE).stroke.color",
    "checkbox.indicator(INDETERMINATE).stroke.width",
    "checkbox.indicator(PRESSED|INDETERMINATE).fill",
    "checkbox.indicator(PRESSED|INDETERMINATE).stroke.color",
    "checkbox.indicator(PRESSED|INDETERMINATE).stroke.width",
    "checkbox.indicator(DISABLED).stroke.color",
    "checkbox.indicator(DISABLED).stroke.width",
    "checkbox.indicator(DISABLED|CHECKED).stroke.color",
    "checkbox.indicator(DISABLED|CHECKED).stroke.width",
    "checkbox.indicator(HOVER).stroke.width",
    "checkbox.indicator(HOVER|CHECKED).fill",
    "checkbox.indicator(PRESSED).stroke.width",
    "checkbox.indicator(PRESSED|CHECKED).fill",
    "radio.dot(DISABLED|CHECKED).fill",
    "radio.dot(HOVER|CHECKED).fill",
    "radio.dot(PRESSED|CHECKED).fill",
    "radio.indicator(CHECKED).stroke.width",
    "radio.indicator(DISABLED).stroke.color",
    "radio.indicator(DISABLED).stroke.width",
    "radio.indicator(DISABLED|CHECKED).stroke.color",
    "radio.indicator(DISABLED|CHECKED).stroke.width",
    "radio.indicator(HOVER).stroke.width",
    "radio.indicator(HOVER|CHECKED).fill",
    "radio.indicator(HOVER|CHECKED).stroke.width",
    "radio.indicator(PRESSED).fill",
    "radio.indicator(PRESSED).stroke.color",
    "radio.indicator(PRESSED).stroke.width",
    "radio.indicator(PRESSED|CHECKED).fill",
    "radio.indicator(PRESSED|CHECKED).stroke.color",
    "radio.indicator(PRESSED|CHECKED).stroke.width",
    "radio.label(DISABLED|CHECKED).color",
    "combo_box.field(HOVER).stroke.width",
    "combo_box.field(OPEN).stroke.width",
    "combo_box.field(PRESSED).stroke.width",
    "combo_box.label(HOVER).color",
    "combo_box.label(PRESSED).color",
    "expander.header_label(HOVER).color",
    "expander.header_label(PRESSED).color",
    "input.field(HOVER).stroke.width",
    "input.field(PRESSED).stroke.width",
    "input.text(HOVER).color",
    "input.text(PRESSED).color",
    "list.highlight(PRESSED).fill",
    "segmented_control.label(HOVER).color",
    "segmented_control.label(PRESSED).color",
    "segmented_control.segment(HOVER).stroke.width",
    "segmented_control.segment(PRESSED).stroke.width",
    "sidebar.item(PRESSED).fill",
    "sidebar.item_label(HOVER).color",
    "sidebar.item_label(PRESSED).color",
    "splitter.handle(PRESSED).fill",
    "tab.label(PRESSED).color",
    "toolbar.button(DISABLED).corners",
    "toolbar.button(DISABLED).fill",
    "toolbar.button(NONE).corners",
    "toolbar.button(NONE).fill",
    "toolbar.button(NONE).padding.bottom",
    "toolbar.button(NONE).padding.left",
    "toolbar.button(NONE).padding.right",
    "toolbar.button(NONE).padding.top",
    "toolbar.button(NONE).stroke.color",
    "toolbar.button(NONE).stroke.width",
    "toolbar.button_label(DISABLED).color",
    "toolbar.button_label(HOVER).color",
    "toolbar.button_label(PRESSED).color",
    "toolbar.button_label_spaces",
    "toolbar.button_focus",
    "toolbar.separator(NONE).fill",
    "toolbar.separator(NONE).min_size[0]",
    "expander.container(NONE).fill",
    "segmented_control.segment(NONE).corners",
    "segmented_control.track(NONE).padding.bottom",
    "segmented_control.track(NONE).padding.left",
    "segmented_control.track(NONE).padding.right",
    "segmented_control.track(NONE).padding.top",
    "marks.arrow",
    "marks.check",
    "marks.mixed",
    "slider.tick(CHECKED).fill",
    "slider.tick(DISABLED).fill",
    "slider.tick(DISABLED|CHECKED).fill",
    "slider.tick(NONE).fill",
    "slider.tick(NONE).min_size[0]",
    "slider.tick(NONE; orientation=Horizontal).margin.bottom",
    "slider.tick(NONE; orientation=Horizontal).margin.top",
    "slider.tick(NONE; orientation=Vertical).margin.left",
    "slider.tick(NONE; orientation=Vertical).margin.right",
    "slider.tick_length_above_only",
    "slider.thumb(NONE).margin.top",
    "slider.thumb(NONE).margin.right",
    "slider.thumb(NONE).margin.bottom",
    "slider.thumb(NONE).margin.left",
    "menu.panel(NONE).stroke.color",
    "menu.panel(NONE).stroke.width",
    "combo_box.item(HOVER).corners",
    "combo_box.item(HOVER).fill",
    "combo_box.item(HOVER).stroke.color",
    "combo_box.item(HOVER).stroke.width",
    "combo_box.item(HOVER|PRESSED).corners",
    "combo_box.item(HOVER|PRESSED).fill",
    "combo_box.item(HOVER|PRESSED).stroke.color",
    "combo_box.item(HOVER|PRESSED).stroke.width",
    "combo_box.item(NONE).margin.bottom",
    "combo_box.item(NONE).margin.left",
    "combo_box.item(NONE).margin.right",
    "combo_box.item(NONE).margin.top",
    "combo_box.item(NONE).padding.bottom",
    "combo_box.item(NONE).padding.left",
    "combo_box.item(NONE).padding.right",
    "combo_box.item(NONE).padding.top",
    "combo_box.item(SELECTED).fill",
    "combo_box.item_label(SELECTED).color",
    "combo_box.list(NONE).corners",
    "combo_box.list(NONE).fill",
    "combo_box.list(NONE).padding.bottom",
    "combo_box.list(NONE).padding.left",
    "combo_box.list(NONE).padding.right",
    "combo_box.list(NONE).padding.top",
    "combo_box.list(NONE).shadows",
    "combo_box.list(NONE).stroke.color",
    "combo_box.list(NONE).stroke.width",
    "combo_box.max_rows",
    "combo_box.row_padding.bottom",
    "combo_box.row_padding.left",
    "combo_box.row_padding.right",
    "combo_box.row_padding.top",
    // the drop-down of colours, drawn by the widgets crate's `ComboBox`
    "combo_box.swatch.dark_text_above",
    "combo_box.swatch.field_inset",
    "combo_box.swatch.highlight_margin",
    "combo_box.swatch.max_rows",
    "combo_box.swatch.radius",
    "combo_box.swatch.row_inset",
    "combo_box.swatch.text_inset",
    "timings.tooltip_reshow_ms",
    // E3: what the menu's rows, the submenu and the tooltip read, drawn by the widgets crate's
    // `menu` and the connector's `native_tooltip`
    "menu.arrow_column",
    "menu.check_column",
    "menu.check_style",
    "menu.item(NONE).margin.bottom",
    "menu.item(NONE).margin.top",
    "menu.label_inset",
    "menu.section",
    "menu.section_label.color",
    "menu.section_label.family",
    "menu.section_label.size_px",
    "menu.section_label.style",
    "menu.section_label.weight",
    "menu.separator(NONE).margin.bottom",
    "menu.separator(NONE).margin.left",
    "menu.separator(NONE).margin.right",
    "menu.separator(NONE).margin.top",
    "menu.separator(NONE).min_size[1]",
    "menu.shortcut(DISABLED).color",
    "menu.shortcut(HOVER).color",
    "menu.shortcut(PRESSED).color",
    "menu.submenu_arrow(DISABLED).color",
    "menu.submenu_arrow(NONE).color",
    "menu.submenu_arrow(NONE).size",
    "menu.submenu_arrow(NONE).stroke_width",
    "menu.submenu_arrow(PRESSED).color",
    "menu.submenu_offset",
    "timings.menu_hover_open_ms",
    "timings.menu_hover_close_ms",
    "timings.tooltip_hide_ms",
    "timings.tooltip_hide_per_char",
    "timings.tooltip_linger_ms",
    "timings.tooltip_reshow_delay_ms",
    "timings.tooltip_reshow_from",
    // E21: what the widgets crate's busy progress bar reads
    "progress_bar.fill(INDETERMINATE).corners",
    "progress_bar.fill(INDETERMINATE).fill",
    "progress_bar.fill(INDETERMINATE).stroke.color",
    "progress_bar.fill(INDETERMINATE).stroke.width",
    "progress_bar.indeterminate_period_ms",
    "progress_bar.indeterminate_stripes.color",
    "progress_bar.indeterminate_stripes.disabled_color",
    "progress_bar.indeterminate_stripes.width",
    // and its text beside the groove
    "progress_bar.label(DISABLED).color",
    "progress_bar.label(NONE).color",
    "progress_bar.label(NONE).size_px",
    "progress_bar.label_end_inset",
    "progress_bar.label_gap",
    "spinner.disabled_color",
    "spinner.fade",
    "spinner.icon_sizes",
    "spinner.kind",
    "spinner.period_ms",
    "spinner.room",
    // 0.8.4: the spinner's arc, ring and wheel, the busy bar's moving fill, a popover's arrow
    // and the size a dialog grows from
    "spinner.arc_motion",
    "spinner.ignores_motion",
    "spinner.ring_color",
    "spinner.spokes",
    "progress_bar.busy_motion",
    "popover.arrow.fill",
    "popover.arrow.min_size[0]",
    "popover.arrow.min_size[1]",
    "popover.arrow.stroke.color",
    "popover.arrow.stroke.width",
    "dialog.entrance_scale",
    // 0.8.3: a body's own line box (S §3.1) and the title's, which egui cannot take apart
    "typography.body.line_height",
    "window.title(normal).line_height",
    // K914 (core round 66): the title bar's own line
    "window.title_bar(normal).stroke.width",
    "window.title_bar(normal).stroke.color",
    "window.tools_area(normal).fill",
    // E7: a table's grid and stripes
    "list.grid_shown",
    "list.grid_color_disabled",
    // K256: where a table's grid and rows end
    "list.grid_line_after_last_column",
    "list.rows_end_at_last_column",
    "list.header_rest(NONE).fill",
    "list.item_icon(NONE).opacity",
    "list.alternate_rows",
    // K267: the frame round a focused view's current item, its line, fill, corners and place;
    // K275 (1), (5): a disabled current item's
    "list.item_focus(FOCUSED).stroke.color",
    "list.item_focus(FOCUSED).stroke.width",
    "list.item_focus(FOCUSED).fill",
    "list.item_focus(FOCUSED).corners",
    "list.item_focus(FOCUSED).margin.bottom",
    "list.item_focus(FOCUSED).margin.left",
    "list.item_focus(FOCUSED).margin.right",
    "list.item_focus(FOCUSED).margin.top",
    "list.item_focus(FOCUSED|DISABLED).stroke.color",
    "list.item_focus(FOCUSED|DISABLED).stroke.width",
    "list.item_focus(FOCUSED|DISABLED).fill",
    "list.item_focus(FOCUSED|DISABLED).corners",
    "list.item_focus(FOCUSED|DISABLED).margin.bottom",
    "list.item_focus(FOCUSED|DISABLED).margin.left",
    "list.item_focus(FOCUSED|DISABLED).margin.right",
    "list.item_focus(FOCUSED|DISABLED).margin.top",
    // E16: how long egui's own fades last
    "motion_tokens.fast.duration_ms",
    // how the popups come in and vanish
    "menu.panel(NONE).transition",
    "menu.exit_transition",
    "popover.entrance_scale",
    "popover.panel.transition",
    "popover.exit_transition",
    "tooltip.panel.transition",
    "tooltip.exit_transition",
    "combo_box.list(NONE).transition",
    "combo_box.list_exit_transition",
    "combo_box.list_enter_reaches_parent",
    // and what the widgets crate's dialog reads
    "dialog.area_line",
    "dialog.area_line_placement",
    "dialog.button_icons",
    "dialog.close_button",
    "dialog.entrance_distance",
    "dialog.entrance_fade_transition",
    "dialog.entrance_transition",
    "dialog.exit_transition",
    "dialog.footer_padding",
    "dialog.header_footer_from_outer_edge",
    "dialog.header_padding",
    "dialog.width_from_content",
    "dialog.window_margin",
    // E22: the group box
    "group_box.container(NONE).corners",
    "group_box.container(NONE).fill",
    "group_box.container(NONE).padding.bottom",
    "group_box.container(NONE).padding.left",
    "group_box.container(NONE).padding.right",
    "group_box.container(NONE).padding.top",
    "group_box.container(NONE).shadows",
    "group_box.container(NONE).stroke.color",
    "group_box.container(NONE).stroke.width",
    "group_box.title(NONE).color",
    "group_box.title(NONE).family",
    "group_box.title(NONE).size_px",
    "group_box.title(NONE).style",
    "group_box.title(NONE).weight",
    "group_box.title_align",
    "group_box.title_padding",
    // backlog 5481: inline code's box and colour (`rich_text`, core round 50)
    "rich_text.code.corners",
    "rich_text.code.fill",
    "rich_text.code.padding.bottom",
    "rich_text.code.padding.left",
    "rich_text.code.padding.right",
    "rich_text.code.padding.top",
    "rich_text.code.stroke.color",
    "rich_text.code.stroke.width",
    "rich_text.code_label.color",
    // E15: the caret's width, the hinting and the line under composed text
    "caret.width",
    "typography.composition_underline",
    "typography.rendering.hinting",
    // how a glyph's coverage becomes its alpha
    "typography.rendering.coverage",
    // the resting tab's line and its colour (a tab's size counts the selected tab's line, S §2)
    "tab.tab(NONE).stroke.color",
    "tab.tab(NONE).stroke.width",
    // E22: the side bar's rows (K167)
    "sidebar.icon_inset",
    "sidebar.icon_room",
    "sidebar.icon_text_gap",
    "sidebar.item(HOVER).stroke.color",
    "sidebar.item(HOVER).stroke.width",
    "sidebar.item(NONE).corners",
    "sidebar.item(NONE).margin.bottom",
    "sidebar.item(NONE).margin.left",
    "sidebar.item(NONE).margin.right",
    "sidebar.item(NONE).margin.top",
    "sidebar.item(NONE).min_size[1]",
    "sidebar.item(NONE).padding.bottom",
    "sidebar.item(NONE).padding.left",
    "sidebar.item(NONE).padding.right",
    "sidebar.item(NONE).padding.top",
    "sidebar.item(SELECTED|UNFOCUSED_VIEW).fill",
    "sidebar.item_gap",
    "sidebar.item_icon(NONE).size",
    // the lines round a slider's rail and its value (kde.md B1, B2; kde-more.md K215), and a
    // progress bar's fill's own (B3)
    "progress_bar.fill(NONE).stroke.color",
    "progress_bar.fill(NONE).stroke.width",
    "slider.active_track(DISABLED).stroke.color",
    "slider.active_track(NONE).stroke.color",
    "slider.active_track(NONE).stroke.width",
    "slider.track(DISABLED).stroke.color",
    "slider.track(NONE).stroke.color",
    "slider.track(NONE).stroke.width",
    // the rail's radius, egui's own where unstated (the sweep of 2026-12-24)
    "slider.track(NONE).corners",
    // the handle's outline by state, its width and a disabled one's colour
    "slider.thumb(DISABLED).stroke.color",
    "slider.thumb(DISABLED).stroke.width",
    "slider.thumb(FOCUSED).stroke.width",
    "slider.thumb(HOVER).stroke.width",
    "slider.thumb(HOVER|FOCUSED).stroke.width",
    "slider.thumb(PRESSED).stroke.width",
    // the least thickness of the whole slider, which the ring round it clears
    "slider.container(NONE; orientation=Horizontal).min_size[1]",
    "slider.container(NONE; orientation=Vertical).min_size[0]",
    // a drop-down's margin round its frame (kde-more.md K250, K254)
    "combo_box.field(NONE).margin.bottom",
    "combo_box.field(NONE).margin.left",
    "combo_box.field(NONE).margin.right",
    "combo_box.field(NONE).margin.top",
    // a push button's margin round its frame, inside its box (kde-more.md K180, K261, K262)
    "button.body(NONE).margin.bottom",
    "button.body(NONE).margin.left",
    "button.body(NONE).margin.right",
    "button.body(NONE).margin.top",
    // a tool button's margin round its box (kde-more.md K149)
    "toolbar.button(NONE).margin.bottom",
    "toolbar.button(NONE).margin.left",
    "toolbar.button(NONE).margin.right",
    "toolbar.button(NONE).margin.top",
    // a field's own line box, the font height Qt lays its text at (kde-more.md K174, K253)
    "input.text(NONE).line_height",
    // a text area's own line box, the text line Qt lays its blocks at (kde-more.md K174)
    "text_area.text(NONE).line_height",
    // a tab label's own line box, which with its padding gives the tab's height (kde-more.md
    // K182, K252)
    "tab.label(NONE).line_height",
    // a table's grid line width, the line between two titles and the line under the header
    // (kde.md B22, kde-more.md K818)
    "list.grid_width",
    // 0.8.4, K6: the strip a splitter is taken hold of in, where a dialog and a window's title
    // stand, how wide a side bar is, the icon of a drop-down's row, a search match, a misspelled
    // word, a tooltip's way to the next control, and a number field's two buttons in a row
    "input.step_button(NONE).fill",
    "input.step_button(NONE).stroke.color",
    "input.step_button(NONE).stroke.width",
    "input.step_buttons",
    // the width a scroll bar's groove is painted in
    "scrollbar.track_painted_width",
    "colors.find_highlight",
    "colors.spelling_error",
    "tooltip.glides",
    "window.title_place",
    "combo_box.item_icon(NONE).opacity",
    "combo_box.item_icon(NONE).size",
    "combo_box.item_icon_room",
    "combo_box.item_icon_text_gap",
    "dialog.placement",
    "sidebar.width",
    "splitter.grab_width",
    "list.header_separator(NONE).min_size[0]",
    "list.header(NONE).stroke.width",
    "list.header(NONE).stroke.color",
    // the space between a status bar's adjacent items (kde-more.md K811)
    "status_bar.item_gap",
    // a menu-bar title's text at rest
    "menu_bar.item_label(NONE).color",
    // a check box's and a radio button's row: the container's least height and its padding
    // round the label's line (kde-more.md K824)
    "checkbox.container(NONE).min_size[1]",
    "checkbox.container(NONE).padding.top",
    "checkbox.container(NONE).padding.bottom",
    "radio.container(NONE).min_size[1]",
    "radio.container(NONE).padding.top",
    "radio.container(NONE).padding.bottom",
    // a menu bar title's line under the pointer and open, where a rule states it (audit row 12)
    "menu_bar.item(HOVER).stroke.color",
    "menu_bar.item(HOVER).stroke.width",
    "menu_bar.item(OPEN).stroke.color",
    "menu_bar.item(OPEN).stroke.width",
    // a menu bar title's corners
    "menu_bar.item(NONE).corners",
    // where a menu bar title's menu opens
    "menu_bar.menu_offset",
    // the marks a menu draws in shapes of its own
    "menu.check_shape",
    "menu.submenu_arrow_shape",
    // the box behind an editable drop-down's arrow
    "combo_box.edit_arrow_area(NONE).fill",
    // a drop-down's list's room round its field
    "combo_box.edit_list_as_plain",
    "combo_box.list(NONE).margin.bottom",
    "combo_box.list(NONE).margin.left",
    "combo_box.list(NONE).margin.right",
    "combo_box.list(NONE).margin.top",
    // the mark in the middle of a splitter's handle
    "splitter.grip(NONE).corners",
    "splitter.grip(NONE).fill",
    "splitter.grip(NONE).min_size[0]",
    "splitter.grip(NONE).min_size[1]",
    // the small parts a widget draws beside, in or under its box
    "combo_box.arrow_area(NONE).fill",
    "combo_box.chevron_shape",
    "combo_box.selection_indicator(SELECTED).fill",
    "dialog.button_row.fill",
    "expander.arrow_button(NONE).fill",
    "expander.arrow_shape",
    "list.selection_indicator(SELECTED).fill",
    "segmented_control.indicator(SELECTED).fill",
    "segmented_control.separator(NONE).min_size[1]",
    "sidebar.selection_indicator(SELECTED).fill",
    "slider.thumb_dot(NONE).fill",
    "tab.bar(NONE).stroke.color",
    "tab.separator(NONE).fill",
    // 0.8.4, B2: a dialog's own buttons, their row and where its texts stand
    "dialog.button.corners",
    "dialog.button.fill",
    "dialog.button.min_size[0]",
    "dialog.button.min_size[1]",
    "dialog.button.padding.bottom",
    "dialog.button.padding.left",
    "dialog.button.padding.right",
    "dialog.button.padding.top",
    "dialog.button.shadows",
    "dialog.button.stroke.color",
    "dialog.button.stroke.width",
    "dialog.button_row_most",
    "dialog.button_row_shares",
    "dialog.button_stack_gap",
    "dialog.text_align",
    // a menu's mark that stands alone, and the chosen row's of a drop-down, with its list's height
    "menu.check(NONE).color",
    "menu.check(NONE).size",
    "menu.check(NONE).stroke_width",
    "combo_box.item_check(NONE).color",
    "combo_box.item_check(NONE).size",
    "combo_box.item_check(NONE).stroke_width",
    "combo_box.item_check_place",
    "combo_box.list(NONE).max_size[1]",
    // what shows a bar over the content
    "scrollbar.reveal",
    // a spinner's greatest size and its line's
    "spinner.max_diameter",
    "spinner.stroke_scales",
    // where a tab's and a segment's box is drawn
    "segmented_control.segment(NONE).margin.bottom",
    "segmented_control.segment(NONE).margin.left",
    "segmented_control.segment(NONE).margin.right",
    "segmented_control.segment(NONE).margin.top",
    "tab.tab(NONE).margin.bottom",
    "tab.tab(NONE).margin.left",
    "tab.tab(NONE).margin.right",
    "tab.tab(NONE).margin.top",
];
