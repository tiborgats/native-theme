//! An editable combo box's corners, `combo_box.edit_field`'s.

use native_theme::{Corners, PartStated, PartStyle, ResolvedTheme, WidgetState};

/// The corners an editable combo box of `r` has in `state` in the place of
/// the text field's, whose line and padding it has, and of
/// `combo_box.field`'s, which its ring and its arrow's follow:
/// `combo_box.edit_field`'s, else `combo_box.field`'s, with the home of those
/// at rest; `None` where the theme states neither.
pub(super) fn edit_corners(
    r: &ResolvedTheme,
    state: WidgetState,
) -> Option<(Corners, &'static str)> {
    let c = &r.combo_box;
    let stated = |part: PartStyle, home| {
        let stated = part.stated.contains(PartStated::CORNERS);
        stated.then_some((part.corners, home))
    };
    stated(c.edit_field(state), "combo_box.edit_field(NONE).corners")
        .or_else(|| stated(c.field(state), "combo_box.field(NONE).corners"))
}
