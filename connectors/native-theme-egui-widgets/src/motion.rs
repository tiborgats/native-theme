//! The changes of a part's fill and line from one state to another (the 0.8.3 spec, E16): by the
//! fades the part states ([`FlagFades`]), else from the look shown to the new state's over its
//! `transition` ([`fade`]).

use native_theme_egui::native_theme::{
    ButtonQuery, PartStated, PartStyle, ResolvedTheme, Transition, WidgetState,
};
use native_theme_egui::{FlagFades, Motion, Note, egui, fade};

/// What of a part its box shows: its fill, transparent where it has none, and its line,
/// `Stroke::NONE` where it has none.
pub(crate) type Shown = (egui::Color32, egui::Stroke);

/// What the part `id` shows in this pass, at `state`, and whether that is on its way: `look` is
/// what it shows at a state, `rest` the part at its base, which states its fades, and `now` the
/// part at `state`, which states the transition it goes there by. What no fade names changes at
/// once, as does everything where the theme states neither, or the user asked for less motion.
/// `among` is the widget `id` is one of several like parts of ([`FlagFades::of`]).
///
/// Call it once per pass for an `id`, in every pass the part is drawn in.
pub(crate) fn shown(
    ctx: &egui::Context,
    (id, among): (egui::Id, Option<egui::Id>),
    r: &ResolvedTheme,
    (rest, now): (&PartStyle, &PartStyle),
    state: WidgetState,
    mut look: impl FnMut(WidgetState) -> Shown,
) -> (Shown, bool) {
    let target = look(state);
    let Some(fades) = rest.stated_fades() else {
        let motion = Motion::of(r, now.transition, "").ok().flatten();
        let shown = fade(ctx, id, target, motion);
        return (shown, shown != target);
    };
    let fades = FlagFades::of(ctx, (id, among), r, fades, state);
    if !fades.is_drawn() {
        return (target, false);
    }
    let fill = fades.color(PartStated::FILL, |state| Some(look(state).0));
    let line = fades.line(|state| Some(look(state).1));
    let shown = (fill.unwrap_or(target.0), line.unwrap_or(target.1));
    (shown, true)
}

/// The transition a part goes to `now`, its look at a state, by beside its fades, as an
/// indicator's check and a switch's thumb do; none where `rest`, the part at its base, states
/// that it has no fades, which is every change at once.
pub(crate) fn way(rest: &PartStyle, now: &PartStyle) -> Option<Transition> {
    let at_once = rest.stated_fades().is_some_and(<[_]>::is_empty);
    now.transition.filter(|_| !at_once)
}

/// The home of a part's transition in each state its widget asks it in, at rest first.
macro_rules! homes {
    ($part:literal, $variant:literal, [$($state:ident),+]) => {
        &[
            (WidgetState::NONE, concat!($part, "(NONE", $variant, ").transition")),
            $((
                WidgetState::$state,
                concat!($part, "(", stringify!($state), $variant, ").transition"),
            )),+
        ]
    };
}

/// A part a widget changes the look of, as [`noted`] checks it.
struct Part<'a> {
    at: &'a dyn Fn(WidgetState) -> PartStyle,
    transitions: &'static [(WidgetState, &'static str)],
    /// The home of its fades.
    fades: &'static str,
    /// What of it the widget draws by them.
    drawn: PartStated,
    /// Whether the widget goes by the transition beside the fades too, as an indicator's check.
    with_fades: bool,
}

/// A [`Note::Unmapped`] in `unmapped` at each transition the widgets change a look by whose
/// timing draws no curve ([`Motion::of`]), and at the fades of each part that state such a one
/// or a property its widget changes at once.
pub(crate) fn noted(r: &ResolvedTheme, unmapped: &mut Vec<Note>) {
    let mut note = |home| {
        let note = Note::unmapped(home);
        if !unmapped.contains(&note) {
            unmapped.push(note);
        }
    };
    for (transition, home) in [
        (r.dialog.entrance_transition, "dialog.entrance_transition"),
        (
            r.dialog.entrance_fade_transition,
            "dialog.entrance_fade_transition",
        ),
        (r.dialog.scrim_transition, "dialog.scrim_transition"),
        (r.dialog.exit_transition, "dialog.exit_transition"),
        (
            r.checkbox.check_reveal_transition,
            crate::check_box::CHECK_REVEAL,
        ),
        (r.spinner.fade, "spinner.fade"),
    ] {
        if Motion::of(r, transition, home).is_err() {
            note(home);
        }
    }
    let (fill, line) = (PartStated::FILL, PartStated::STROKE);
    let undrawn = |part: &PartStyle, drawn: PartStated, home| {
        part.stated_fades().unwrap_or_default().iter().any(|fade| {
            !drawn.contains(fade.properties) || Motion::of(r, Some(fade.transition), home).is_err()
        })
    };
    for part in [
        Part {
            at: &|state| r.switch.thumb(state),
            transitions: homes!(
                "switch.thumb",
                "",
                [HOVER, FOCUSED, FOCUS_VISIBLE, CHECKED, DISABLED]
            ),
            fades: "switch.thumb(NONE).fades",
            drawn: PartStated::default(),
            with_fades: true,
        },
        Part {
            at: &|state| r.switch.track(state),
            transitions: homes!(
                "switch.track",
                "",
                [HOVER, PRESSED, FOCUSED, FOCUS_VISIBLE, CHECKED, DISABLED]
            ),
            fades: "switch.track(NONE).fades",
            drawn: PartStated::default(),
            with_fades: true,
        },
        Part {
            at: &|state| r.button.body(state),
            transitions: homes!(
                "button.body",
                "",
                [
                    HOVER,
                    PRESSED,
                    FOCUSED,
                    FOCUS_VISIBLE,
                    CHECKED,
                    DEFAULT,
                    DISABLED
                ]
            ),
            fades: "button.body(NONE).fades",
            drawn: fill | line,
            with_fades: false,
        },
        Part {
            at: &|state| r.button.body(ButtonQuery::primary().state(state)),
            transitions: homes!(
                "button.body",
                "; variant=Primary",
                [HOVER, PRESSED, FOCUSED, FOCUS_VISIBLE, CHECKED, DISABLED]
            ),
            fades: "button.body(NONE; variant=Primary).fades",
            drawn: fill | line,
            with_fades: false,
        },
        Part {
            at: &|state| r.button.body(ButtonQuery::flat().state(state)),
            transitions: homes!(
                "button.body",
                "; variant=Flat",
                [HOVER, PRESSED, FOCUSED, FOCUS_VISIBLE, CHECKED, DISABLED]
            ),
            fades: "button.body(NONE; variant=Flat).fades",
            drawn: fill | line,
            with_fades: false,
        },
        Part {
            at: &|state| r.toolbar.button(state),
            transitions: homes!(
                "toolbar.button",
                "",
                [HOVER, PRESSED, FOCUSED, FOCUS_VISIBLE, CHECKED, DISABLED]
            ),
            fades: "toolbar.button(NONE).fades",
            drawn: fill | line,
            with_fades: false,
        },
        Part {
            at: &|state| r.segmented_control.segment(state),
            transitions: homes!(
                "segmented_control.segment",
                "",
                [HOVER, PRESSED, FOCUSED, FOCUS_VISIBLE, SELECTED, DISABLED]
            ),
            fades: "segmented_control.segment(NONE).fades",
            // a segment in one frame has no line of its own
            drawn: if crate::segmented_control::boxes::stated(r) {
                fill | line
            } else {
                fill
            },
            with_fades: false,
        },
        Part {
            at: &|state| r.checkbox.indicator(state),
            transitions: homes!(
                "checkbox.indicator",
                "",
                [
                    HOVER,
                    PRESSED,
                    FOCUSED,
                    FOCUS_VISIBLE,
                    CHECKED,
                    INDETERMINATE,
                    DISABLED
                ]
            ),
            fades: "checkbox.indicator(NONE).fades",
            drawn: fill | line,
            with_fades: true,
        },
        Part {
            at: &|state| r.radio.indicator(state),
            transitions: homes!(
                "radio.indicator",
                "",
                [HOVER, PRESSED, FOCUSED, FOCUS_VISIBLE, CHECKED, DISABLED]
            ),
            fades: "radio.indicator(NONE).fades",
            drawn: fill | line,
            with_fades: true,
        },
        Part {
            at: &|state| r.combo_box.field(state),
            transitions: homes!(
                "combo_box.field",
                "",
                [HOVER, PRESSED, FOCUSED, FOCUS_VISIBLE, OPEN, DISABLED]
            ),
            fades: "combo_box.field(NONE).fades",
            drawn: fill | line,
            with_fades: false,
        },
        Part {
            at: &|state| r.input.step_button(state),
            transitions: homes!("input.step_button", "", [HOVER, PRESSED, DISABLED]),
            fades: "input.step_button(NONE).fades",
            drawn: fill | line,
            with_fades: false,
        },
        Part {
            at: &|state| r.slider.thumb(state),
            transitions: homes!("slider.thumb", "", [HOVER, PRESSED, FOCUSED, DISABLED]),
            fades: "slider.thumb(NONE).fades",
            drawn: line,
            with_fades: false,
        },
        Part {
            at: &|state| r.list.header(state),
            transitions: homes!("list.header", "", [HOVER, PRESSED, SELECTED, DISABLED]),
            fades: "list.header(NONE).fades",
            drawn: fill,
            with_fades: false,
        },
        Part {
            at: &|state| r.list.container(state),
            transitions: homes!("list.container", "", [HOVER, FOCUSED, DISABLED]),
            fades: "list.container(NONE).fades",
            drawn: fill | line,
            with_fades: false,
        },
    ] {
        let rest = (part.at)(WidgetState::NONE);
        let goes_by_it = |fades: &[_]| part.with_fades && !fades.is_empty();
        if rest.stated_fades().is_none_or(goes_by_it) {
            for (state, home) in part.transitions {
                let transition = (part.at)(*state).transition;
                // one the state takes over from the rest is noted there
                let own = *state == WidgetState::NONE || transition != rest.transition;
                if own && Motion::of(r, transition, home).is_err() {
                    note(home);
                }
            }
        }
        if undrawn(&rest, part.drawn, part.fades) {
            note(part.fades);
        }
    }
    let rest = WidgetState::NONE;
    // the parts whose focus line alone fades (`focus_line`)
    for (part, fades) in [
        (r.checkbox.container(rest), "checkbox.container(NONE).fades"),
        (r.radio.container(rest), "radio.container(NONE).fades"),
        (r.expander.header(rest), "expander.header(NONE).fades"),
    ] {
        if undrawn(&part, PartStated::FOCUS, fades) {
            note(fades);
        }
    }
}
