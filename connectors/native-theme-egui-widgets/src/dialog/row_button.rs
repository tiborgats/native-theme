//! A button of a dialog's button row where the theme gives it a body of its own (`dialog.button`):
//! each property stated there stands in place of `button.body`'s, in every state.

use native_theme_egui::egui;
use native_theme_egui::native_theme::{PartStated, PartStyle, ResolvedTheme, WidgetState};
use native_theme_egui::{Note, padding_of};

use crate::button::{self, Homes};
use crate::{reads, scope};

/// `dialog.button`, where it states anything.
pub(crate) fn of(r: &ResolvedTheme) -> Option<&PartStyle> {
    let own = &r.dialog.button;
    (!own.stated.is_empty()).then_some(own)
}

/// `body` with each property `own` states in place of its.
pub(crate) fn over(mut body: PartStyle, own: &PartStyle) -> PartStyle {
    let has = |bit| own.stated.contains(bit);
    if has(PartStated::FILL) {
        body.fill = own.fill.clone();
    }
    if has(PartStated::STROKE) {
        body.stroke = own.stroke.clone();
    }
    if has(PartStated::STROKE_INSET) {
        body.stroke_inset = own.stroke_inset;
    }
    if has(PartStated::CLIP) {
        body.clip = own.clip;
    }
    if has(PartStated::CORNERS) {
        body.corners = own.corners.clone();
    }
    if has(PartStated::SHADOWS) {
        body.shadows = own.shadows.clone();
    }
    if has(PartStated::OPACITY) {
        body.opacity = own.opacity;
    }
    if has(PartStated::FADES) {
        body.fades = own.fades.clone();
    }
    if has(PartStated::TRANSITION) {
        body.transition = own.transition;
    }
    if has(PartStated::PADDING_TOP) {
        body.padding.top = own.padding.top;
    }
    if has(PartStated::PADDING_RIGHT) {
        body.padding.right = own.padding.right;
    }
    if has(PartStated::PADDING_BOTTOM) {
        body.padding.bottom = own.padding.bottom;
    }
    if has(PartStated::PADDING_LEFT) {
        body.padding.left = own.padding.left;
    }
    if has(PartStated::MARGIN_TOP) {
        body.margin.top = own.margin.top;
    }
    if has(PartStated::MARGIN_RIGHT) {
        body.margin.right = own.margin.right;
    }
    if has(PartStated::MARGIN_BOTTOM) {
        body.margin.bottom = own.margin.bottom;
    }
    if has(PartStated::MARGIN_LEFT) {
        body.margin.left = own.margin.left;
    }
    if has(PartStated::MIN_SIZE) {
        for (size, own) in body.min_size.iter_mut().zip(own.min_size) {
            *size = own.or(*size);
        }
    }
    body.stated |= own.stated;
    body
}

/// The resting body of a row's button.
pub(super) fn rest(r: &ResolvedTheme) -> PartStyle {
    let body = r.button.body(WidgetState::NONE);
    match of(r) {
        Some(own) => over(body, own),
        None => body,
    }
}

/// The margin round the frame of a row's button whose body is `body`, as
/// [`button::box_margin`]'s.
pub(crate) fn margin(body: &PartStyle) -> Result<egui::Margin, &'static str> {
    button::margin_of(
        body,
        Homes {
            top: "dialog.button.margin.top",
            right: "dialog.button.margin.right",
            bottom: "dialog.button.margin.bottom",
            left: "dialog.button.margin.left",
        },
    )
}

/// Gives the scope of a row's button the least height and the padding `own` states, its line in
/// the padding as in egui's `button_padding`: `body` is the resting body `own` is in. egui pads a
/// button by one pair, the left and the top side.
pub(crate) fn lay(ui: &mut egui::Ui, own: &PartStyle, body: &PartStyle) {
    let line = reads::stroke_width_of(body)
        .unwrap_or(ui.visuals().widgets.inactive.bg_stroke.width)
        .max(0.0);
    let [top, _, _, left] = padding_of(own);
    let spacing = ui.spacing_mut();
    if let Some(left) = left.and_then(scope::length) {
        spacing.button_padding.x = left + line;
    }
    if let Some(top) = top.and_then(scope::length) {
        spacing.button_padding.y = top + line;
    }
    if let [_, Some(high)] = own.min_size.map(|side| side.and_then(scope::length)) {
        spacing.interact_size.y = high;
    }
}

/// A [`Note::Unmapped`] at each home of `dialog.button` stated in a form egui cannot draw.
pub(super) fn noted(r: &ResolvedTheme, unmapped: &mut Vec<Note>) {
    let Some(own) = of(r) else {
        return;
    };
    let _ = reads::fill(own, "dialog.button.fill", unmapped);
    let _ = reads::corners(own, "dialog.button.corners", unmapped);
    if let Err(home) = margin(own) {
        unmapped.push(Note::unmapped(home));
    }
}
