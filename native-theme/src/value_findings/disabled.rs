//! A disabled control does not answer the pointer: over every preset, scheme
//! and contrast, and every ruled part of the serialised theme.

use super::*;

use crate::query::Contrast;

/// A disabled part's look under the pointer that was measured, of kde-breeze.
#[derive(Debug)]
struct Measured {
    part: &'static str,
    /// The states it was measured in, besides `DISABLED` and the pointer's.
    held: &'static [&'static str],
    /// The states it does not answer in.
    unless: &'static [&'static str],
    /// The axis it was measured on, as a query writes it; none where the part
    /// answers on every one it has.
    axis: Option<&'static str>,
    /// Whether it answers a held button too, the pointer not told.
    pressed: bool,
}

impl Measured {
    /// `part` under the pointer, whatever else it holds.
    const fn hovered(part: &'static str) -> Self {
        Self {
            part,
            held: &[],
            unless: &[],
            axis: None,
            pressed: false,
        }
    }

    /// Whether it is the look of `name` at `held` and `axes` under `pointer`.
    fn is(&self, name: &str, held: &BTreeSet<String>, axes: &str, pointer: &[&str]) -> bool {
        self.part == name
            && self.held.iter().all(|state| held.contains(*state))
            && !self.unless.iter().any(|state| held.contains(*state))
            && self
                .axis
                .is_none_or(|axis| axes.split(", ").any(|asked| asked == axis))
            && (self.pressed || pointer.contains(&"hover"))
    }
}

/// The looks measured, kde-more.md K223's, the rows' K219, K222 and K479.
const MEASURED: &[Measured] = &[
    Measured::hovered("breadcrumb.container"),
    // the flat default button alone
    Measured {
        held: &["default"],
        unless: &["checked"],
        axis: Some("variant=flat"),
        ..Measured::hovered("button.body")
    },
    Measured {
        pressed: true,
        ..Measured::hovered("list.highlight")
    },
    Measured {
        unless: &["selected"],
        ..Measured::hovered("segmented_control.segment")
    },
    Measured {
        pressed: true,
        ..Measured::hovered("sidebar.item")
    },
    Measured::hovered("switch.thumb"),
    // the on track keeps its line
    Measured {
        unless: &["checked"],
        ..Measured::hovered("switch.track")
    },
    Measured {
        unless: &["checked"],
        ..Measured::hovered("tag.container")
    },
];

/// The queries of a ruled part, `rules` the serialised rule set: every set of
/// states a rule of it asks for besides the pointer's and `DISABLED`, and
/// none, with every set of axes a rule of it asks for, and none.
fn queries(rules: &Json) -> Result<BTreeSet<(BTreeSet<String>, String)>, String> {
    let mut held = BTreeSet::from([BTreeSet::new()]);
    let mut axes = BTreeSet::from([String::new()]);
    for rule in rules
        .get("rules")
        .and_then(Json::as_array)
        .into_iter()
        .flatten()
    {
        let states = rule.get("states").and_then(Json::as_array);
        held.insert(
            states
                .into_iter()
                .flatten()
                .filter_map(Json::as_str)
                .filter(|state| !["hover", "pressed", "disabled"].contains(state))
                .map(str::to_owned)
                .collect(),
        );
        let mut asked = Vec::new();
        for axis in [
            "variant",
            "shape",
            "alternate",
            "size",
            "surface",
            "position",
            "orientation",
        ] {
            match rule.get(axis) {
                None => {}
                Some(Json::String(value)) => asked.push(format!("{axis}={value}")),
                Some(Json::Bool(value)) => asked.push(format!("{axis}={value}")),
                Some(other) => return Err(format!("the axis `{axis}` is {other}")),
            }
        }
        axes.insert(asked.join(", "));
    }
    let every = held
        .iter()
        .flat_map(|held| axes.iter().map(|axes| (held.clone(), axes.clone())));
    Ok(every.collect())
}

/// The query of `held` and `axes`, `DISABLED` and `pointer` with them, as
/// [`Query::parse`] reads one.
fn query(held: &BTreeSet<String>, pointer: &[&str], axes: &str) -> String {
    let states: Vec<&str> = held
        .iter()
        .map(String::as_str)
        .chain(["disabled"])
        .chain(pointer.iter().copied())
        .collect();
    let states = states.join("|");
    if axes.is_empty() {
        states
    } else {
        format!("{states}; {axes}")
    }
}

/// Every ruled part of every preset, light and dark, at normal and at high
/// contrast, looks disabled, under the pointer and pressed, as it does away
/// from it, whatever other state it holds: but for the looks of kde-breeze
/// that were measured ([`MEASURED`]).
#[test]
fn a_disabled_control_does_not_answer_the_pointer() -> TestResult {
    let mut wrong = BTreeSet::new();
    let mut answers = BTreeSet::new();
    let mut parts = 0;
    for &preset in Preset::ALL {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            for contrast in [Contrast::Normal, Contrast::Increased, Contrast::High] {
                let theme = Theme::preset(preset).resolve(&ctx.clone().with_contrast(contrast));
                let at = format!("{preset:?} {:?} {contrast:?}", theme.scheme());
                let root = json(&theme)?;
                let widgets = root.as_object().ok_or("a theme is an object")?;
                for (widget, fields) in widgets {
                    let fields = fields.as_object().into_iter().flatten();
                    let ruled_parts = fields.filter(|(_, part)| part.get("base").is_some());
                    // the window's parts are read by the caption button's kind, below
                    for (part, rules) in ruled_parts.filter(|_| widget != "window") {
                        parts += 1;
                        for (held, axes) in queries(rules)? {
                            let look = |pointer: &[&str]| {
                                ruled(&theme, widget, part, &query(&held, pointer, &axes))
                                    .map(|(style, _)| style)
                            };
                            let rest = look(&[])?;
                            for pointer in [&["hover"][..], &["pressed"], &["hover", "pressed"]] {
                                if look(pointer)? == rest {
                                    continue;
                                }
                                let name = format!("{widget}.{part}");
                                let measured = MEASURED
                                    .iter()
                                    .find(|look| look.is(&name, &held, &axes, pointer))
                                    .filter(|_| preset == Preset::KdeBreeze);
                                if let Some(look) = measured {
                                    answers.insert(look.part);
                                } else {
                                    let query = query(&held, pointer, &axes);
                                    wrong.insert(format!("{at}: {name}({query})"));
                                }
                            }
                        }
                    }
                }
                for kind in [
                    CaptionButtonKind::Close,
                    CaptionButtonKind::Minimize,
                    CaptionButtonKind::Maximize,
                    CaptionButtonKind::Restore,
                ] {
                    let off = WidgetState::DISABLED;
                    let look = |state| {
                        let button = theme.window.caption_button(kind, state);
                        (button, theme.window.caption_icon(kind, state))
                    };
                    for pointer in [WidgetState::HOVER, WidgetState::PRESSED] {
                        if json(look(off | pointer))? != json(look(off))? {
                            wrong.insert(format!("{at}: window.{kind:?} {pointer:?}"));
                        }
                    }
                }
            }
        }
    }
    assert!(parts > 0, "no ruled part");
    let wrong: Vec<String> = wrong.into_iter().collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    let stale: Vec<_> = MEASURED
        .iter()
        .filter(|look| !answers.contains(look.part))
        .collect();
    assert!(
        stale.is_empty(),
        "measured, but the theme states none: {stale:?}"
    );
    Ok(())
}
