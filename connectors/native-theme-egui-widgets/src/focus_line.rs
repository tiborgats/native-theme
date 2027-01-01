//! A part's focus shown as a line under its label (`FocusKind::Underline`), which the
//! connector's ring does not draw: the expander's under its title, a check box's and a radio
//! button's under their labels.

use native_theme_egui::native_theme::{
    PartStated, PartStyle, ResolvedTheme, TextStated, TextStyle, WidgetState,
};
use native_theme_egui::{
    FlagFades, Mapped, Motion, Note, egui, fade, focus_in_time, focus_underline_of,
    focus_underline_rect,
};

/// The box of the label `text` laid out as `at`, as the line lies under it: as high as the
/// label's stated line where `at` is one row, each edge moved outward to a whole logical pixel.
pub(crate) fn text_box(text: &TextStyle, at: egui::Rect, one_row: bool) -> egui::Rect {
    let height = if one_row && text.stated.contains(TextStated::LINE_HEIGHT) {
        text.line_height
    } else {
        at.height()
    };
    let line = egui::Rect::from_center_size(at.center(), egui::vec2(at.width(), height));
    egui::Rect::from_min_max(line.min.floor(), line.max.ceil())
}

/// How the focus line `part` states comes and goes (`FocusIndicator::transition`, whose home is
/// `home`); `None` where it states no line, or no transition of it, or the user asked for less
/// motion.
///
/// # Errors
///
/// As [`Motion::of`].
fn motion(r: &ResolvedTheme, part: &PartStyle, home: &'static str) -> Mapped<Option<Motion>> {
    let focus = part.focus.as_deref();
    let transition = focus
        .filter(|_| focus_underline_of(part).is_some())
        .and_then(|focus| focus.transition);
    Motion::of(r, transition, home)
}

/// A [`Note::Unmapped`] at the home of each focus line's transition of which no curve can be
/// drawn, for [`crate::fills_unmapped`]: the line changes as without it.
pub(crate) fn noted(r: &ResolvedTheme, unmapped: &mut Vec<Note>) {
    let (focused, by_key) = (WidgetState::FOCUSED, WidgetState::FOCUS_VISIBLE);
    for (part, home) in [
        (
            r.checkbox.container(focused),
            "checkbox.container(FOCUSED).focus.transition",
        ),
        (
            r.checkbox.container(by_key),
            "checkbox.container(FOCUS_VISIBLE).focus.transition",
        ),
        (
            r.radio.container(focused),
            "radio.container(FOCUSED).focus.transition",
        ),
        (
            r.radio.container(by_key),
            "radio.container(FOCUS_VISIBLE).focus.transition",
        ),
        (
            r.expander.header(focused),
            "expander.header(FOCUSED).focus.transition",
        ),
        (
            r.expander.header(by_key),
            "expander.header(FOCUS_VISIBLE).focus.transition",
        ),
    ] {
        if motion(r, &part, home).is_err() {
            unmapped.push(Note::unmapped(home));
        }
    }
}

/// The focus line of the widget `id` of the theme `r` at `state`, under its label's box `text`
/// and cut to the widget's `rect`: the one `part` states at a state with the focus
/// ([`focus_underline_of`]), for the time after the last key that it states ([`focus_in_time`]),
/// changing by the transition the focus states ([`motion`]), else by the fades `part` states at
/// its base ([`FlagFades`]); `None` where nothing of it is seen.
///
/// Call it once per pass for an `id`, in every pass the widget is drawn in.
pub(crate) fn shape(
    ui: &egui::Ui,
    id: egui::Id,
    r: &ResolvedTheme,
    part: impl Fn(WidgetState) -> PartStyle,
    state: WidgetState,
    (text, rect): (egui::Rect, egui::Rect),
) -> Option<egui::Shape> {
    let focus = WidgetState::FOCUSED | WidgetState::FOCUS_VISIBLE;
    let line_at = |state: WidgetState| {
        let by_key = state.contains(WidgetState::FOCUS_VISIBLE);
        state
            .intersects(focus)
            .then(|| focus_underline_of(&part(state)))
            .flatten()
            .filter(|line| by_key || !line.keyboard_only)
    };
    // past its time the line leaves as it does with the focus
    let over = line_at(state).is_some_and(|line| !focus_in_time(ui.ctx(), id, line.timeout_ms));
    let state = if over { state.difference(focus) } else { state };
    let rest = part(WidgetState::NONE);
    let fades = rest.stated_fades().unwrap_or_default();
    let fades = FlagFades::of(ui.ctx(), (id.with("focus_line"), None), r, fades, state);
    let color_at =
        |state: WidgetState| line_at(state).map_or(egui::Color32::TRANSPARENT, |line| line.color);
    let color = match motion(r, &part(state | focus), "") {
        Ok(Some(motion)) => {
            let id = id.with("focus_line_transition");
            fade(ui.ctx(), id, color_at(state), Some(motion))
        }
        _ => fades.color(PartStated::FOCUS, |state| Some(color_at(state)))?,
    };
    if color == egui::Color32::TRANSPARENT {
        return None;
    }
    let line = focus_underline_of(&part(state | focus))?;
    let ppp = ui.pixels_per_point();
    let raster = r.layout.raster_rule;
    let rect = focus_underline_rect(text, &line, rect, ppp, raster)?;
    Some(egui::Shape::rect_filled(
        rect,
        egui::CornerRadius::ZERO,
        line.drawn_color(color, ppp, raster),
    ))
}
