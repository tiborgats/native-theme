//! The fades against what Breeze painted, frame by frame: each line of
//! `docs/evidence/breeze-offscreen/2026-12-16/series.json` is one control
//! followed through some events, every frame's pixels read back. The test
//! replays the events on this connector's own fades ([`Fades`]) as
//! kde-breeze states them and counts the readings the replay explains,
//! which must be at least as many as the analysis the facts rest on
//! explained (`explained`, from `bar.txt`). The folder's README states the
//! format.
//!
//! The colours are the ones measured on settled pictures, so a miss is a
//! fade's; the looks themselves are the widgets' own tests'.
//!
//! A reading (ms, colour) is explained where the events, each taken 0, 2 to
//! 16 ms before the frame that shows it and in their order, give a colour
//! within two steps on every channel at some whole ms from 34 before the
//! reading to 1 after it (Breeze's timer runs apart from the frames).

use std::collections::{BTreeMap, HashMap};
use std::ops::RangeInclusive;

use iced_core::time::{Duration, Instant};
use native_theme::{
    IconStated, PartStated, ResolvedTheme, WidgetState, fade_states, scrollbar_thumb_line_states,
};
use serde_json::Value;

use super::checkbox::{Control, ToggleLook, toggle_look};
use super::text_field::tests::kde;
use crate::fade::{Fades, FlagRuns, frame_parts};

type TestResult = Result<(), Box<dyn std::error::Error>>;
type States = Vec<(WidgetState, f32)>;

const SERIES: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/evidence/breeze-offscreen/2026-12-16/series.json"
);

/// How many ms before the frame that shows it an event may be taken.
const SHIFTS: RangeInclusive<i64> = 0..=16;
/// Between two of them.
const SHIFT_STEP: usize = 2;
/// From how many ms before a reading to how many after it the replay may
/// show its colour.
const WINDOW: (i64, i64) = (34, 1);
/// The steps a channel may be off, and what the file's three decimals may
/// take from a look.
const STEPS: f32 = 2.0 + 0.001;

/// What draws a part of a line.
enum Engine {
    /// A part's fades.
    Part(FlagRuns),
    /// The scroll bar handle's, and the weight of its idle line.
    Handle(FlagRuns, Option<f32>),
    /// The indicator's passes.
    Indicator(Box<ToggleLook>, FlagRuns),
    /// An icon's fades.
    Icon(FlagRuns<IconStated>),
    /// A part that states none: the groove of a scroll bar.
    AtOnce,
}

impl Engine {
    /// The engine of the part `part` of `line`.
    fn of(r: &ResolvedTheme, line: &Line, part: &str) -> Result<Self, crate::Unmapped> {
        let none = WidgetState::NONE;
        let at_once = |style: native_theme::PartStyle| match style.stated_fades() {
            None | Some([]) => Ok(Self::AtOnce),
            Some(_) => Err(crate::Unmapped("a part drawn at once states fades")),
        };
        let runs = |style: native_theme::PartStyle| {
            FlagRuns::of(r, style.stated_fades(), "fades")?.ok_or(crate::Unmapped("fades"))
        };
        let icon = |style: native_theme::IconStyle| {
            FlagRuns::of(r, style.stated_fades(), "fades")?.ok_or(crate::Unmapped("fades"))
        };
        let radio = line.name.starts_with("rb_") || line.name.starts_with("QRadioButton");
        Ok(match (line.family.as_str(), part) {
            // `tool_*` is a tool bar's button. `toolbutton_*` is a plain one
            // given the focus, which a tool bar's does not take: its line
            // is the push button's (K193).
            ("button.body", _) if line.name.starts_with("tool_") => {
                Self::Part(runs(r.toolbar.button(none))?)
            }
            ("button.body", _) => Self::Part(runs(r.button.body(none))?),
            ("input.field / list.container", _) if line.name.starts_with("vf_") => {
                Self::Part(runs(r.list.container(none))?)
            }
            ("input.field / list.container", _) => Self::Part(runs(r.input.field(none))?),
            ("slider.thumb", _) => Self::Part(runs(r.slider.thumb(none))?),
            ("checkbox / radio", "i") => {
                let (control, style) = if radio {
                    (Control::Radio, r.radio.indicator(none))
                } else {
                    (Control::Checkbox, r.checkbox.indicator(none))
                };
                Self::Indicator(Box::new(toggle_look(r, control)?), runs(style)?)
            }
            ("checkbox / radio", _) if radio => Self::Part(runs(r.radio.container(none))?),
            ("checkbox / radio", _) => Self::Part(runs(r.checkbox.container(none))?),
            ("scrollbar.thumb", "h") => {
                Self::Handle(runs(r.scrollbar.thumb(none))?, r.scrollbar.idle_line_weight)
            }
            ("scrollbar.thumb", _) => at_once(r.scrollbar.track(none))?,
            ("list.header", _) => Self::Part(runs(r.list.header(none))?),
            ("tab.tab", _) => Self::Part(runs(r.tab.tab(none))?),
            (_, "up" | "down") => Self::Icon(icon(r.input.step_arrow(none))?),
            (_, "arrow") => Self::Icon(icon(r.combo_box.edit_chevron(none))?),
            (_, "frame") => Self::Part(runs(r.input.field(none))?),
            ("at once (combo)", _) => Self::Part(runs(r.combo_box.field(none))?),
            ("at once (expander)", _) => at_once(r.expander.header(none))?,
            ("at once (disable)", _) if line.name.starts_with("dis_button") => {
                Self::Part(runs(r.button.body(none))?)
            }
            ("at once (disable)", _) => Self::Part(runs(r.input.field(none))?),
            _ => return Err(crate::Unmapped("a part this connector does not draw")),
        })
    }

    /// The parts `fades`, all drawn by this engine, at the frame `now`.
    fn frame(&self, fades: &mut [Fades], states: &[WidgetState], now: Instant) {
        let _ = match self {
            Self::Part(runs) | Self::Handle(runs, _) | Self::Indicator(_, runs) => {
                frame_parts(fades, runs, states, now)
            }
            Self::Icon(runs) => frame_parts(fades, runs, states, now),
            Self::AtOnce => false,
        };
    }

    /// The states `property` (the file's name for it) is drawn from at
    /// `state`, each with its weight.
    fn states(&self, fades: &Fades, state: WidgetState, property: &str) -> States {
        let at_once = vec![(state, 1.0)];
        let part = match property {
            "FILL" => PartStated::FILL,
            "STROKE" => PartStated::STROKE,
            "FOCUS" => PartStated::FOCUS,
            "SHADOW" => PartStated::SHADOWS,
            "COLOR" => {
                return match self {
                    Self::Icon(runs) => fades.states(runs, state, IconStated::COLOR),
                    _ => at_once,
                };
            }
            // A text's colour, and the ring round an indicator.
            _ => return at_once,
        };
        match self {
            Self::Part(runs) => fades.states(runs, state, part),
            Self::Handle(runs, idle) if property == "STROKE" => {
                scrollbar_thumb_line_states(runs.fades(), state, &fades.drawn(runs, state), *idle)
            }
            Self::Handle(runs, _) => fades.states(runs, state, part),
            // On a pixel the line covers whole, each pass's line hides the
            // ones before it by the pass's opacity.
            Self::Indicator(look, _) if property == "STROKE" => {
                let mut drawn = States::new();
                for pass in look.passes(fades, state) {
                    for (_, weight) in &mut drawn {
                        *weight *= 1.0 - pass.opacity;
                    }
                    drawn.extend(pass.line.iter().map(|&(x, w)| (x, w * pass.opacity)));
                }
                drawn
            }
            Self::Indicator(_, runs) => {
                fade_states(runs.fades(), state, part, &fades.drawn(runs, state)).unwrap_or(at_once)
            }
            Self::Icon(_) | Self::AtOnce => at_once,
        }
    }
}

/// A pixel read in every frame: the part it lies on and what is laid there.
struct Probe {
    part: usize,
    /// Each property's share of the pixel's colour by state; they add up.
    layers: Vec<(String, HashMap<WidgetState, [f32; 3]>)>,
}

/// One measured line.
struct Line {
    script: String,
    name: String,
    family: String,
    /// The readings the analysis explained.
    explained: usize,
    parts: Vec<String>,
    start: Vec<WidgetState>,
    changes: Vec<(i64, Vec<WidgetState>)>,
    probes: HashMap<String, Probe>,
    readings: Vec<(i64, String, [f32; 3])>,
}

/// The state of the file's letters.
fn state_of(letters: &str) -> Result<WidgetState, String> {
    letters
        .chars()
        .try_fold(WidgetState::NONE, |state, letter| {
            Ok(state
                | match letter {
                    'H' => WidgetState::HOVER,
                    'P' => WidgetState::PRESSED,
                    'F' => WidgetState::FOCUSED,
                    'V' => WidgetState::FOCUSED | WidgetState::FOCUS_VISIBLE,
                    'C' => WidgetState::CHECKED,
                    'S' => WidgetState::SELECTED,
                    'D' => WidgetState::DISABLED,
                    'U' => WidgetState::UNFOCUSED_VIEW,
                    'W' => WidgetState::HOVER_WITHIN,
                    _ => return Err(format!("no flag {letter}")),
                })
        })
}

fn color_of(value: &Value) -> Option<[f32; 3]> {
    let mut channels = value.as_array()?.iter().filter_map(Value::as_f64);
    Some([
        channels.next()? as f32,
        channels.next()? as f32,
        channels.next()? as f32,
    ])
}

impl Line {
    fn read(value: &Value) -> Result<Self, String> {
        let text = |key: &str| {
            let text = value.get(key).and_then(Value::as_str);
            text.map(str::to_owned).ok_or(format!("no {key}"))
        };
        let list = |key: &str| value.get(key).and_then(Value::as_array);
        let start = value.get("start").and_then(Value::as_object);
        let start = start.ok_or("no start")?;
        let parts: Vec<String> = start.keys().cloned().collect();
        let states = |of: &Value| {
            parts
                .iter()
                .map(|part| state_of(of.get(part).and_then(Value::as_str).ok_or("no state")?))
                .collect::<Result<Vec<_>, String>>()
        };
        let mut changes = Vec::new();
        for change in list("changes").ok_or("no changes")? {
            let ms = change.get(0).and_then(Value::as_i64).ok_or("no ms")?;
            changes.push((ms, states(change.get(1).ok_or("no states")?)?));
        }
        let mut probes = HashMap::new();
        let read = value.get("probes").and_then(Value::as_object);
        for (name, probe) in read.ok_or("no probes")? {
            let part = probe.get("part").and_then(Value::as_str);
            let part = parts.iter().position(|of| Some(of.as_str()) == part);
            let mut layers = Vec::new();
            let all = probe.get("layers").and_then(Value::as_array);
            for layer in all.ok_or("no layers")? {
                let property = layer.get(0).and_then(Value::as_str).ok_or("no property")?;
                let mut looks = HashMap::new();
                for look in layer.get(1).and_then(Value::as_array).ok_or("no looks")? {
                    let state = look.get(0).and_then(Value::as_str).ok_or("no state")?;
                    let color = look.get(1).and_then(color_of).ok_or("no colour")?;
                    let _ = looks.insert(state_of(state)?, color);
                }
                layers.push((property.to_owned(), looks));
            }
            let part = part.ok_or("no part")?;
            let _ = probes.insert(name.clone(), Probe { part, layers });
        }
        let mut readings = Vec::new();
        for reading in list("readings").ok_or("no readings")? {
            readings.push((
                reading.get(0).and_then(Value::as_i64).ok_or("no ms")?,
                reading
                    .get(1)
                    .and_then(Value::as_str)
                    .ok_or("no probe")?
                    .to_owned(),
                reading.get(2).and_then(color_of).ok_or("no colour")?,
            ));
        }
        let explained = value.get("explained").and_then(Value::as_u64);
        Ok(Self {
            script: text("script")?,
            name: text("line")?,
            family: text("family")?,
            explained: explained.ok_or("no count")? as usize,
            start: states(value.get("start").ok_or("no start")?)?,
            parts,
            changes,
            probes,
            readings,
        })
    }

    /// Whether the check changes: the check's transition, which fills the
    /// box and draws the mark, is not this connector's yet (the lane's I18).
    fn checks(&self) -> bool {
        let checked = |states: &[WidgetState]| {
            states
                .iter()
                .any(|state| state.contains(WidgetState::CHECKED))
        };
        self.family.starts_with("checkbox")
            && self
                .changes
                .iter()
                .any(|(_, states)| checked(states) != checked(&self.start))
    }

    /// The engines, each with the parts it draws: those of one style are
    /// drawn together, so that of a header's sections one alone goes off.
    fn engines(&self, r: &ResolvedTheme) -> Result<Vec<(Engine, Vec<usize>)>, crate::Unmapped> {
        let mut engines: Vec<(Engine, Vec<usize>)> = Vec::new();
        let groups = ["list.header", "tab.tab"];
        for (i, part) in self.parts.iter().enumerate() {
            if groups.contains(&self.family.as_str())
                && let Some((_, parts)) = engines.first_mut()
            {
                parts.push(i);
                continue;
            }
            engines.push((Engine::of(r, self, part)?, vec![i]));
        }
        Ok(engines)
    }

    /// The colour of each of `probes` at each of the rising `times`, the
    /// changes taken `shifts` ms early.
    fn replay(
        &self,
        engines: &[(Engine, Vec<usize>)],
        shifts: &[i64],
        probes: &[&str],
        times: &[i64],
    ) -> HashMap<(i64, usize), [f32; 3]> {
        let changes: Vec<(i64, &Vec<WidgetState>)> = self
            .changes
            .iter()
            .zip(shifts)
            .map(|((ms, states), shift)| (ms - shift, states))
            .collect();
        let first = times.first().copied().unwrap_or_default();
        let first = first.min(changes.first().map_or(first, |(ms, _)| *ms)) - 1;
        let start = Instant::now();
        let instant = |ms: i64| start + Duration::from_millis((ms - first).max(0) as u64);
        let mut fades: Vec<Vec<Fades>> = engines
            .iter()
            .map(|(_, parts)| vec![Fades::default(); parts.len()])
            .collect();
        let mut shown = &self.start;
        let frame = |fades: &mut Vec<Vec<Fades>>, states: &[WidgetState], ms: i64| {
            for ((engine, parts), fades) in engines.iter().zip(fades) {
                let states: Vec<WidgetState> = parts
                    .iter()
                    .filter_map(|&part| states.get(part).copied())
                    .collect();
                engine.frame(fades, &states, instant(ms));
            }
        };
        frame(&mut fades, shown, first);
        let mut drawn = HashMap::new();
        let mut changes = changes.into_iter().peekable();
        for &ms in times {
            while let Some((at, states)) = changes.next_if(|(at, _)| *at <= ms) {
                shown = states;
                frame(&mut fades, shown, at);
            }
            frame(&mut fades, shown, ms);
            for (i, probe) in probes.iter().enumerate() {
                let color = self.probes.get(*probe).and_then(|probe| {
                    let state = shown.get(probe.part).copied()?;
                    let (engine, fades) =
                        engines
                            .iter()
                            .zip(&fades)
                            .find_map(|((engine, parts), fades)| {
                                let at = parts.iter().position(|&part| part == probe.part)?;
                                Some((engine, fades.get(at)?))
                            })?;
                    let mut sum = [0.0; 3];
                    for (property, looks) in &probe.layers {
                        for (state, weight) in engine.states(fades, state, property) {
                            if weight > 0.0 {
                                let look = looks.get(&state)?;
                                for (sum, channel) in sum.iter_mut().zip(look) {
                                    *sum += weight * channel;
                                }
                            }
                        }
                    }
                    Some(sum)
                });
                if let Some(color) = color {
                    let _ = drawn.insert((ms, i), color);
                }
            }
        }
        drawn
    }

    /// How many readings the replay explains: first every event taken
    /// equally early, which reads the one replay up to 16 ms further on;
    /// then each event on its own, until `explained` are.
    fn explained(&self, engines: &[(Engine, Vec<usize>)]) -> usize {
        let mut probes: Vec<&str> = self.probes.keys().map(String::as_str).collect();
        probes.sort_unstable();
        let mut left: Vec<(i64, usize, [f32; 3])> = self
            .readings
            .iter()
            .filter_map(|(ms, probe, color)| {
                let probe = probes.iter().position(|of| of == probe)?;
                Some((*ms, probe, *color))
            })
            .collect();
        let all = left.len();
        let mut take = |shifts: &[i64], after: i64| {
            let window = |ms: i64| ms - WINDOW.0..=ms + after;
            let mut times: Vec<i64> = left.iter().flat_map(|(ms, ..)| window(*ms)).collect();
            times.sort_unstable();
            times.dedup();
            let drawn = self.replay(engines, shifts, &probes, &times);
            left.retain(|(ms, probe, color)| {
                !window(*ms).any(|t| {
                    drawn.get(&(t, *probe)).is_some_and(|shown| {
                        shown
                            .iter()
                            .zip(color)
                            .all(|(shown, read)| (shown - read).abs() <= STEPS)
                    })
                })
            });
            all - left.len()
        };
        let events = self.changes.len();
        let latest = WINDOW.1 + SHIFTS.end();
        let mut explained = take(&vec![0; events], latest);
        let shifts: Vec<i64> = SHIFTS.step_by(SHIFT_STEP).collect();
        let mut vectors: Vec<Vec<i64>> = vec![Vec::new()];
        for (i, (ms, _)) in self.changes.iter().enumerate() {
            let before = i.checked_sub(1).and_then(|i| self.changes.get(i));
            vectors = vectors
                .iter()
                .flat_map(|taken| {
                    shifts
                        .iter()
                        .filter(|shift| match (before, taken.last()) {
                            (Some((before, _)), Some(last)) => before - last <= ms - *shift,
                            _ => true,
                        })
                        .map(|shift| [taken.as_slice(), &[*shift]].concat())
                })
                .collect();
        }
        vectors.sort_by_key(|shifts| (shifts.iter().max().copied(), shifts.iter().sum::<i64>()));
        for shifts in vectors {
            if explained >= self.explained {
                break;
            }
            explained = take(&shifts, WINDOW.1);
        }
        explained
    }
}

/// Replays every line of the families `of`, `lines` of them, and fails with
/// those that explain fewer readings than the analysis did.
fn assert_explained(of: &[&str], lines: usize) -> TestResult {
    let r = kde();
    let all: Value = serde_json::from_str(&std::fs::read_to_string(SERIES)?)?;
    let mut read = 0;
    let mut misses = Vec::new();
    for value in all.as_array().ok_or("no lines")? {
        let line = Line::read(value)?;
        if !of.contains(&line.family.as_str()) || line.checks() {
            continue;
        }
        let engines = line.engines(&r)?;
        read += 1;
        let explained = line.explained(&engines);
        if explained < line.explained {
            misses.push(format!(
                "{} {}: {explained} of {} explained, {} by the analysis",
                line.script,
                line.name,
                line.readings.len(),
                line.explained
            ));
        }
    }
    assert!(misses.is_empty(), "{}", misses.join("\n"));
    assert_eq!(read, lines, "lines of {of:?}");
    Ok(())
}

/// The file holds the families the tests below replay and no other, each
/// with the lines they replay and the lines left out: a breadcrumb's and
/// those in which the check changes.
#[test]
fn every_line_of_the_file_is_replayed_or_left_out_by_name() -> TestResult {
    let all: Value = serde_json::from_str(&std::fs::read_to_string(SERIES)?)?;
    let mut found: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    for value in all.as_array().ok_or("no lines")? {
        let line = Line::read(value)?;
        let out = line.checks() || line.family == "at once (nav)";
        let (replayed, left) = found.entry(line.family).or_default();
        *if out { left } else { replayed } += 1;
    }
    let found: Vec<(&str, (usize, usize))> =
        found.iter().map(|(of, n)| (of.as_str(), *n)).collect();
    let want = [
        ("at once (combo)", (4, 0)),
        ("at once (disable)", (8, 0)),
        ("at once (expander)", (18, 0)),
        ("at once (nav)", (0, 8)),
        ("button.body", (114, 0)),
        ("checkbox / radio", (65, 40)),
        ("input.field / list.container", (101, 0)),
        ("input.step_arrow / combo_box.edit_chevron", (90, 0)),
        ("list.header", (36, 0)),
        ("scrollbar.thumb", (83, 0)),
        ("slider.thumb", (53, 0)),
        ("tab.tab", (58, 0)),
    ];
    assert_eq!(found, want);
    Ok(())
}

/// K193: a push button's and a tool button's line and pressed fill.
#[test]
fn a_button_fades_as_measured() -> TestResult {
    assert_explained(&["button.body"], 114)
}

/// K194: the line of a text field and of the frame round a list.
#[test]
fn a_fields_line_fades_as_measured() -> TestResult {
    assert_explained(&["input.field / list.container"], 101)
}

/// K195: the slider handle's line.
#[test]
fn a_slider_handle_fades_as_measured() -> TestResult {
    assert_explained(&["slider.thumb"], 53)
}

/// K186, K196, K205: the hover line, the pressed fill and the label's focus
/// line of a check box and a radio button; the lines in which the check
/// changes are left out until its transition is drawn ([`Line::checks`]).
#[test]
fn a_check_box_fades_as_measured() -> TestResult {
    assert_explained(&["checkbox / radio"], 65)
}

/// K199, K206, K207: the scroll bar's handle and its groove.
#[test]
fn a_scroll_handle_fades_as_measured() -> TestResult {
    assert_explained(&["scrollbar.thumb"], 83)
}

/// K198, K203: a tab's hovered fill and the selected tab's focus line.
#[test]
fn a_tab_fades_as_measured() -> TestResult {
    assert_explained(&["tab.tab"], 58)
}

/// K200: a table's header sections.
#[test]
fn a_header_fades_as_measured() -> TestResult {
    assert_explained(&["list.header"], 36)
}

/// K203: the arrows of a spin box and of an editable combo box, and the
/// line of the field they stand in.
#[test]
fn an_arrow_fades_as_measured() -> TestResult {
    assert_explained(&["input.step_arrow / combo_box.edit_chevron"], 90)
}

/// K197, K201, K202: a combo box's line, an expander header's focus and the
/// change to and from disabled, all at once. The file's eight lines of a
/// breadcrumb's bar (K204) are left out: iced has no breadcrumb.
#[test]
fn what_has_no_fade_changes_at_once_as_measured() -> TestResult {
    let families = ["at once (combo)", "at once (expander)", "at once (disable)"];
    assert_explained(&families, 30)
}
