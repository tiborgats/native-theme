//! An editable combo box's corners, `combo_box.edit_field`'s.

use std::borrow::Cow;

use native_theme::{
    ComboBoxRule, Corners, InputRule, PartPatch, PartStated, PartStyle, ResolvedTheme, ThemePatch,
    WidgetState,
};

/// The states a field is drawn or ringed at, one that is a part of another
/// before it.
const STATES: [WidgetState; 6] = [
    WidgetState::NONE,
    WidgetState::HOVER,
    WidgetState::FOCUSED,
    WidgetState::FOCUS_VISIBLE,
    WidgetState::FOCUSED.union(WidgetState::HOVER),
    WidgetState::DISABLED,
];

/// `part`'s corners, where it states them.
fn stated(part: &PartStyle) -> Option<Corners> {
    (part.stated.contains(PartStated::CORNERS)).then_some(part.corners)
}

/// The theme an editable combo box is made by: `r` with the corners
/// `combo_box.edit_field` states, else `combo_box.field`'s, in the place of
/// the text field's, whose line and padding the box has, and of
/// `combo_box.field`'s, which its ring and its arrow's follow. `r` itself
/// where they are the same or neither states any.
pub(super) fn with_edit_corners(r: &ResolvedTheme) -> Cow<'_, ResolvedTheme> {
    let c = &r.combo_box;
    let own = STATES.map(|state| {
        (
            state,
            stated(&c.edit_field(state)).or_else(|| stated(&c.field(state))),
        )
    });
    let differs = own.iter().any(|(state, own)| {
        own.is_some()
            && (stated(&r.input.field(*state)) != *own || stated(&c.field(*state)) != *own)
    });
    if !differs {
        return Cow::Borrowed(r);
    }
    let patch = (own.into_iter())
        .filter_map(|(state, own)| Some((state, PartPatch::new().corners(own?))))
        .fold(ThemePatch::new(), |patch, (state, corners)| {
            patch
                .input(InputRule::new().states(state).field(corners.clone()))
                .combo_box(ComboBoxRule::new().states(state).field(corners))
        });
    let mut theme = r.clone();
    theme.apply_patch(&patch);
    Cow::Owned(theme)
}
