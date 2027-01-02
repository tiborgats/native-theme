//! The look of a dialog's own buttons (`dialog.button`).

use std::borrow::Cow;

use native_theme::{
    ButtonRule, Edges, PartPatch, PartStated, PartStyle, ResolvedTheme, ThemePatch, WidgetState,
};

/// What `part` states, as a patch. A side of its padding or its margin it
/// leaves unstated beside one it states is `under`'s, as a patch states all
/// four.
fn patch_of(part: &PartStyle, under: &PartStyle) -> PartPatch {
    let states = |bit: PartStated| part.stated.contains(bit);
    let sides = |bits: [PartStated; 4], own: &Edges, other: &Edges| {
        let [top, right, bottom, left] = bits;
        let side = |bit, own, other| if states(bit) { own } else { other };
        bits.iter().any(|bit| states(*bit)).then(|| Edges {
            top: side(top, own.top, other.top),
            right: side(right, own.right, other.right),
            bottom: side(bottom, own.bottom, other.bottom),
            left: side(left, own.left, other.left),
        })
    };
    let size = |size: [Option<f32>; 2]| size.iter().any(Option::is_some).then_some(size);
    let mut patch = PartPatch::new();
    patch.fill = states(PartStated::FILL).then(|| part.fill.clone());
    patch.stroke = states(PartStated::STROKE).then(|| part.stroke.clone());
    patch.stroke_inset = part
        .stroke_inset
        .filter(|_| states(PartStated::STROKE_INSET));
    patch.clip = part.clip.filter(|_| states(PartStated::CLIP));
    patch.corners = states(PartStated::CORNERS).then_some(part.corners);
    patch.shadows = states(PartStated::SHADOWS).then(|| part.shadows.clone());
    patch.opacity = states(PartStated::OPACITY).then_some(part.opacity);
    patch.transform = states(PartStated::TRANSFORM).then_some(part.transform);
    patch.padding = sides(
        [
            PartStated::PADDING_TOP,
            PartStated::PADDING_RIGHT,
            PartStated::PADDING_BOTTOM,
            PartStated::PADDING_LEFT,
        ],
        &part.padding,
        &under.padding,
    );
    patch.margin = sides(
        [
            PartStated::MARGIN_TOP,
            PartStated::MARGIN_RIGHT,
            PartStated::MARGIN_BOTTOM,
            PartStated::MARGIN_LEFT,
        ],
        &part.margin,
        &under.margin,
    );
    patch.min_size = size(part.min_size);
    patch.max_size = size(part.max_size);
    patch.focus = states(PartStated::FOCUS).then(|| part.focus.clone());
    patch.ripple = states(PartStated::RIPPLE).then(|| part.ripple.clone());
    patch.transition = states(PartStated::TRANSITION).then_some(part.transition);
    patch.cursor = states(PartStated::CURSOR).then_some(part.cursor);
    patch.fades = states(PartStated::FADES).then(|| part.fades.clone());
    patch
}

/// Whether `dialog.button` states nothing: the row's buttons are then
/// drawn as those elsewhere.
fn is_silent(part: &PartStyle) -> bool {
    part.stated == PartStated::default()
        && part.min_size == [None, None]
        && part.max_size == [None, None]
}

/// The theme a button of a dialog's row is drawn by: `r` itself where it
/// states nothing of `dialog.button`, else `r` with each property that
/// states in the place of `button.body`'s, in every state and variant
/// (GNOME's buttons under an alert, higher and rounder than one elsewhere).
///
/// [`super::Dialog::buttons`] draws its buttons by it; make the buttons given to
/// [`super::Dialog::footer`] with it: `Button::new(&dialog_button_theme(&r),
/// ButtonKind::Plain, label)`.
#[must_use]
pub fn dialog_button_theme(r: &ResolvedTheme) -> Cow<'_, ResolvedTheme> {
    let own = &r.dialog.button;
    if is_silent(own) {
        return Cow::Borrowed(r);
    }
    // A rule that names neither a state nor a variant, after all others:
    // it holds in each.
    let rule = ButtonRule::new().body(patch_of(own, &r.button.body(WidgetState::NONE)));
    let mut theme = r.clone();
    theme.apply_patch(&ThemePatch::new().button(rule));
    Cow::Owned(theme)
}
