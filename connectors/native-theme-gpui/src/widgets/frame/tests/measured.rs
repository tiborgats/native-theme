//! The fades against what Breeze painted, frame by frame: each line of
//! `docs/evidence/breeze-offscreen/2026-12-16/series.json` is one control
//! followed through some events, every frame's pixels read back. The test
//! replays the events on this connector's own fades ([`Clocks`]) as
//! kde-breeze states them and counts the readings the replay explains,
//! which must be at least as many as the analysis the facts rest on
//! explained (`explained`, from `bar.txt`). The folder's README states the
//! format and the criterion; the iced connector's `widgets/measured.rs`
//! replays the same lines.
//!
//! The colours are the ones measured on settled pictures, so a miss is a
//! fade's; the looks themselves are the widgets' own tests'.

use std::collections::{BTreeMap, HashMap};
use std::ops::RangeInclusive;
use std::time::{Duration, Instant};

use gpui::Hsla;
use native_theme::{
    IconStated, IconStyle, IndicatorFill, PartStated, PartStyle, Preset, ResolvedTheme, Theme,
    ThemeContext, WidgetState, fade_states, scrollbar_thumb_line_states,
};
use serde_json::Value;

use super::super::fades::{Clocks, Crossing, Group, Runs, summed};
use super::super::{Motion, Passes};
use crate::{fill_of, stroke_sides};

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

/// A radio button's indicator or a check box's.
#[derive(Clone)]
struct Indicator {
    r: ResolvedTheme,
    round: bool,
    /// The share of the line's pixel its fill reaches under the line.
    under: f32,
    covered: Option<Covered>,
}

/// A pixel of a radio button's line that the circle's curve leaves partly
/// uncovered: the window behind it, and the shares of it the fill and the
/// line cover.
#[derive(Clone, Copy)]
struct Covered {
    window: [f32; 3],
    fill: f32,
    line: f32,
}

impl Indicator {
    fn part(&self, state: WidgetState) -> PartStyle {
        if self.round {
            self.r.radio.indicator(state)
        } else {
            self.r.checkbox.indicator(state)
        }
    }

    fn passes(&self, state: WidgetState) -> Passes {
        Passes::of(&self.r, self.round, state).expect("the indicator states fades")
    }

    fn fill(&self, state: WidgetState) -> Option<Hsla> {
        fill_of(&self.part(state), "indicator").expect("a fill")
    }

    fn line(&self, state: WidgetState) -> Option<Hsla> {
        let sides = stroke_sides(&self.part(state), "indicator").expect("a line");
        sides.and_then(|[top, ..]| top).map(|(colour, _)| colour)
    }
}

/// What draws a part of a line.
enum Engine {
    /// A part's fades.
    Part(Runs),
    /// The scroll bar handle's, and the weight of its idle line.
    Handle(Runs, Option<f32>),
    /// The indicator's passes.
    Indicator(Box<Indicator>),
    /// An icon's fades.
    Icon(Runs<IconStated>),
    /// A part that states none: the groove of a scroll bar.
    AtOnce,
}

impl Engine {
    /// The engine of the part `part` of `line`.
    fn of(r: &ResolvedTheme, line: &Line, part: &str) -> Self {
        let none = WidgetState::NONE;
        let at_once = |style: PartStyle| {
            let fades = style.stated_fades().is_some_and(|fades| !fades.is_empty());
            let moves = Motion::drawn(style.transition).is_some();
            assert!(
                !fades && !moves,
                "{}: a part drawn at once states fades or a transition",
                line.name
            );
            Self::AtOnce
        };
        let runs =
            |style: PartStyle| Runs::of(style.stated_fades().expect("the part states fades"));
        let icon =
            |style: IconStyle| Runs::of(style.stated_fades().expect("the icon states fades"));
        let round = line.is_radio();
        match (line.family.as_str(), part) {
            // `tool_*` is a tool bar's button. `toolbutton_*` is a plain one
            // given the focus, which a tool bar's does not take: its line
            // is the push button's (K193).
            ("button.body", _) if line.name.starts_with("tool_") => {
                Self::Part(runs(r.toolbar.button(none)))
            }
            ("button.body", _) => Self::Part(runs(r.button.body(none))),
            ("input.field / list.container", _) if line.name.starts_with("vf_") => {
                Self::Part(runs(r.list.container(none)))
            }
            ("input.field / list.container", _) => Self::Part(runs(r.input.field(none))),
            ("slider.thumb", _) => Self::Part(runs(r.slider.thumb(none))),
            ("checkbox / radio", "i") => {
                // `bar.txt`, q12's `rb_space`: "line: the passes (C10.2) at
                // s 0.451 (measured) k 0.951" in dark, k 0.957 in light.
                let share = match line.script.rsplit(' ').next() {
                    Some("[dark_x1]") => Some(0.951),
                    Some("[light_x1]") => Some(0.957),
                    _ => None,
                };
                let window = r.colors.window.background.expect("a window");
                Self::Indicator(Box::new(Indicator {
                    r: r.clone(),
                    round,
                    // The outermost device pixel of a line 1 wide, which the
                    // fill reaches to its centre line (K211): half of it at
                    // scale 1, none at 2.
                    under: if line.script.contains("_x2") {
                        0.0
                    } else {
                        0.5
                    },
                    covered: share.filter(|_| round).map(|line| Covered {
                        window: [window.r, window.g, window.b],
                        fill: 0.451,
                        line,
                    }),
                }))
            }
            ("checkbox / radio", _) if round => Self::Part(runs(r.radio.container(none))),
            ("checkbox / radio", _) => Self::Part(runs(r.checkbox.container(none))),
            ("scrollbar.thumb", "h") => {
                Self::Handle(runs(r.scrollbar.thumb(none)), r.scrollbar.idle_line_weight)
            }
            ("scrollbar.thumb", _) => at_once(r.scrollbar.track(none)),
            ("list.header", _) => Self::Part(runs(r.list.header(none))),
            ("tab.tab", _) => Self::Part(runs(r.tab.tab(none))),
            (_, "up" | "down") => Self::Icon(icon(r.input.step_arrow(none))),
            (_, "arrow") => Self::Icon(icon(r.combo_box.edit_chevron(none))),
            (_, "frame") => Self::Part(runs(r.input.field(none))),
            ("at once (combo)", _) => Self::Part(runs(r.combo_box.field(none))),
            ("at once (expander)", _) => at_once(r.expander.header(none)),
            ("at once (nav)", _) => at_once(r.breadcrumb.container(none)),
            ("at once (disable)", _) if line.name.starts_with("dis_button") => {
                Self::Part(runs(r.button.body(none)))
            }
            ("at once (disable)", _) => Self::Part(runs(r.input.field(none))),
            (family, part) => panic!("{family} {part}: no engine"),
        }
    }

    /// The parts `kept`, all drawn by this engine, at the frame `now`.
    fn frame(&self, kept: &mut Kept, states: &[WidgetState], now: Instant) {
        let Kept {
            clocks,
            drawn,
            group,
            crossing,
            check,
        } = kept;
        for ((clocks, drawn), &state) in clocks.iter().zip(drawn).zip(states) {
            *drawn = match self {
                Self::Part(runs) | Self::Handle(runs, _) => {
                    clocks.frame(runs, state, Some(group), false, now)
                }
                Self::Icon(runs) => clocks.frame(runs, state, Some(group), false, now),
                Self::Indicator(of) => {
                    let on = state.contains(WidgetState::CHECKED);
                    let motion = Motion::drawn(of.part(state).transition);
                    let (share, running) = crossing.frame(on, motion, now);
                    *check = running.then_some((WidgetState::CHECKED, share));
                    let runs = Runs::of(of.part(WidgetState::NONE).stated_fades().expect("fades"));
                    clocks.frame(&runs, state, None, false, now)
                }
                Self::AtOnce => Vec::new(),
            };
        }
    }

    /// The colour of a state among `listed` that is `state` but for its
    /// focus, where the theme gives the `property` of both alike: a line of
    /// the file names the focus its control held, which changes neither an
    /// indicator's fill nor its line.
    fn alike(
        &self,
        state: WidgetState,
        property: &str,
        listed: &HashMap<WidgetState, [f32; 3]>,
    ) -> Option<[f32; 3]> {
        let Self::Indicator(of) = self else {
            return None;
        };
        let colour = |state| match property {
            "FILL" => of.fill(state),
            _ => of.line(state),
        };
        let focus = WidgetState::FOCUSED | WidgetState::FOCUS_VISIBLE;
        let mut alike = listed.iter().filter(|(at, _)| {
            at.difference(focus) == state.difference(focus) && colour(**at) == colour(state)
        });
        alike.next().map(|(_, colour)| *colour)
    }

    /// The states `property` (the file's name for it) of the part `part` of
    /// `kept` is drawn from at `state`, each with its weight.
    fn states(&self, kept: &Kept, part: usize, state: WidgetState, property: &str) -> States {
        let at_once = vec![(state, 1.0)];
        let drawn = &kept.drawn[part];
        if let Self::Indicator(of) = self
            && matches!(property, "FILL" | "STROKE")
        {
            let passes = of.passes(state).changing(kept.check);
            return laid(&passes.list(state, drawn), property, of.under);
        }
        let part = match property {
            "FILL" => PartStated::FILL,
            "STROKE" => PartStated::STROKE,
            "FOCUS" => PartStated::FOCUS,
            "SHADOW" => PartStated::SHADOWS,
            "COLOR" => {
                return match self {
                    Self::Icon(runs) => fade_states(runs.fades(), state, IconStated::COLOR, drawn)
                        .expect("one property"),
                    _ => at_once,
                };
            }
            // A text's colour, and the ring round an indicator.
            _ => return at_once,
        };
        match self {
            Self::Handle(runs, idle) if property == "STROKE" => {
                scrollbar_thumb_line_states(runs.fades(), state, drawn, *idle)
            }
            Self::Part(runs) | Self::Handle(runs, _) => {
                fade_states(runs.fades(), state, part, drawn).expect("one property")
            }
            Self::Indicator(..) | Self::Icon(_) | Self::AtOnce => at_once,
        }
    }
}

/// The states the passes `list` show their fill from, on a pixel the line
/// does not reach, or their line, on one it covers whole and the fill by
/// `under`: each layer hides what lies under it by its opacity. On the
/// fill's pixel the line's colour laid at `checked_fill_alpha` over the
/// unchecked fill is the checked fill, to which the core's own tests hold
/// kde-breeze; on the line's it is a line at that alpha.
fn laid(list: &[native_theme::IndicatorPass], property: &str, under: f32) -> States {
    let mut drawn = States::new();
    let mut lay = |states: &States, opacity: f32| {
        for (_, weight) in &mut drawn {
            *weight *= 1.0 - opacity;
        }
        drawn.extend(states.iter().map(|&(x, w)| (x, w * opacity)));
    };
    for pass in list {
        match (property, &pass.fill) {
            ("STROKE", Some(IndicatorFill::LineColor { states, alpha })) => {
                lay(states, pass.opacity * alpha * under);
                lay(&pass.line, pass.opacity);
            }
            ("STROKE", _) => lay(&pass.line, pass.opacity),
            (
                "FILL",
                Some(IndicatorFill::Looks(states) | IndicatorFill::LineColor { states, .. }),
            ) => lay(states, pass.opacity),
            _ => {}
        }
    }
    drawn
}

impl Covered {
    /// The pixel's red, green and blue as the passes `list` of `of` draw
    /// it: every layer laid over the window by its share.
    fn colour(&self, of: &Indicator, list: &[native_theme::IndicatorPass]) -> [f32; 3] {
        let mut shown = self.window;
        let mut lay = |colour: Option<Hsla>, share: f32| {
            let colour = colour.expect("a colour").to_rgb();
            for (shown, over) in shown.iter_mut().zip([colour.r, colour.g, colour.b]) {
                *shown += (over - *shown) * colour.a * share;
            }
        };
        let line = |states: &States| summed(states.iter().map(|&(x, w)| (of.line(x), w)));
        for pass in list {
            match &pass.fill {
                Some(IndicatorFill::Looks(states)) => lay(
                    summed(states.iter().map(|&(x, w)| (of.fill(x), w))),
                    pass.opacity * self.fill,
                ),
                Some(IndicatorFill::LineColor { states, alpha }) => {
                    lay(line(states), pass.opacity * alpha * self.fill);
                }
                _ => {}
            }
            lay(line(&pass.line), pass.opacity * self.line);
        }
        shown.map(|channel| channel * 255.0)
    }
}

/// What the parts one engine draws keep between frames.
struct Kept {
    clocks: Vec<Clocks>,
    drawn: Vec<Vec<Option<f32>>>,
    group: Group,
    crossing: Crossing,
    check: Option<(WidgetState, f32)>,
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

/// A tab's `state` as its focus line reads it: a focus shows the line
/// whatever moved it (kde-more.md K1009), so a tab focused but not by a key
/// is looked up as one focused by a key. The file's pictures of a tab
/// focused not by a key were taken after a click, which gives a `QTabBar`
/// no focus (K1009), and show none; the fade on `FOCUSED` (kde-breeze's
/// `tab.tab`) asks for that state on its way out. One not focused is looked
/// up as one focused not by a key, whose pictures show no line, as the
/// file's pictures of a tab with no focus show the same colours wherever it
/// has both; the file has more of them: the fade's state without `FOCUSED`
/// keeps `SELECTED`, which the file pictures focused alone.
fn focus_shown(state: WidgetState) -> WidgetState {
    if state.contains(WidgetState::FOCUSED) {
        state | WidgetState::FOCUS_VISIBLE
    } else {
        (state | WidgetState::FOCUSED).difference(WidgetState::FOCUS_VISIBLE)
    }
}

/// The state of the file's letters.
fn state_of(letters: &Value) -> WidgetState {
    let letters = letters.as_str().expect("a state");
    letters.chars().fold(WidgetState::NONE, |state, letter| {
        state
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
                _ => panic!("no flag {letter}"),
            }
    })
}

fn colour_of(value: &Value) -> [f32; 3] {
    [0, 1, 2].map(|channel| value[channel].as_f64().expect("a channel") as f32)
}

impl Line {
    fn read(value: &Value) -> Self {
        let text = |key: &str| value[key].as_str().expect(key).to_owned();
        let list = |key: &str| value[key].as_array().expect(key);
        let start = value["start"].as_object().expect("start");
        let parts: Vec<String> = start.keys().cloned().collect();
        let states = |of: &Value| parts.iter().map(|part| state_of(&of[part])).collect();
        let layers = |probe: &Value| {
            let layers = probe["layers"].as_array().expect("layers").iter();
            layers
                .map(|layer| {
                    let looks = layer[1].as_array().expect("looks").iter();
                    (
                        layer[0].as_str().expect("a property").to_owned(),
                        looks
                            .map(|look| (state_of(&look[0]), colour_of(&look[1])))
                            .collect(),
                    )
                })
                .collect()
        };
        Self {
            script: text("script"),
            name: text("line"),
            family: text("family"),
            explained: value["explained"].as_u64().expect("a count") as usize,
            start: states(&value["start"]),
            changes: list("changes")
                .iter()
                .map(|change| (change[0].as_i64().expect("ms"), states(&change[1])))
                .collect(),
            probes: value["probes"]
                .as_object()
                .expect("probes")
                .iter()
                .map(|(name, probe)| {
                    let part = probe["part"].as_str().expect("a part");
                    let part = parts.iter().position(|of| of == part).expect("a part");
                    let layers = layers(probe);
                    (name.clone(), Probe { part, layers })
                })
                .collect(),
            readings: list("readings")
                .iter()
                .map(|reading| {
                    (
                        reading[0].as_i64().expect("ms"),
                        reading[1].as_str().expect("a probe").to_owned(),
                        colour_of(&reading[2]),
                    )
                })
                .collect(),
            parts,
        }
    }

    /// Whether a line of a check box or a radio button is the latter's.
    fn is_radio(&self) -> bool {
        self.name.starts_with("rb_") || self.name.starts_with("QRadioButton")
    }

    /// The engines, each with the parts it draws: those of one style are
    /// drawn together, so that of a header's sections one alone goes off.
    fn engines(&self, r: &ResolvedTheme) -> Vec<(Engine, Vec<usize>)> {
        let mut engines: Vec<(Engine, Vec<usize>)> = Vec::new();
        for (i, part) in self.parts.iter().enumerate() {
            if ["list.header", "tab.tab"].contains(&self.family.as_str())
                && let Some((_, parts)) = engines.first_mut()
            {
                parts.push(i);
                continue;
            }
            engines.push((Engine::of(r, self, part), vec![i]));
        }
        engines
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
        let mut kept: Vec<Kept> = engines
            .iter()
            .map(|(_, parts)| Kept {
                clocks: parts.iter().map(|_| Clocks::default()).collect(),
                drawn: vec![Vec::new(); parts.len()],
                group: Group::default(),
                crossing: Crossing::default(),
                check: None,
            })
            .collect();
        let frame = |kept: &mut Vec<Kept>, states: &[WidgetState], ms: i64| {
            for ((engine, parts), kept) in engines.iter().zip(kept) {
                let states: Vec<_> = parts.iter().map(|&part| states[part]).collect();
                engine.frame(kept, &states, instant(ms));
            }
        };
        let mut shown = &self.start;
        frame(&mut kept, shown, first);
        let mut drawn = HashMap::new();
        let mut changes = changes.into_iter().peekable();
        for &ms in times {
            while let Some((at, states)) = changes.next_if(|(at, _)| *at <= ms) {
                shown = states;
                frame(&mut kept, shown, at);
            }
            frame(&mut kept, shown, ms);
            for (i, probe) in probes.iter().enumerate() {
                if let Some(colour) = self.colour(engines, &kept, shown, &self.probes[*probe]) {
                    drawn.insert((ms, i), colour);
                }
            }
        }
        drawn
    }

    /// The colour `probe` shows with the parts at `shown`; `None` where the
    /// file lists no look of a state it is drawn from.
    fn colour(
        &self,
        engines: &[(Engine, Vec<usize>)],
        kept: &[Kept],
        shown: &[WidgetState],
        probe: &Probe,
    ) -> Option<[f32; 3]> {
        let state = shown[probe.part];
        let (engine, kept, at) = engines
            .iter()
            .zip(kept)
            .find_map(|((engine, parts), kept)| {
                let at = parts.iter().position(|&part| part == probe.part)?;
                Some((engine, kept, at))
            })?;
        if let (Engine::Indicator(of), [(property, _)]) = (engine, probe.layers.as_slice())
            && let Some(covered) = &of.covered
            && property == "STROKE"
        {
            let passes = of.passes(state).changing(kept.check);
            return Some(covered.colour(of, &passes.list(state, &kept.drawn[at])));
        }
        let mut sum = [0.0; 3];
        for (property, looks) in &probe.layers {
            for (state, weight) in engine.states(kept, at, state, property) {
                if weight <= 0.0 {
                    continue;
                }
                let state = if self.family == "tab.tab" {
                    focus_shown(state)
                } else {
                    state
                };
                let look = looks
                    .get(&state)
                    .copied()
                    .or_else(|| engine.alike(state, property, looks))?;
                for (sum, channel) in sum.iter_mut().zip(look) {
                    *sum += weight * channel;
                }
            }
        }
        Some(sum)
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
            .map(|(ms, probe, colour)| {
                let probe = probes.iter().position(|of| of == probe);
                (*ms, probe.expect("a probe"), *colour)
            })
            .collect();
        let all = left.len();
        let mut take = |shifts: &[i64], after: i64| {
            let window = |ms: i64| ms - WINDOW.0..=ms + after;
            let mut times: Vec<i64> = left.iter().flat_map(|(ms, ..)| window(*ms)).collect();
            times.sort_unstable();
            times.dedup();
            let drawn = self.replay(engines, shifts, &probes, &times);
            left.retain(|(ms, probe, colour)| {
                !window(*ms).any(|t| {
                    drawn.get(&(t, *probe)).is_some_and(|shown| {
                        shown
                            .iter()
                            .zip(colour)
                            .all(|(shown, read)| (shown - read).abs() <= STEPS)
                    })
                })
            });
            all - left.len()
        };
        let mut explained = take(&vec![0; self.changes.len()], WINDOW.1 + SHIFTS.end());
        for shifts in self.shifts() {
            if explained >= self.explained {
                break;
            }
            explained = take(&shifts, WINDOW.1);
        }
        explained
    }

    /// Every way of taking the events early that keeps their order, the
    /// smallest shifts first.
    fn shifts(&self) -> Vec<Vec<i64>> {
        let mut vectors: Vec<Vec<i64>> = vec![Vec::new()];
        for (i, (ms, _)) in self.changes.iter().enumerate() {
            let before = i.checked_sub(1).map(|i| self.changes[i].0);
            vectors = vectors
                .iter()
                .flat_map(|taken| {
                    SHIFTS
                        .step_by(SHIFT_STEP)
                        .filter(|shift| match (before, taken.last()) {
                            (Some(before), Some(last)) => before - last <= ms - shift,
                            _ => true,
                        })
                        .map(|shift| [taken.as_slice(), &[shift]].concat())
                        .collect::<Vec<_>>()
                })
                .collect();
        }
        vectors.sort_by_key(|shifts| (shifts.iter().max().copied(), shifts.iter().sum::<i64>()));
        vectors
    }
}

/// Gives each indicator's line the looks another line of the same script
/// lists for the same pixel of the same control: one that starts pressed
/// and ends checked does not list the unchecked look its check fades from.
fn share_indicator_looks(lines: &mut [Line]) {
    type Of = (String, bool, String, String);
    let mut known: HashMap<Of, HashMap<WidgetState, [f32; 3]>> = HashMap::new();
    for pass in [false, true] {
        for line in lines.iter_mut() {
            if !line.family.starts_with("checkbox") {
                continue;
            }
            let radio = line.is_radio();
            for (name, probe) in &mut line.probes {
                for (property, looks) in &mut probe.layers {
                    let of = (line.script.clone(), radio, name.clone(), property.clone());
                    let known = known.entry(of).or_default();
                    let (from, to) = if pass {
                        (&*known, looks)
                    } else {
                        (&*looks, known)
                    };
                    for (state, colour) in from {
                        to.entry(*state).or_insert(*colour);
                    }
                }
            }
        }
    }
}

/// Every line of the file.
fn lines() -> Vec<Line> {
    let all = std::fs::read_to_string(SERIES).expect("the measured series");
    let all: Value = serde_json::from_str(&all).expect("the series parses");
    let mut lines: Vec<Line> = all
        .as_array()
        .expect("lines")
        .iter()
        .map(Line::read)
        .collect();
    share_indicator_looks(&mut lines);
    lines
}

/// Replays every line of the families `of`, `count` of them, and fails with
/// those that explain fewer readings than the analysis did.
fn assert_explained(of: &[&str], count: usize) {
    let resolved = |context| Theme::preset(Preset::KdeBreeze).resolve(&context);
    let (light, dark) = (
        resolved(ThemeContext::light()),
        resolved(ThemeContext::dark()),
    );
    let mut read = 0;
    let mut misses = Vec::new();
    for line in lines() {
        if !of.contains(&line.family.as_str()) {
            continue;
        }
        let r = if line.script.contains("[dark") {
            &dark
        } else {
            &light
        };
        read += 1;
        let explained = line.explained(&line.engines(r));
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
    assert_eq!(read, count, "lines of {of:?}");
}

/// The file holds the families the tests below replay and no other.
#[test]
fn every_line_of_the_file_is_replayed() {
    let mut found: BTreeMap<String, usize> = BTreeMap::new();
    for line in lines() {
        *found.entry(line.family).or_default() += 1;
    }
    let found: Vec<(&str, usize)> = found.iter().map(|(of, n)| (of.as_str(), *n)).collect();
    let want = [
        ("at once (combo)", 4),
        ("at once (disable)", 8),
        ("at once (expander)", 18),
        ("at once (nav)", 8),
        ("button.body", 114),
        ("checkbox / radio", 105),
        ("input.field / list.container", 101),
        ("input.step_arrow / combo_box.edit_chevron", 90),
        ("list.header", 36),
        ("scrollbar.thumb", 83),
        ("slider.thumb", 53),
        ("tab.tab", 58),
    ];
    assert_eq!(found, want);
}

/// K193: a push button's and a tool button's line and pressed fill.
#[test]
fn a_button_fades_as_measured() {
    assert_explained(&["button.body"], 114);
}

/// K194: the line of a text field and of the frame round a list.
#[test]
fn a_fields_line_fades_as_measured() {
    assert_explained(&["input.field / list.container"], 101);
}

/// K195: the slider handle's line.
#[test]
fn a_slider_handle_fades_as_measured() {
    assert_explained(&["slider.thumb"], 53);
}

/// K178, K186, K196, K205, K208: the fill and the line while the check
/// changes, the hover line, the pressed fill and the label's focus line of
/// a check box and a radio button.
#[test]
fn a_check_box_fades_as_measured() {
    assert_explained(&["checkbox / radio"], 105);
}

/// K199, K206, K207: the scroll bar's handle and its groove.
#[test]
fn a_scroll_handle_fades_as_measured() {
    assert_explained(&["scrollbar.thumb"], 83);
}

/// K198, K203: a tab's hovered fill and the selected tab's focus line.
#[test]
fn a_tab_fades_as_measured() {
    assert_explained(&["tab.tab"], 58);
}

/// K200: a table's header sections.
#[test]
fn a_header_fades_as_measured() {
    assert_explained(&["list.header"], 36);
}

/// K203: the arrows of a spin box and of an editable combo box, and the
/// line of the field they stand in.
#[test]
fn an_arrow_fades_as_measured() {
    assert_explained(&["input.step_arrow / combo_box.edit_chevron"], 90);
}

/// K197, K201, K202, K204: a combo box's line, an expander header's focus,
/// the change to and from disabled and a breadcrumb's bar, all at once.
#[test]
fn what_has_no_fade_changes_at_once_as_measured() {
    let families = [
        "at once (combo)",
        "at once (expander)",
        "at once (disable)",
        "at once (nav)",
    ];
    assert_explained(&families, 38);
}
