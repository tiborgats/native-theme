//! The changes of a part's fill and line from one state to another (the 0.8.3 spec, E16): by the
//! fades the part states ([`FlagFades`]), else from the look shown to the new state's over its
//! `transition` ([`fade`]).

use native_theme_egui::native_theme::{
    ButtonQuery, PartStated, PartStyle, ResolvedTheme, WidgetState,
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

/// A [`Note::Unmapped`] in `unmapped` at each transition the widgets change a look by whose
/// timing draws no curve ([`Motion::of`]), and at the fades of each part that state such a one
/// or a property the widgets change at once: any but a box's fill and line, and but the focus
/// line under a label.
pub(crate) fn noted(r: &ResolvedTheme, unmapped: &mut Vec<Note>) {
    let mut note = |home| {
        let note = Note::unmapped(home);
        if !unmapped.contains(&note) {
            unmapped.push(note);
        }
    };
    let (rest, checked) = (WidgetState::NONE, WidgetState::CHECKED);
    let transitions = [
        (
            r.switch.thumb(rest).transition,
            "switch.thumb(NONE).transition",
        ),
        (
            r.switch.thumb(checked).transition,
            "switch.thumb(CHECKED).transition",
        ),
        (r.dialog.entrance_transition, "dialog.entrance_transition"),
        (r.dialog.exit_transition, "dialog.exit_transition"),
    ];
    for (transition, home) in transitions {
        if Motion::of(r, transition, home).is_err() {
            note(home);
        }
    }
    let parts = [
        (
            r.button.body(rest),
            "button.body(NONE).transition",
            "button.body(NONE).fades",
        ),
        (
            r.button.body(ButtonQuery::primary()),
            "button.body(NONE; variant=Primary).transition",
            "button.body(NONE; variant=Primary).fades",
        ),
        (
            r.button.body(ButtonQuery::flat()),
            "button.body(NONE; variant=Flat).transition",
            "button.body(NONE; variant=Flat).fades",
        ),
        (
            r.toolbar.button(rest),
            "toolbar.button(NONE).transition",
            "toolbar.button(NONE).fades",
        ),
        (
            r.segmented_control.segment(rest),
            "segmented_control.segment(NONE).transition",
            "segmented_control.segment(NONE).fades",
        ),
        (
            r.checkbox.indicator(rest),
            "checkbox.indicator(NONE).transition",
            "checkbox.indicator(NONE).fades",
        ),
        (
            r.radio.indicator(rest),
            "radio.indicator(NONE).transition",
            "radio.indicator(NONE).fades",
        ),
        (
            r.combo_box.field(rest),
            "combo_box.field(NONE).transition",
            "combo_box.field(NONE).fades",
        ),
        (
            r.slider.thumb(rest),
            "slider.thumb(NONE).transition",
            "slider.thumb(NONE).fades",
        ),
        (
            r.list.header(rest),
            "list.header(NONE).transition",
            "list.header(NONE).fades",
        ),
        (
            r.list.container(rest),
            "list.container(NONE).transition",
            "list.container(NONE).fades",
        ),
    ];
    let undrawn = |part: &PartStyle, drawn: PartStated, home| {
        part.stated_fades().unwrap_or_default().iter().any(|fade| {
            !drawn.contains(fade.properties) || Motion::of(r, Some(fade.transition), home).is_err()
        })
    };
    for (part, transition, fades) in parts {
        if part.stated_fades().is_none() && Motion::of(r, part.transition, transition).is_err() {
            note(transition);
        }
        if undrawn(&part, PartStated::FILL | PartStated::STROKE, fades) {
            note(fades);
        }
    }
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
