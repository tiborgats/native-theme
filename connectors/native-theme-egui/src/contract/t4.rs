//! §13 T4 on the 0.8.0 build: a hostile theme builds with every value finite and survives
//! egui's own disable assert. A value that is not finite reaches no builder by a public route —
//! a patch leaves it out (`ResolvedTheme::apply_patch`) and a resolve emits none (0.8.0 spec §1,
//! §6 step 3) — so the hostile themes are every bundled preset in both schemes at the extreme text
//! scales (`ThemeContext::with_text_scale` clamps to `0.5..=4.0`) and with every length a patch
//! states at either bound ([`BOUNDS`]): `0.0`, and `f32::MAX`, finite, so a patch takes it, the
//! real overflow case (brief-EM A5).

use std::collections::BTreeSet;
use std::sync::Arc;

use native_theme::{Preset, ResolvedTheme, ThemeContext, ThemePatch};
use serde_json::{Map, Value, json};

use super::{Combination, Native, at_home, number_at, pair_of};
use crate::convert;
use crate::mapping_doc::{Manifest, Row, Verdict, surface_by_key};
use crate::style_diff::{Location, all_frames, all_styles, self_equal};
use crate::{NativeThemeUiExt, Note, Role, RoleVariant, ThemeAtlas};

/// The two bounds of a length (brief-EM A5).
const BOUNDS: [f32; 2] = [0.0, f32::MAX];

/// The text scales a context clamps to (`ThemeContext::with_text_scale`).
const TEXT_SCALES: [f32; 2] = [0.5, 4.0];

/// The kind of a widget's part, as its patch spells it (`PartPatch`, `TextPatch`, `IconPatch`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Part,
    Text,
    Icon,
}

impl Kind {
    const ALL: [Self; 3] = [Self::Part, Self::Text, Self::Icon];

    /// The properties of the kind that are lengths and nothing else, which the bound states on
    /// every part of the kind, stated by the theme or not.
    fn whole(self, v: f32) -> Vec<(&'static str, Value)> {
        let sides = json!({ "top": v, "right": v, "bottom": v, "left": v });
        match self {
            Self::Part => vec![
                ("padding", sides.clone()),
                ("margin", sides),
                ("min_size", json!([v, v])),
                ("max_size", json!([v, v])),
                ("corners", json!(v)),
            ],
            Self::Text => vec![
                ("size_px", json!(v)),
                ("line_height", json!(v)),
                ("letter_spacing", json!(v)),
            ],
            Self::Icon => vec![("size", json!(v)), ("stroke_width", json!(v))],
        }
    }

    /// The properties of the kind whose every number is a length (a stroke's widths, a focus
    /// indicator's offset and widths, the corner radii, a shadow's offsets, blur and spread, a
    /// text decoration's thickness), set at the bound where the theme states them.
    fn compound(self) -> &'static [&'static str] {
        match self {
            Self::Part => &["stroke", "focus", "corners", "shadows"],
            Self::Text => &["optical_size", "decoration"],
            Self::Icon => &[],
        }
    }
}

/// `v` with every number in it set to `to`, but for what is no length, a whole number (a count of
/// milliseconds) and a `transition`; and every `null` (an unstated optional, which a patch leaves
/// out) dropped.
fn numbers_at(v: &Value, to: f32) -> Value {
    match v {
        Value::Number(n) if n.is_f64() => json!(to),
        Value::Array(a) => Value::Array(a.iter().map(|x| numbers_at(x, to)).collect()),
        Value::Object(o) => Value::Object(
            o.iter()
                .filter(|(_, x)| !x.is_null())
                .map(|(k, x)| match k.as_str() {
                    "transition" | "exit_transition" => (k.clone(), x.clone()),
                    _ => (k.clone(), numbers_at(x, to)),
                })
                .collect(),
        ),
        other => other.clone(),
    }
}

/// `props` — a part's properties as the resolved theme serialises them — with every length of
/// `kind` at `v`, and, where `whole`, the lengths of [`Kind::whole`] it leaves unstated stated.
/// The text style's `defined_size` is the size it was defined in, which `size_px` replaces
/// (0.8.0 spec §7), and its `centre_baseline` the face's, which a change of face or size clears
/// (`TextStyle::centre_baseline`): no patch states either.
fn at_bound(props: &Map<String, Value>, kind: Kind, v: f32, whole: bool) -> Map<String, Value> {
    let lengths = kind.whole(v);
    let mut out = Map::new();
    for (k, x) in props {
        if k == "defined_size" || k == "centre_baseline" || x.is_null() {
            continue;
        }
        let x = if let Some((_, at)) = lengths.iter().find(|(name, _)| name == k) {
            at.clone()
        } else if kind.compound().contains(&k.as_str()) {
            numbers_at(x, v)
        } else {
            x.clone()
        };
        out.insert(k.clone(), x);
    }
    if whole {
        for (k, x) in lengths {
            out.entry(k.to_owned()).or_insert(x);
        }
    }
    out
}

/// `widgets` as a patch's `[widgets]` section, parsed by the strict path (`from_toml`).
fn patch_of(widgets: Map<String, Value>) -> Result<ThemePatch, String> {
    let root = super::t2::to_toml(&json!({ "widgets": widgets }))?;
    let text = toml::to_string(&root).map_err(|e| e.to_string())?;
    ThemePatch::from_toml(&text).map_err(|e| format!("{e:?}"))
}

/// Whether a patch takes `entry` as widget `widget`'s.
fn takes(widget: &str, entry: Value) -> bool {
    let mut widgets = Map::new();
    widgets.insert(widget.to_owned(), entry);
    patch_of(widgets).is_ok()
}

/// The kind of `widget`'s `part`, by the one patch of a length that a patch takes for it; a
/// ruled part's patch is a rule's, a static part's its own table. `None` where no kind's patch
/// is taken: a field of a table that is no part (`dialog.area_line`, a stroke;
/// `combo_box.row_padding`, four sides).
fn kind_of(widget: &str, part: &str, ruled: bool) -> Result<Option<Kind>, String> {
    let kinds: Vec<Kind> = Kind::ALL
        .into_iter()
        .filter(|kind| {
            let probe: Map<String, Value> = kind
                .whole(0.0)
                .into_iter()
                .take(1)
                .map(|(k, x)| (k.to_owned(), x))
                .collect();
            let table = json!({ part: probe });
            takes(
                widget,
                if ruled {
                    json!({ "rules": [table] })
                } else {
                    table
                },
            )
        })
        .collect();
    match kinds.as_slice() {
        [] => Ok(None),
        [one] => Ok(Some(*one)),
        other => Err(format!("`{widget}.{part}`: {other:?} patches take it")),
    }
}

/// One part of a widget a patch has a section for, in a resolved theme's serialised form.
struct Part<'a> {
    widget: &'a str,
    name: &'a str,
    /// A ruled part's form holds its `base` and `rules`; a static part's is its properties.
    ruled: bool,
    kind: Kind,
    form: &'a Map<String, Value>,
}

/// A widget's name and its fields, in a resolved theme's serialised form.
type Widget<'a> = (&'a str, &'a Map<String, Value>);

/// The widgets of `json` (a resolved theme's serialised form) a patch has a section for, each
/// with its fields.
fn widgets(json: &Value) -> Result<Vec<Widget<'_>>, String> {
    let theme = json.as_object().ok_or("the resolved theme is no table")?;
    Ok(theme
        .iter()
        .filter_map(|(widget, entry)| Some((widget.as_str(), entry.as_object()?)))
        .filter(|(widget, _)| takes(widget, json!({})))
        .collect())
}

/// Every part of every widget of [`widgets`].
fn parts(json: &Value) -> Result<Vec<Part<'_>>, String> {
    let mut out = Vec::new();
    for (widget, fields) in widgets(json)? {
        for (name, x) in fields {
            if let Value::Object(form) = x {
                let ruled = form.contains_key("base");
                let Some(kind) = kind_of(widget, name, ruled)? else {
                    continue;
                };
                out.push(Part {
                    widget,
                    name,
                    ruled,
                    kind,
                    form,
                });
            }
        }
    }
    Ok(out)
}

/// The patch that states every length of `r` a patch states at `v`: each widget's metric a patch
/// takes at both bounds (an opacity it takes not at `f32::MAX`); every part of a static widget
/// with its lengths at `v`; and per ruled part a rule with no selector stating every length of
/// its base at `v`, then a copy of each of its rules, its selector kept, with the lengths it
/// states at `v`. A patch's rules come after the preset's in order, so every state keeps its
/// colours and reads its lengths at `v`.
fn bound_patch(r: &ResolvedTheme, v: f32) -> Result<ThemePatch, String> {
    let json = native_theme_showcase_support::values::theme_json(r)?;
    let mut out: Map<String, Value> = Map::new();
    let mut rules: Map<String, Value> = Map::new();
    for (widget, fields) in widgets(&json)? {
        let mut metrics = Map::new();
        for (field, x) in fields {
            if x.as_number().is_some_and(serde_json::Number::is_f64)
                && BOUNDS
                    .iter()
                    .all(|b| takes(widget, json!({ field.clone(): b })))
            {
                metrics.insert(field.clone(), json!(v));
            } else if x.as_object().is_some_and(|o| !o.contains_key("base"))
                && kind_of(widget, field, false)?.is_none()
                && BOUNDS
                    .iter()
                    .all(|b| takes(widget, json!({ field.clone(): numbers_at(x, *b) })))
            {
                metrics.insert(field.clone(), numbers_at(x, v));
            }
        }
        out.insert(widget.to_owned(), Value::Object(metrics));
    }
    for part in parts(&json)? {
        let (widget, name, kind) = (part.widget, part.name, part.kind);
        let entry = out
            .get_mut(widget)
            .and_then(Value::as_object_mut)
            .ok_or_else(|| format!("`{widget}`: no section"))?;
        if !part.ruled {
            entry.insert(
                name.to_owned(),
                Value::Object(at_bound(part.form, kind, v, true)),
            );
            continue;
        }
        let base = part
            .form
            .get("base")
            .and_then(Value::as_object)
            .ok_or_else(|| format!("`{widget}.{name}`: a base that is no table"))?;
        let mut copies = vec![json!({ name: at_bound(base, kind, v, true) })];
        for rule in part
            .form
            .get("rules")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let rule = rule
                .as_object()
                .ok_or_else(|| format!("`{widget}.{name}`: a rule that is no table"))?;
            let mut copy = Map::new();
            for (key, y) in rule {
                let y = match (key == name, y.as_object()) {
                    (true, Some(props)) => Value::Object(at_bound(props, kind, v, false)),
                    _ => y.clone(),
                };
                copy.insert(key.clone(), y);
            }
            copies.push(Value::Object(copy));
        }
        if let Value::Array(all) = rules
            .entry(widget.to_owned())
            .or_insert_with(|| Value::Array(Vec::new()))
        {
            all.extend(copies);
        }
    }
    for (widget, all) in rules {
        if let Some(entry) = out.get_mut(&widget).and_then(Value::as_object_mut) {
            entry.insert("rules".to_owned(), all);
        }
    }
    patch_of(out)
}

/// The four contexts a pair is built from (`pair`), at the text scale `scale`.
fn contexts(scale: f32) -> [ThemeContext; 4] {
    [
        ThemeContext::light(),
        ThemeContext::light().with_window_active(false),
        ThemeContext::dark(),
        ThemeContext::dark().with_window_active(false),
    ]
    .map(|ctx| ctx.with_text_scale(scale))
}

/// One hostile theme of one preset: what makes it hostile, the bound its lengths are at (`None`
/// at a text scale), and its pair.
struct Case {
    what: String,
    bound: Option<f32>,
    pair: [Combination; 2],
}

/// The preset's own pair, and its hostile cases: at each text scale, and with every length at
/// each bound.
fn cases(preset: Preset) -> Result<([Combination; 2], Vec<Case>), Box<dyn std::error::Error>> {
    let key = preset.as_str();
    let theme = native_theme::Theme::preset(preset);
    let own = pair_of(key, contexts(1.0).map(|ctx| Box::new(theme.resolve(&ctx))))?;
    let mut out = Vec::new();
    for scale in TEXT_SCALES {
        out.push(Case {
            what: format!("{key} at text scale {scale}"),
            bound: None,
            pair: pair_of(
                key,
                contexts(scale).map(|ctx| Box::new(theme.resolve(&ctx))),
            )?,
        });
    }
    for v in BOUNDS {
        let mut themes = contexts(1.0).map(|ctx| Box::new(theme.resolve(&ctx)));
        for r in &mut themes {
            let patch = bound_patch(r, v)?;
            r.apply_patch(&patch);
        }
        out.push(Case {
            what: format!("{key} with every length at {v}"),
            bound: Some(v),
            pair: pair_of(key, themes)?,
        });
    }
    Ok((own, out))
}

/// Whether `debug`, a value's `Debug` text, shows an `f32` that is not finite: `Debug` prints
/// one as `inf`, `-inf` or `NaN`, each a word of its own.
fn shows_non_finite(debug: &str) -> bool {
    debug
        .split(|c: char| !c.is_ascii_alphanumeric())
        .any(|word| word == "inf" || word == "NaN")
}

/// Every value of every produced `Style` and `Frame` is finite. `Style` and `Frame` derive
/// `Debug` down to every field (`egui/src/style.rs`, `epaint/src/frame.rs`), so their `Debug`
/// text shows each `f32` ([`shows_non_finite`]); an overflow to `±∞` is caught as a `NaN` is.
/// And each equals itself: a `NaN` in a scalar field makes a value unequal to itself, and one
/// in a `Vec2` panics inside `Style`'s derived `PartialEq` (`egui/src/style.rs:241`) through
/// `Vec2::eq`'s debug assert (`emath/src/vec2.rs:349-359`) — either way the test fails, the
/// panic naming the vectors rather than the location.
fn finite_everywhere(atlas: &ThemeAtlas, ctx: &str) -> Vec<String> {
    let mut out = Vec::new();
    for (loc, s) in all_styles(atlas) {
        if !self_equal(&*s) {
            out.push(format!("{ctx}: {loc:?} is not equal to itself"));
        }
        if shows_non_finite(&format!("{:?}", *s)) {
            out.push(format!("{ctx}: {loc:?} holds a value that is not finite"));
        }
    }
    for (loc, fr) in all_frames(atlas) {
        if !self_equal(&fr) {
            out.push(format!("{ctx}: {loc:?} is not equal to itself"));
        }
        if shows_non_finite(&format!("{fr:?}")) {
            out.push(format!("{ctx}: {loc:?} holds a value that is not finite"));
        }
    }
    out
}

/// What the per-call functions build from `case`'s themes is finite as [`finite_everywhere`]
/// holds the atlas: the flat button and the mixed check box laid over their scope's `Normal`
/// cell (`flat_button`, `mixed_checkbox`), and the single- and the multi-line
/// field's frame drawn in the `Role::Input` scope (`input_frame`,
/// `text_area_frame`); a frame refused as `Unmapped` builds nothing to check. Returns the
/// findings and how many frames were built.
fn per_call_finite(case: &Case) -> (Vec<String>, usize) {
    let mut out = Vec::new();
    let mut built = 0_usize;
    let ctx = egui::Context::default();
    if let Some(first) = case.pair.first() {
        first.atlas.install(&ctx);
    }
    for c in &case.pair {
        let at = format!("{} [{}]", case.what, c.label());
        let mut check = |what: &str, debug: String, equal: bool| {
            if !equal {
                out.push(format!("{at}: {what} is not equal to itself"));
            }
            if shows_non_finite(&debug) {
                out.push(format!("{at}: {what} holds a value that is not finite"));
            }
        };
        let mut flat = c.cell(Role::Button, RoleVariant::Normal).visuals.clone();
        let _notes = crate::flat_button(&c.resolved, c.scheme, &mut flat);
        check("flat_button", format!("{flat:?}"), self_equal(&flat));
        let mut mixed = c.cell(Role::Checkbox, RoleVariant::Normal).visuals.clone();
        let _notes = crate::mixed_checkbox(&c.resolved, c.scheme, &mut mixed);
        check("mixed_checkbox", format!("{mixed:?}"), self_equal(&mixed));
        ctx.set_theme(c.scheme);
        let mut frames = Vec::new();
        let _ = crate::install_tests::pass(&ctx, egui::RawInput::default(), |ui| {
            ui.native_scope(Role::Input, RoleVariant::Normal, |ui| {
                let id = egui::Id::unique("t4-field");
                frames.push(("input_frame", crate::input_frame(ui, id, &c.resolved).ok()));
                frames.push((
                    "text_area_frame",
                    crate::text_area_frame(ui, id, &c.resolved)
                        .ok()
                        .map(|(frame, _)| frame),
                ));
            });
        });
        for (what, frame) in frames {
            if let Some(frame) = frame {
                built += 1;
                check(what, format!("{frame:?}"), self_equal(&frame));
            }
        }
    }
    (out, built)
}

fn note_set(notes: &[Note]) -> BTreeSet<String> {
    notes.iter().map(|n| format!("{n:?}")).collect()
}

/// What §7.2's emission rule predicts for the rows whose home `case` holds otherwise than `own`
/// does, in either scheme: `ValueSanitised` and `ValueSaturated` only — the two kinds a hostile
/// value causes —, at the home, for a row the build reads (one with sinks that is not
/// `unmappable`): a text size that is not a positive normal `f32` sanitised (§8.5), a length an
/// `i8` margin takes saturated (§6.17). And what it takes away: the preset's own `Unmapped` of a
/// line whose sides `case` holds alike ([`sides_met`]).
fn predicted(m: &Manifest, own: &[Combination; 2], case: &[Combination; 2]) -> Prediction {
    let mut out = Prediction::default();
    for (home, row) in &m.rows {
        if sides_met(home, own, case) {
            let path: &'static str = home.clone().leak();
            out.replaced
                .insert(format!("{:?}", Note::Unmapped { path }));
        }
        if row.verdict == Verdict::Unmappable || row.sinks.is_empty() {
            continue;
        }
        if home.ends_with(".shadows") {
            predict_shadow(home, own, case, &mut out);
            continue;
        }
        let text_size = row
            .sinks
            .iter()
            .any(|s| s.path.starts_with("text_styles[") || s.path.starts_with("override_font_id"));
        let i8_sink = row.sinks.iter().any(|s| {
            s.path.contains("inner_margin.")
                || s.path.starts_with("spacing.window_margin.")
                || s.path.starts_with("spacing.menu_margin.")
                || s.path.starts_with("visuals.table.cell_margin.")
                || s.path.starts_with("visuals.code.margin.")
        });
        for (a, b) in own.iter().zip(case) {
            let (Ok(before), Ok(Native::Number(v))) = (at_home(a, home), at_home(b, home)) else {
                continue;
            };
            if before == Native::Number(v) {
                continue;
            }
            let path: &'static str = home.clone().leak();
            if text_size && !(v.is_normal() && v > 0.0) {
                out.notes
                    .insert(format!("{:?}", Note::ValueSanitised { path }));
            }
            if i8_sink && crate::style::saturates_i8(v) {
                out.notes
                    .insert(format!("{:?}", Note::ValueSaturated { path }));
            }
            if outer_side_overflows(b, home, v) {
                out.notes
                    .insert(format!("{:?}", Note::ValueSanitised { path }));
            }
        }
        if lines_saturate(home, row, case) {
            let path: &'static str = home.clone().leak();
            out.notes
                .insert(format!("{:?}", Note::ValueSaturated { path }));
        }
    }
    out
}

/// Whether `home` is the width of a line whose sides differ in `own`, in either scheme, and in
/// `case` in neither: four sides of width 0 are one line of width 0, whatever their paints
/// (`Stroke::prevailing`), which one `egui::Stroke` holds.
fn sides_met(home: &str, own: &[Combination; 2], case: &[Combination; 2]) -> bool {
    let differ = |c: &Combination| {
        super::part_of(c, home).ok().flatten().is_some_and(|part| {
            matches!(part.stroke.prevailing(), native_theme::Stroke::Complex(_))
        })
    };
    home.ends_with(".stroke.width") && own.iter().any(differ) && !case.iter().any(differ)
}

/// Whether `home` is a side of a drop-down row's padding, `padding` in `c`, which the open list
/// takes together with the row's margin (`mapping::build::outer_sides`), and the two have no
/// finite sum.
fn outer_side_overflows(c: &Combination, home: &str, padding: f32) -> bool {
    c.resolved.combo_box.row_padding.is_none()
        && home
            .strip_prefix("combo_box.item(NONE).padding.")
            .and_then(|side| {
                number_at(c, &format!("combo_box.item(NONE).margin.{side}"))
                    .ok()
                    .flatten()
            })
            .is_some_and(|margin| !(margin + padding).is_finite())
}

/// Whether `row`, at `home`, is the line width of a surface or of a popup's own panel whose sides
/// the install plugin draws, and a side's line beside its padding in the frame's margin is more
/// than an `i8` holds (`style::frames::hold_lines`, which reports it at that width's home).
fn lines_saturate(home: &str, row: &Row, case: &[Combination; 2]) -> bool {
    use crate::shadow::carrier::{Part, sided};
    let drawn = row.sinks.iter().any(|s| {
        let surface = s.surface.as_deref().map(surface_by_key);
        let popup =
            s.when.is_none() && matches!(s.scope.as_deref(), Some("menu" | "combo_box.list"));
        (s.path == "stroke.width" && surface.is_some_and(Part::lines_drawn))
            || (s.path == "visuals.window_stroke.width" && popup)
    });
    let Some(part_home) = home.strip_suffix(".stroke.width").filter(|_| drawn) else {
        return false;
    };
    case.iter().any(|c| {
        let Some(part) = super::part_of(c, home).ok().flatten().filter(sided) else {
            return false;
        };
        ["top", "right", "bottom", "left"]
            .into_iter()
            .zip(crate::edge_strokes_of(&part))
            .any(|(side, line)| {
                let padding = number_at(c, &format!("{part_home}.padding.{side}"));
                padding
                    .ok()
                    .flatten()
                    .zip(line)
                    .is_some_and(|(padding, line)| {
                        let padding = f32::from(convert::i8_from_f32_saturating(padding));
                        crate::style::saturates_i8(padding + line.width)
                    })
            })
    })
}

/// What [`predicted`] says of a hostile theme: the notes its values give, and the preset's own
/// notes at homes the theme holds otherwise, which it no longer gives unless predicted again.
#[derive(Default)]
struct Prediction {
    notes: BTreeSet<String>,
    replaced: BTreeSet<String>,
}

/// §7.2's rule for a drop shadow (`style::base::DropShadow`) since the 0.8.3 spec's E10: the
/// carrier saturates what its fields cannot hold without a note, as the install plugin draws the
/// whole list, so where `home`'s shadows differ from `own`'s, the preset's own saturation note
/// there is no longer given and none is predicted.
fn predict_shadow(
    home: &str,
    own: &[Combination; 2],
    case: &[Combination; 2],
    out: &mut Prediction,
) {
    let path: &'static str = home.to_owned().leak();
    let shadows = |c: &Combination| {
        super::part_of(c, home)
            .ok()
            .flatten()
            .and_then(|part| part.shadows)
    };
    for (a, b) in own.iter().zip(case) {
        if shadows(a) != shadows(b) {
            out.replaced
                .insert(format!("{:?}", Note::ValueSaturated { path }));
        }
    }
}

/// T4 (a): every hostile theme builds, every value finite ([`finite_everywhere`]), and reports
/// exactly the notes its values predict: the preset's own notes, and [`predicted`]'s; where every
/// length is at `f32::MAX`, a further frame shared by two paths (`Note::FramePathShared`) aside,
/// which lengths made alike may give.
#[test]
fn t4a_hostile_themes_build_finite_and_report_exactly_the_predicted_notes()
-> Result<(), Box<dyn std::error::Error>> {
    let m = Manifest::load();
    let mut problems = Vec::new();
    let mut reported = 0_usize;
    let mut frames = 0_usize;
    for preset in Preset::ALL {
        let (own, cases) = cases(*preset)?;
        let baseline = note_set(own[0].atlas.notes());
        for case in &cases {
            problems.extend(finite_everywhere(&case.pair[0].atlas, &case.what));
            let (found, built) = per_call_finite(case);
            problems.extend(found);
            frames += built;
            let got = note_set(case.pair[0].atlas.notes());
            let prediction = predicted(&m, &own, &case.pair);
            let mut want: BTreeSet<String> =
                baseline.difference(&prediction.replaced).cloned().collect();
            want.extend(prediction.notes);
            reported += got.difference(&baseline).count();
            // every length at f32::MAX gives parts whose lines and corners differed the same
            // ones, so the frame table may find a line and a fill shared by two paths that the
            // preset's own values keep apart: allowed there, not predicted
            // (`style::frame_paths`' own tests hold the rule); a line that wide is never laid
            // thin, so no pixel follows from it
            let loose =
                |n: &&String| case.bound == Some(f32::MAX) && n.starts_with("FramePathShared");
            for n in got.difference(&want).filter(|n| !loose(n)) {
                problems.push(format!("{}: unexpected {n}", case.what));
            }
            for n in want.difference(&got) {
                problems.push(format!("{}: missing {n}", case.what));
            }
        }
    }
    // the bounds report notes on every preset: a check that reports none checks nothing
    if reported == 0 {
        problems.push("no hostile theme reported a note".to_owned());
    }
    // a field frame refused on every hostile theme would leave the per-call check empty
    if frames == 0 {
        problems.push("no hostile theme built a field frame".to_owned());
    }
    assert!(
        problems.is_empty(),
        "{} findings:\n{}",
        problems.len(),
        problems.join("\n")
    );
    Ok(())
}

/// Every padding side of every part a patch states holds the bound under [`bound_patch`], at
/// rest, in both schemes, and some were unstated before: T4 (a)'s "every length" reaches them
/// only this way.
#[test]
fn every_option_stated_states_every_padding_side() -> Result<(), Box<dyn std::error::Error>> {
    let mut problems = Vec::new();
    let mut newly = BTreeSet::new();
    for preset in Preset::ALL {
        let (own, cases) = cases(*preset)?;
        for case in &cases {
            let Some(v) = case.bound else {
                continue;
            };
            for (a, b) in own.iter().zip(&case.pair) {
                for part in parts(&a.json)? {
                    if part.kind != Kind::Part {
                        continue;
                    }
                    let head = if part.ruled {
                        format!("{}.{}(NONE)", part.widget, part.name)
                    } else {
                        format!("{}.{}", part.widget, part.name)
                    };
                    for side in ["top", "right", "bottom", "left"] {
                        let home = format!("{head}.padding.{side}");
                        let got = at_home(b, &home);
                        if got != Ok(Native::Number(v)) {
                            problems.push(format!(
                                "{} [{}]: {home} is {got:?}",
                                case.what,
                                b.label()
                            ));
                        }
                        if !matches!(at_home(a, &home), Ok(Native::Number(_))) {
                            newly.insert(home);
                        }
                    }
                }
            }
        }
    }
    if newly.is_empty() {
        problems.push("no bundled preset leaves a padding side unstated".to_owned());
    }
    assert!(
        problems.is_empty(),
        "{} findings:\n{}",
        problems.len(),
        problems.join("\n")
    );
    Ok(())
}

/// T4 (b): every `Visuals` the hostile atlases produce goes through `Ui::dnd_drop_zone` while a
/// payload of another type is being dragged — the only path to `Visuals::disable`
/// (`egui/src/ui.rs:2726-2727`) and `Color32::gamma_multiply`'s
/// `debug_assert!(0.0 <= factor && factor.is_finite())` (`ecolor/src/color32.rs:270-273`).
/// `Ui::disable` never reaches it (§7.4).
#[test]
fn t4b_every_hostile_visuals_survives_egui_s_own_disable_assert()
-> Result<(), Box<dyn std::error::Error>> {
    let mut styles: Vec<(Location, Arc<egui::Style>)> = Vec::new();
    for preset in Preset::ALL {
        for case in cases(*preset)?.1 {
            styles.extend(all_styles(&case.pair[0].atlas));
        }
    }
    let ctx = egui::Context::default();
    let _ = crate::install_tests::pass(&ctx, egui::RawInput::default(), |ui| {
        // `DragAndDrop` is registered with every `Context` (`egui/src/context.rs:751`);
        // a `u8` payload is not the `String` the zone accepts, so it disables its colours.
        egui::DragAndDrop::set_payload(ui.ctx(), 1_u8);
        for (loc, s) in &styles {
            // The label's text sizes stay egui's: a finite size such as `f32::MAX` outgrows the
            // font atlas, the stated residual of §8.5 and §14 item 44, which is not this test's.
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
    Ok(())
}
