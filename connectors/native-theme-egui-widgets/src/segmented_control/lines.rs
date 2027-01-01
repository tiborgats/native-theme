//! The lines at the segments: one between two neighbours (`segmented_control.separator`), as high
//! as it is stated and hidden beside a segment the theme hides it at, and one along a segment's
//! bottom (`segmented_control.indicator`).

use native_theme_egui::egui;
use native_theme_egui::native_theme::{
    GroupPosition, PartStated, ResolvedTheme as NtResolvedTheme, StyleQuery, WidgetState,
};

use crate::{scope, small_parts};

/// The flags of a segment the line beside it is asked with.
const BESIDE: &[WidgetState] = &[
    WidgetState::SELECTED,
    WidgetState::HOVER,
    WidgetState::PRESSED,
];

/// Whether the lines between segments in one frame are drawn by [`between`], not as the gaps the
/// segments leave: where the theme states their height, or a fill beside a selected, a hovered
/// or a pressed segment.
pub(super) fn stated(r: &NtResolvedTheme) -> bool {
    let line = |state: WidgetState| r.segmented_control.separator(state);
    let [_, height] = small_parts::size(&line(WidgetState::NONE));
    let ruled = |state| line(state).from_state.contains(PartStated::FILL);
    height.is_some() || BESIDE.iter().copied().any(ruled)
}

/// Whether the theme gives a disabled control's lines a colour of their own, which takes no fade.
pub(super) fn own_disabled(r: &NtResolvedTheme) -> bool {
    small_parts::own(WidgetState::DISABLED, |q| r.segmented_control.separator(q)).fill
}

/// The lines between the `segments`, each with its state, in the order they follow one another:
/// one in the middle of the space between two of one row, `segmented_control.separator_width`
/// wide, as high as `segmented_control.separator`'s stated height, the lower of the two where it
/// states none, in the middle of theirs. It is asked once for the two, with the selected, hovered
/// and pressed flags either has, `DISABLED` where the control is, so a rule for one hides the
/// lines on both sides of that segment. Its colours as `shown` gives them.
pub(super) fn between(
    painter: &egui::Painter,
    r: &NtResolvedTheme,
    segments: &[(egui::Rect, WidgetState)],
    shown: impl Fn(egui::Color32) -> egui::Color32,
) -> Vec<egui::Shape> {
    let sc = &r.segmented_control;
    let Some(width) = scope::length(sc.separator_width).filter(|width| *width > 0.0) else {
        return Vec::new();
    };
    let neighbours = segments.iter().zip(segments.iter().skip(1));
    neighbours
        .flat_map(|(&(a, a_state), &(b, b_state))| {
            let both = a.y_range().intersection(b.y_range());
            // a wrapped row's next segment starts the next row
            if both.span() <= 0.0 {
                return Vec::new();
            }
            let either = a_state | b_state;
            let state = BESIDE
                .iter()
                .copied()
                .chain([WidgetState::DISABLED])
                .filter(|flag| either.contains(*flag))
                .fold(WidgetState::NONE, WidgetState::union);
            let part = sc.separator(state);
            let [_, height] = small_parts::size(&part);
            let middle = if b.center().x >= a.center().x {
                0.5 * (a.right() + b.left())
            } else {
                0.5 * (b.right() + a.left())
            };
            let high = height.unwrap_or(both.span()).min(both.span());
            let size = egui::vec2(width, high);
            let place = egui::Rect::from_center_size(egui::pos2(middle, both.center()), size);
            let own = small_parts::own(state, |q| sc.separator(q));
            small_parts::shapes_shown(painter, place, &part, own, &shown)
        })
        .collect()
}

/// The line along the bottom of the segment `rect` at `state` in the place `position`: of
/// `segmented_control.indicator`'s stated height, its lower margin from the segment's bottom, as
/// wide as stated and centred across, or from side to side less the margin where no width is;
/// none where it states no fill or no height. Its colours as `shown` gives them.
pub(super) fn below(
    painter: &egui::Painter,
    r: &NtResolvedTheme,
    (rect, state, position): (egui::Rect, WidgetState, GroupPosition),
    shown: impl Fn(egui::Color32) -> egui::Color32,
) -> Vec<egui::Shape> {
    let line = |state: WidgetState| {
        let query = StyleQuery::new(state).position(position);
        r.segmented_control.indicator(query)
    };
    let part = line(state);
    let [width, Some(height)] = small_parts::size(&part) else {
        return Vec::new();
    };
    let [_, right, bottom, left] = small_parts::margin(&part).map(Option::unwrap_or_default);
    let across = match width {
        Some(width) => {
            let middle = rect.center().x;
            egui::Rangef::new(middle - 0.5 * width, middle + 0.5 * width)
        }
        None => egui::Rangef::new(rect.left() + left, rect.right() - right),
    };
    let foot = rect.bottom() - bottom;
    let place = egui::Rect::from_x_y_ranges(across, egui::Rangef::new(foot - height, foot));
    small_parts::shapes_shown(painter, place, &part, small_parts::own(state, line), shown)
}
