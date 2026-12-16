//! This crate's fades against what Breeze painted, frame by frame: each line of
//! `docs/evidence/breeze-offscreen/2026-12-16/series.json` is one control followed through some
//! events, every frame's pixels read back (kde-more.md K186, K193 to K207). The folder's README
//! states the format and the criterion.
//!
//! The test replays the events on the engine [`FlagFades::of`] runs on ([`Record`],
//! [`LastOff`]), as kde-breeze states each part's fades, and counts the readings the replay
//! explains: at least as many as the analysis the facts rest on explained. A reading (ms,
//! colour) is explained where the events, each taken 0, 2 to 16 ms before the frame that shows
//! it and in their order, give a colour within two steps on every channel at some whole ms from
//! 34 before the reading to 1 after it.
//!
//! The colours are the ones measured on settled pictures, so a miss is a fade's. The lines are
//! replayed on the theme's statements of a part whether or not egui lets this crate draw it.
#![allow(
    clippy::panic,
    clippy::indexing_slicing,
    reason = "a test fails by panicking"
)]

use std::collections::{BTreeMap, HashMap};
use std::ops::{BitAnd, RangeInclusive};

use egui::Id;
use native_theme::{
    FlagFade, IconStated, IndicatorFill, IndicatorPass, PartStated, Preset, ResolvedTheme, Theme,
    ThemeContext, Transition, WidgetState, scrollbar_thumb_line_states,
};
use serde_json::Value;

use super::{FlagFades, LastOff, Motion, ON, Record, check_fade, check_mark};

type TestResult = Result<(), Box<dyn std::error::Error>>;
type States = Vec<(WidgetState, f32)>;
type Rgb = [f32; 3];

const SERIES: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/evidence/breeze-offscreen/2026-12-16/series.json"
);

/// How many ms before the frame that shows it an event may be taken, and the step between two.
const SHIFTS: RangeInclusive<i64> = 0..=16;
const SHIFT_STEP: usize = 2;
/// From how many ms before a reading to how many after it the replay may show its colour.
const WINDOW: (i64, i64) = (34, 1);
/// The steps a channel may be off, and what the file's three decimals may take from a look.
const STEPS: f32 = 2.0 + 0.001;

/// One part's kept fades.
struct Runs<P> {
    fades: Vec<FlagFade<P>>,
    motions: Vec<Option<Motion>>,
}

impl<P> Runs<P>
where
    P: Copy
        + Default
        + PartialEq
        + BitAnd<Output = P>
        + Into<u32>
        + std::fmt::Debug
        + Send
        + Sync
        + 'static,
{
    fn of(r: &ResolvedTheme, fades: &[FlagFade<P>]) -> Result<Self, crate::Unmapped> {
        let motion = |fade: &FlagFade<P>| Motion::of(r, Some(fade.transition), "fades");
        Ok(Self {
            fades: fades.to_vec(),
            motions: fades.iter().map(motion).collect::<Result<_, _>>()?,
        })
    }

    /// The parts `kept`, all drawn from this one, in the frame at `now`, as
    /// [`FlagFades::of`] draws them one after another.
    fn frame(
        &self,
        kept: &mut [Option<Record<P>>],
        last: &mut LastOff<P>,
        states: &[WidgetState],
        now: f64,
    ) -> Vec<FlagFades<P>> {
        let several = kept.len() > 1;
        kept.iter_mut()
            .zip(states)
            .enumerate()
            .map(|(i, (kept, &state))| {
                let (record, off) =
                    Record::turned(kept.take(), &self.fades, &self.motions, state, now);
                *kept = Some(record.clone());
                let mut record = record;
                if several {
                    let earlier = last.earlier(Id::unique(("part", i)), &off);
                    record.end_earlier(&earlier, now);
                }
                let drawn = record.drawn(now);
                FlagFades {
                    fades: self.fades.clone(),
                    state,
                    drawn: drawn.map(|shown| shown.map(|(.., curve)| curve)).collect(),
                }
            })
            .collect()
    }
}

/// What draws a part of a line.
enum Engine {
    /// A part's fades.
    Part(Runs<PartStated>),
    /// The scroll bar handle's, and the weight of its idle line.
    Handle(Runs<PartStated>, Option<f32>),
    /// An indicator's, and its check's ([`FlagFades::check`]).
    Indicator(Runs<PartStated>, Runs<PartStated>, Beside),
    /// An icon's fades.
    Icon(Runs<IconStated>),
    /// A part that states none.
    AtOnce,
}

/// What an indicator is painted by beside its fades.
#[derive(Clone, Copy)]
struct Beside {
    /// Its widget's `checked_fill_alpha`.
    alpha: Option<f32>,
    /// Its widget's `hover_line_over`.
    over: Option<bool>,
    pixel: Pixel,
}

/// The pixel read of an indicator's line.
#[derive(Clone, Copy)]
struct Pixel {
    /// The shares of it that the fill and the line of a pass cover, as Breeze drew them alone
    /// (kde-more.md K211's run: the pixel 2 logical px right of the indicator's corner, on its
    /// middle row).
    filled: f32,
    lined: f32,
    /// What the indicator lies on.
    window: Option<Rgb>,
}

impl Pixel {
    fn of(line: &Line, r: &ResolvedTheme) -> Self {
        let twice = line.script.contains("_x2");
        let (filled, lined) = match (line.is_radio(), twice) {
            (false, false) => (0.502, 1.0),
            (false, true) => (0.0, 1.0),
            (true, false) => (0.451, 0.9529),
            (true, true) => (0.0, 0.9529),
        };
        // the runs `light` and `dark` are in the preset's own two schemes
        let own = ["light", "dark"].contains(&line.scheme());
        let window = r.colors.window.background.filter(|_| own);
        Self {
            filled,
            lined,
            window: window.map(|c| [c.r, c.g, c.b].map(|channel| 255.0 * channel)),
        }
    }

    /// The colour of the line itself, of `settled`, what the pixel shows at rest with it laid
    /// `times` times over `fill`.
    fn line(self, settled: Rgb, fill: Rgb, times: i32) -> Option<Rgb> {
        if self.lined == 1.0 {
            return Some(settled);
        }
        let ground = mixed(self.window?, fill, self.filled);
        let left = (1.0 - self.lined).powi(times);
        Some(std::array::from_fn(|i| {
            (settled[i] - left * ground[i]) / (1.0 - left)
        }))
    }

    /// What the pixel shows under `passes`, laid one over the other, with `fill` the fill and
    /// `line` the line at a state.
    fn under(
        self,
        passes: &[IndicatorPass],
        fill: impl Fn(WidgetState) -> Option<Rgb>,
        line: impl Fn(WidgetState) -> Option<Rgb>,
    ) -> Option<Rgb> {
        let mut shown: Option<Rgb> = self.window;
        for pass in passes {
            let (under, opacity) = match &pass.fill {
                Some(IndicatorFill::Looks(states)) => (Some(summed(states, &fill)?), 1.0),
                Some(IndicatorFill::LineColor { states, alpha }) => {
                    (Some(summed(states, &line)?), *alpha)
                }
                _ => (None, 0.0),
            };
            let over = summed(&pass.line, &line)?;
            // a line that covers the pixel whole leaves nothing of what it lies on
            let before = shown.or(under).unwrap_or(over);
            let filled = under.map_or(before, |under| {
                mixed(before, under, opacity * pass.opacity * self.filled)
            });
            shown = Some(mixed(filled, over, pass.opacity * self.lined));
        }
        shown
    }
}

/// `a` with `share` of it `b`'s.
fn mixed(a: Rgb, b: Rgb, share: f32) -> Rgb {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * share)
}

/// The colours `look` gives at `states`, summed by weight.
fn summed(states: &[(WidgetState, f32)], look: impl Fn(WidgetState) -> Option<Rgb>) -> Option<Rgb> {
    states.iter().try_fold([0.0; 3], |sum, &(state, weight)| {
        let look = look(state)?;
        Some(std::array::from_fn(|i| sum[i] + weight * look[i]))
    })
}

/// What an engine keeps of its parts between frames.
#[derive(Default)]
struct Kept {
    part: Vec<Option<Record<PartStated>>>,
    check: Vec<Option<Record<PartStated>>>,
    /// The state each indicator is on in, or was last.
    mark: Vec<Option<WidgetState>>,
    icon: Vec<Option<Record<IconStated>>>,
    last: LastOff<PartStated>,
    last_icon: LastOff<IconStated>,
}

impl Kept {
    fn of(parts: usize) -> Self {
        let none = || std::iter::repeat_with(|| None).take(parts);
        Self {
            part: none().collect(),
            check: none().collect(),
            mark: vec![None; parts],
            icon: std::iter::repeat_with(|| None).take(parts).collect(),
            ..Self::default()
        }
    }
}

/// One part in one frame.
enum Shown {
    Part(FlagFades),
    Handle(FlagFades, Option<f32>),
    Indicator(FlagFades, Option<(WidgetState, f32)>, Beside),
    Icon(FlagFades<IconStated>),
    AtOnce(WidgetState),
}

/// The family of the check boxes' and the radio buttons' lines.
const INDICATORS: &str = "checkbox / radio";

impl Engine {
    /// The engine of the part `part` of `line`.
    fn of(r: &ResolvedTheme, line: &Line, part: &str) -> Result<Self, crate::Unmapped> {
        let none = WidgetState::NONE;
        let runs = |style: native_theme::PartStyle| {
            Runs::of(r, style.stated_fades().ok_or(crate::Unmapped("fades"))?)
        };
        let icon = |style: native_theme::IconStyle| {
            Runs::of(r, style.stated_fades().ok_or(crate::Unmapped("fades"))?)
        };
        let at_once = |style: native_theme::PartStyle| match style.stated_fades() {
            None | Some([]) => Ok(Self::AtOnce),
            Some(_) => Err(crate::Unmapped("a part drawn at once states fades")),
        };
        let indicator = |style: native_theme::PartStyle, transition: Option<Transition>, stated| {
            let (alpha, over) = stated;
            let check = Runs::of(r, transition.map(check_fade).as_slice())?;
            let pixel = Pixel::of(line, r);
            let beside = Beside { alpha, over, pixel };
            Ok(Self::Indicator(runs(style)?, check, beside))
        };
        let radio = line.is_radio();
        match (line.family.as_str(), part) {
            // `tool_*` is a tool bar's button; `toolbutton_*` a plain one given the focus, which
            // a tool bar's does not take: its line is the push button's (K193)
            ("button.body", _) if line.name.starts_with("tool_") => {
                Ok(Self::Part(runs(r.toolbar.button(none))?))
            }
            ("button.body", _) => Ok(Self::Part(runs(r.button.body(none))?)),
            ("input.field / list.container", _) if line.name.starts_with("vf_") => {
                Ok(Self::Part(runs(r.list.container(none))?))
            }
            ("input.field / list.container", _) => Ok(Self::Part(runs(r.input.field(none))?)),
            ("slider.thumb", _) => Ok(Self::Part(runs(r.slider.thumb(none))?)),
            (INDICATORS, "i") if radio => {
                let style = r.radio.indicator(none);
                let transition = style.transition;
                let stated = (r.radio.checked_fill_alpha, r.radio.hover_line_over);
                indicator(style, transition, stated)
            }
            (INDICATORS, "i") => {
                let style = r.checkbox.indicator(none);
                let transition = style.transition;
                let stated = (r.checkbox.checked_fill_alpha, r.checkbox.hover_line_over);
                indicator(style, transition, stated)
            }
            (INDICATORS, _) if radio => Ok(Self::Part(runs(r.radio.container(none))?)),
            (INDICATORS, _) => Ok(Self::Part(runs(r.checkbox.container(none))?)),
            ("scrollbar.thumb", "h") => Ok(Self::Handle(
                runs(r.scrollbar.thumb(none))?,
                r.scrollbar.idle_line_weight,
            )),
            ("scrollbar.thumb", _) => at_once(r.scrollbar.track(none)),
            ("list.header", _) => Ok(Self::Part(runs(r.list.header(none))?)),
            ("tab.tab", _) => Ok(Self::Part(runs(r.tab.tab(none))?)),
            (_, "up" | "down") => Ok(Self::Icon(icon(r.input.step_arrow(none))?)),
            (_, "arrow") => Ok(Self::Icon(icon(r.combo_box.edit_chevron(none))?)),
            (_, "frame") => Ok(Self::Part(runs(r.input.field(none))?)),
            ("at once (combo)", _) => Ok(Self::Part(runs(r.combo_box.field(none))?)),
            ("at once (expander)", _) => at_once(r.expander.header(none)),
            ("at once (disable)", _) if line.name.starts_with("dis_button") => {
                Ok(Self::Part(runs(r.button.body(none))?))
            }
            ("at once (disable)", _) => Ok(Self::Part(runs(r.input.field(none))?)),
            _ => Err(crate::Unmapped("a part this connector does not draw")),
        }
    }

    /// The parts `kept`, all drawn by this engine, in the frame at `now`.
    fn frame(&self, kept: &mut Kept, states: &[WidgetState], now: f64) -> Vec<Shown> {
        match self {
            Self::Part(runs) => {
                let fades = runs.frame(&mut kept.part, &mut kept.last, states, now);
                fades.into_iter().map(Shown::Part).collect()
            }
            Self::Handle(runs, idle) => {
                let fades = runs.frame(&mut kept.part, &mut kept.last, states, now);
                let shown = |fades| Shown::Handle(fades, *idle);
                fades.into_iter().map(shown).collect()
            }
            Self::Indicator(runs, check, beside) => {
                let fades = runs.frame(&mut kept.part, &mut kept.last, states, now);
                let mut none = LastOff::default();
                let checks = check.frame(&mut kept.check, &mut none, states, now);
                let parts = fades.into_iter().zip(checks).zip(&mut kept.mark);
                parts
                    .map(|((fades, checks), last)| {
                        let mark = check_mark(*last, checks.state);
                        *last = Some(mark);
                        let check = checks.progress(0).map(|come| (mark, come));
                        Shown::Indicator(fades, check, *beside)
                    })
                    .collect()
            }
            Self::Icon(runs) => {
                let fades = runs.frame(&mut kept.icon, &mut kept.last_icon, states, now);
                fades.into_iter().map(Shown::Icon).collect()
            }
            Self::AtOnce => states.iter().copied().map(Shown::AtOnce).collect(),
        }
    }
}

impl Shown {
    /// The states `property` (the file's name for it) is drawn from, each with its weight.
    fn states(&self, property: &str) -> States {
        let part = match property {
            "FILL" => PartStated::FILL,
            "STROKE" => PartStated::STROKE,
            "FOCUS" => PartStated::FOCUS,
            "SHADOW" => PartStated::SHADOWS,
            // an icon's colour, a text's, and the ring round an indicator: none of a part's
            _ => PartStated::default(),
        };
        match self {
            Self::Part(fades) if part == PartStated::default() => vec![(fades.state, 1.0)],
            Self::Part(fades) => fades.states(part),
            Self::Handle(fades, idle) if property == "STROKE" => {
                scrollbar_thumb_line_states(&fades.fades, fades.state, &fades.drawn, *idle)
            }
            Self::Handle(fades, _) => fades.states(part),
            Self::Indicator(fades, check, beside) if part == PartStated::FILL => {
                let mut drawn = States::new();
                for pass in fades.indicator_passes(*check, beside.alpha, beside.over) {
                    // a translucent fill's look is measured on the first pass's
                    let Some(
                        IndicatorFill::LineColor { states, .. } | IndicatorFill::Looks(states),
                    ) = pass.fill
                    else {
                        continue;
                    };
                    for (_, weight) in &mut drawn {
                        *weight *= 1.0 - pass.opacity;
                    }
                    drawn.extend(states.iter().map(|&(x, w)| (x, w * pass.opacity)));
                }
                drawn
            }
            Self::Indicator(fades, ..) => vec![(fades.state, 1.0)],
            Self::Icon(fades) if property == "COLOR" => fades.states(IconStated::COLOR),
            Self::Icon(fades) => vec![(fades.state, 1.0)],
            Self::AtOnce(state) => vec![(*state, 1.0)],
        }
    }
}

/// An indicator's look of `property` at `state`, or at a state that looks the same: the passes
/// lay looks the file names no state for. The focus shows in neither property, the hovered line
/// is one whatever the check, and the hover does not show in the fill nor the press in the line.
fn indicator_look<'a>(
    property: &str,
    looks: &'a HashMap<WidgetState, Rgb>,
    state: WidgetState,
) -> Option<&'a Rgb> {
    let shows = |state: WidgetState| match property {
        "STROKE" if state.contains(WidgetState::HOVER) => WidgetState::HOVER,
        "STROKE" => state & (ON | WidgetState::DISABLED),
        _ => state & (ON | WidgetState::PRESSED | WidgetState::DISABLED),
    };
    let same = || looks.iter().find(|(of, _)| shows(**of) == shows(state));
    looks.get(&state).or_else(|| same().map(|(_, look)| look))
}

/// A pixel read in every frame: the part it lies on and what is laid there.
#[derive(Clone)]
struct Probe {
    part: usize,
    /// Each property's share of the pixel's colour by state; they add up.
    layers: Vec<(String, HashMap<WidgetState, Rgb>)>,
}

/// One measured line.
#[derive(Clone)]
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
    readings: Vec<(i64, String, Rgb)>,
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

fn color_of(value: &Value) -> Option<Rgb> {
    let channel = |i: usize| Some(value.get(i)?.as_f64()? as f32);
    Some([channel(0)?, channel(1)?, channel(2)?])
}

impl Line {
    fn read(value: &Value) -> Result<Self, String> {
        let text = |key: &str| {
            let text = value.get(key).and_then(Value::as_str);
            text.map(str::to_owned).ok_or(format!("no {key}"))
        };
        let list = |key: &str| {
            let list = value.get(key).and_then(Value::as_array);
            list.ok_or(format!("no {key}"))
        };
        let start = value.get("start").ok_or("no start")?;
        let parts: Vec<String> = start
            .as_object()
            .ok_or("no parts")?
            .keys()
            .cloned()
            .collect();
        let states = |of: &Value| {
            let state =
                |part: &String| state_of(of.get(part).and_then(Value::as_str).ok_or("no state")?);
            parts.iter().map(state).collect::<Result<Vec<_>, String>>()
        };
        let mut changes = Vec::new();
        for change in list("changes")? {
            let ms = change.get(0).and_then(Value::as_i64).ok_or("no ms")?;
            changes.push((ms, states(change.get(1).ok_or("no states")?)?));
        }
        let mut probes = HashMap::new();
        let all = value.get("probes").and_then(Value::as_object);
        for (name, probe) in all.ok_or("no probes")? {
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
                    looks.insert(state_of(state)?, color);
                }
                layers.push((property.to_owned(), looks));
            }
            let part = part.ok_or("no part")?;
            probes.insert(name.clone(), Probe { part, layers });
        }
        let mut readings = Vec::new();
        for reading in list("readings")? {
            let ms = reading.get(0).and_then(Value::as_i64).ok_or("no ms")?;
            let probe = reading.get(1).and_then(Value::as_str).ok_or("no probe")?;
            let color = reading.get(2).and_then(color_of).ok_or("no colour")?;
            readings.push((ms, probe.to_owned(), color));
        }
        let explained = value.get("explained").and_then(Value::as_u64);
        Ok(Self {
            script: text("script")?,
            name: text("line")?,
            family: text("family")?,
            explained: explained.ok_or("no count")? as usize,
            start: states(start)?,
            parts,
            changes,
            probes,
            readings,
        })
    }

    fn is_radio(&self) -> bool {
        self.name.starts_with("rb_") || self.name.starts_with("QRadioButton")
    }

    /// The colour scheme of the run: `light` of `m1 [light_x1]`.
    fn scheme(&self) -> &str {
        let run = self.script.split('[').nth(1).unwrap_or_default();
        run.split('_').next().unwrap_or_default()
    }

    /// Gives an indicator's probes that name no unchecked look the one a line of `others` at rest
    /// names, of the same widget and scheme: a check that comes on fades from it, also in a line
    /// that starts pressed.
    fn take_rest(&mut self, others: &[Line]) {
        let (radio, scheme) = (self.is_radio(), self.scheme().to_owned());
        for probe in self.probes.values_mut() {
            for (property, looks) in &mut probe.layers {
                if indicator_look(property, looks, WidgetState::NONE).is_some() {
                    continue;
                }
                let alike = others
                    .iter()
                    .filter(|of| of.is_radio() == radio && of.scheme() == scheme);
                let mut layers = alike.flat_map(|of| of.probes.values().flat_map(|p| &p.layers));
                let rest = layers.find_map(|(of, looks)| {
                    let rest = looks.get(&WidgetState::NONE).copied();
                    rest.filter(|_| of == property)
                });
                looks.extend(rest.map(|rest| (WidgetState::NONE, rest)));
            }
        }
    }

    /// The engines, each with the parts it draws: a header's sections and a bar's tabs are
    /// drawn together, so that one of them alone goes off.
    fn engines(&self, r: &ResolvedTheme) -> Result<Vec<(Engine, Vec<usize>)>, crate::Unmapped> {
        if ["list.header", "tab.tab"].contains(&self.family.as_str()) {
            return Ok(vec![(
                Engine::of(r, self, "")?,
                (0..self.parts.len()).collect(),
            )]);
        }
        let parts = self.parts.iter().enumerate();
        parts
            .map(|(i, part)| Ok((Engine::of(r, self, part)?, vec![i])))
            .collect()
    }

    /// The colour of each of `probes` at each of the rising `times`, the changes taken `shifts`
    /// ms early.
    fn replay(
        &self,
        engines: &[(Engine, Vec<usize>)],
        shifts: &[i64],
        probes: &[&str],
        times: &[i64],
    ) -> HashMap<(i64, usize), Rgb> {
        let changes = self.changes.iter().zip(shifts);
        let mut changes = changes
            .map(|((ms, states), shift)| (ms - shift, states))
            .peekable();
        let first = times.first().copied().unwrap_or_default();
        let first = first.min(changes.peek().map_or(first, |(ms, _)| *ms)) - 1;
        let mut kept: Vec<Kept> = engines.iter().map(|(_, of)| Kept::of(of.len())).collect();
        let mut frame = |states: &[WidgetState], ms: i64| {
            let now = (ms - first) as f64 / 1000.0;
            engines
                .iter()
                .zip(&mut kept)
                .map(|((engine, parts), kept)| {
                    let states: Vec<_> = parts.iter().map(|&part| states[part]).collect();
                    engine.frame(kept, &states, now)
                })
                .collect::<Vec<_>>()
        };
        let mut states = &self.start;
        let _ = frame(states, first);
        let mut drawn = HashMap::new();
        for &ms in times {
            while let Some((at, changed)) = changes.next_if(|(at, _)| *at <= ms) {
                states = changed;
                let _ = frame(states, at);
            }
            let shown = frame(states, ms);
            for (i, probe) in probes.iter().enumerate() {
                if let Some(color) = self.color(engines, &shown, probe) {
                    drawn.insert((ms, i), color);
                }
            }
        }
        drawn
    }

    /// The looks of `property` of the part `part`, read on any of its pixels.
    fn looks(&self, property: &str, part: usize) -> Option<&HashMap<WidgetState, Rgb>> {
        let of_part = self.probes.values().filter(|probe| probe.part == part);
        let mut layers = of_part.flat_map(|probe| &probe.layers);
        layers.find_map(|(of, looks)| (of == property).then_some(looks))
    }

    /// What `probe` shows in a frame; `None` where the file has no look of a state it needs.
    fn color(
        &self,
        engines: &[(Engine, Vec<usize>)],
        shown: &[Vec<Shown>],
        probe: &str,
    ) -> Option<Rgb> {
        let probe = self.probes.get(probe)?;
        let shown = engines.iter().zip(shown).find_map(|((_, parts), shown)| {
            let at = parts.iter().position(|&part| part == probe.part)?;
            shown.get(at)
        })?;
        let mut sum = [0.0; 3];
        for (property, looks) in &probe.layers {
            if let (Shown::Indicator(fades, check, beside), "STROKE") = (shown, property.as_str()) {
                let passes = fades.indicator_passes(*check, beside.alpha, beside.over);
                let fills = self.looks("FILL", probe.part)?;
                let fill = |state| indicator_look("FILL", fills, state).copied();
                let line = |state: WidgetState| {
                    let settled = *indicator_look(property, looks, state)?;
                    let times = if state.intersects(ON) { 2 } else { 1 };
                    beside.pixel.line(settled, fill(state)?, times)
                };
                let line = beside.pixel.under(&passes, fill, line)?;
                sum = std::array::from_fn(|i| sum[i] + line[i]);
                continue;
            }
            for (state, weight) in shown.states(property) {
                if weight > 0.0 {
                    let look = match shown {
                        Shown::Indicator(..) => indicator_look(property, looks, state),
                        _ => looks.get(&state),
                    }?;
                    for (sum, channel) in sum.iter_mut().zip(look) {
                        *sum += weight * channel;
                    }
                }
            }
        }
        Some(sum)
    }

    /// How many readings the replay explains: first every event taken equally early, which
    /// reads the one replay up to 16 ms further on; then each event on its own, until
    /// [`Self::explained`] are.
    fn replayed(&self, engines: &[(Engine, Vec<usize>)]) -> usize {
        let mut probes: Vec<&str> = self.probes.keys().map(String::as_str).collect();
        probes.sort_unstable();
        let mut left: Vec<(i64, usize, Rgb)> = self
            .readings
            .iter()
            .filter_map(|(ms, probe, color)| {
                Some((*ms, probes.iter().position(|of| of == probe)?, *color))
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
                        let off = |(shown, read): (&f32, &f32)| (shown - read).abs();
                        shown.iter().zip(color).map(off).all(|off| off <= STEPS)
                    })
                })
            });
            all - left.len()
        };
        let mut explained = take(&vec![0; self.changes.len()], WINDOW.1 + SHIFTS.end());
        let shifts: Vec<i64> = SHIFTS.step_by(SHIFT_STEP).collect();
        let mut vectors: Vec<Vec<i64>> = vec![Vec::new()];
        for (i, (ms, _)) in self.changes.iter().enumerate() {
            let before = i.checked_sub(1).map(|i| self.changes[i].0);
            let in_order = |taken: &[i64], shift: i64| match (before, taken.last()) {
                (Some(before), Some(last)) => before - last <= ms - shift,
                _ => true,
            };
            vectors = vectors
                .iter()
                .flat_map(|taken| {
                    let shifts = shifts.iter().filter(|shift| in_order(taken, **shift));
                    shifts.map(|shift| [taken.as_slice(), &[*shift]].concat())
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

/// Replays every line of the families `of` that `replayed` lets through, `lines` of them, and
/// fails with those that explain fewer readings than the analysis did.
fn assert_explained(of: &[&str], lines: usize, replayed: impl Fn(&Line) -> bool) -> TestResult {
    let theme = Theme::preset(Preset::KdeBreeze);
    let (light, dark) = (ThemeContext::light(), ThemeContext::dark());
    let (light, dark) = (theme.resolve(&light), theme.resolve(&dark));
    let all: Value = serde_json::from_str(&std::fs::read_to_string(SERIES)?)?;
    let mut read = 0;
    let mut misses = Vec::new();
    let all = all.as_array().ok_or("no lines")?;
    let all = all.iter().map(Line::read).collect::<Result<Vec<_>, _>>()?;
    let indicators: Vec<Line> = all
        .iter()
        .filter(|line| line.family == INDICATORS)
        .cloned()
        .collect();
    for mut line in all {
        if !of.contains(&line.family.as_str()) || !replayed(&line) {
            continue;
        }
        read += 1;
        if line.family == INDICATORS {
            line.take_rest(&indicators);
        }
        let r = if line.scheme() == "dark" {
            &dark
        } else {
            &light
        };
        let explained = line.replayed(&line.engines(r).map_err(|e| format!("{e:?}"))?);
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

/// Whether the check changes in `line`.
fn checks(line: &Line) -> bool {
    let checked = |states: &[WidgetState]| states.iter().any(|s| s.contains(WidgetState::CHECKED));
    let mut changes = line.changes.iter();
    changes.any(|(_, states)| checked(states) != checked(&line.start))
}

/// The file holds the families the tests below replay, each with the lines they replay, and one
/// they leave out by its name.
#[test]
fn every_line_of_the_file_is_replayed_or_left_out_by_name() -> TestResult {
    let all: Value = serde_json::from_str(&std::fs::read_to_string(SERIES)?)?;
    let mut found: BTreeMap<String, usize> = BTreeMap::new();
    for value in all.as_array().ok_or("no lines")? {
        *found.entry(Line::read(value)?.family).or_default() += 1;
    }
    let found: Vec<(&str, usize)> = found.iter().map(|(of, n)| (of.as_str(), *n)).collect();
    let replayed_or_left_out = [
        ("at once (combo)", 4),
        ("at once (disable)", 8),
        ("at once (expander)", 18),
        // left out: the connector has no breadcrumb
        ("at once (nav)", 8),
        ("button.body", 114),
        // 65 while the check stays, 40 while it changes
        (INDICATORS, 65 + 40),
        ("input.field / list.container", 101),
        ("input.step_arrow / combo_box.edit_chevron", 90),
        ("list.header", 36),
        ("scrollbar.thumb", 83),
        ("slider.thumb", 53),
        ("tab.tab", 58),
    ];
    assert_eq!(found, replayed_or_left_out);
    Ok(())
}

/// K193: a push button's and a tool button's line and pressed fill.
#[test]
fn a_button_fades_as_measured() -> TestResult {
    assert_explained(&["button.body"], 114, |_| true)
}

/// K194: the line of a text field and of the frame round a list.
#[test]
fn a_fields_line_fades_as_measured() -> TestResult {
    assert_explained(&["input.field / list.container"], 101, |_| true)
}

/// K195: the slider handle's line.
#[test]
fn a_slider_handle_fades_as_measured() -> TestResult {
    assert_explained(&["slider.thumb"], 53, |_| true)
}

/// K186, K196, K205: the hover line, the pressed fill and the label's focus line of a check box
/// and a radio button.
#[test]
fn a_check_box_fades_as_measured() -> TestResult {
    assert_explained(&[INDICATORS], 65, |line| !checks(line))
}

/// K178, K179, K211: the same while the check changes.
#[test]
fn a_check_box_fades_as_measured_while_its_check_changes() -> TestResult {
    assert_explained(&[INDICATORS], 40, checks)
}

/// K199, K206, K207: the scroll bar's handle and its groove.
#[test]
fn a_scroll_handle_fades_as_measured() -> TestResult {
    assert_explained(&["scrollbar.thumb"], 83, |_| true)
}

/// K198, K203: a tab's hovered fill and the selected tab's focus line.
#[test]
fn a_tab_fades_as_measured() -> TestResult {
    assert_explained(&["tab.tab"], 58, |_| true)
}

/// K200: a table's header sections.
#[test]
fn a_header_fades_as_measured() -> TestResult {
    assert_explained(&["list.header"], 36, |_| true)
}

/// K203: the arrows of a spin box and of an editable combo box, and the line of the field they
/// stand in.
#[test]
fn an_arrow_fades_as_measured() -> TestResult {
    let family = "input.step_arrow / combo_box.edit_chevron";
    assert_explained(&[family], 90, |_| true)
}

/// K197, K201, K202: a combo box's line, an expander header's focus and the change to and from
/// disabled, all at once. The file's eight lines of a breadcrumb's bar (K204) are left out: the
/// connector has no breadcrumb.
#[test]
fn what_has_no_fade_changes_at_once_as_measured() -> TestResult {
    let families = ["at once (combo)", "at once (expander)", "at once (disable)"];
    assert_explained(&families, 30, |_| true)
}
