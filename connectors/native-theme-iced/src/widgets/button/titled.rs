//! The line of a tool button that shows a text, `toolbar.text_button_stroke`.

use std::borrow::Cow;

use native_theme::{PartPatch, PartStated, ResolvedTheme, ThemePatch, ToolbarRule, WidgetState};

/// The states besides the one at rest a tool button's line is read at, one
/// that is a part of another before it.
const STATES: [WidgetState; 7] = [
    WidgetState::HOVER,
    WidgetState::PRESSED,
    WidgetState::DISABLED,
    WidgetState::CHECKED,
    WidgetState::CHECKED.union(WidgetState::HOVER),
    WidgetState::CHECKED.union(WidgetState::PRESSED),
    WidgetState::CHECKED.union(WidgetState::DISABLED),
];

/// The theme a tool button that shows a text is drawn by: `r` with
/// `toolbar.text_button_stroke` for the line of `toolbar.button` at rest and
/// in each state in which that states none; `r` itself where the theme
/// states no such line, or one of `toolbar.button` at rest, which every
/// state has. A focus's line is `toolbar.button`'s alone.
pub(in crate::widgets) fn with_text_line(r: &ResolvedTheme) -> Cow<'_, ResolvedTheme> {
    let own = |state: WidgetState| {
        let part = r.toolbar.button(state);
        (part.stated.contains(PartStated::STROKE)).then_some(part.stroke)
    };
    let line = match &r.toolbar.text_button_stroke {
        Some(line) if own(WidgetState::NONE).is_none() => line.clone(),
        _ => return Cow::Borrowed(r),
    };
    let focus = WidgetState::FOCUSED.union(WidgetState::FOCUS_VISIBLE);
    let stated = STATES
        .into_iter()
        .filter_map(|state| Some((state, own(state)?)));
    let patch = std::iter::once((WidgetState::NONE, line))
        .chain(stated)
        .fold(ThemePatch::new(), |patch, (state, line)| {
            let rule = ToolbarRule::new().states(state).not_states(focus);
            patch.toolbar(rule.button(PartPatch::new().stroke(line)))
        });
    let mut theme = r.clone();
    theme.apply_patch(&patch);
    Cow::Owned(theme)
}
