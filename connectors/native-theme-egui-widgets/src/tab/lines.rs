//! [`separators`]: the lines on the boundaries of a row's tabs; [`bar_line`]: the bar's own line,
//! open under the selected tab.

use native_theme_egui::native_theme::WidgetState;
use native_theme_egui::{ThemeAtlas, egui, paint_edges};

use crate::small_parts;

/// How far two tabs' sides may be read across each other, in points: what egui's rounding of a
/// laid `Ui` leaves.
const NEAR: f32 = 0.5;

/// Draws the line `tab.separator` states on the boundary between each two neighbours of `tabs`,
/// the tabs' responses in the row's order, each with whether it is the selected one. Call it once
/// the row is laid.
///
/// A line is as wide as `min_size[0]` says, in the middle of the space between the two, where
/// they meet on the last pixels of the first, as WinUI's `TabSeparator` lies within its tab, and
/// as high as the tabs less the margin above and below it, or as `min_size[1]` states, in the
/// middle of what the margin leaves. It is asked once for the two, with the selected and hovered
/// flags either has and no other of theirs, `DISABLED` in a disabled `Ui`, so a rule for either
/// hides the lines on both sides of that tab. It takes no room. Two tabs of different rows have
/// none between them.
///
/// Nothing where no 0.8.0 theme is installed, or it states the line no fill or no width.
///
/// **Tier W.** egui has no row of tabs: a tab is an `egui::Button` of the application's row, and
/// a button knows no neighbour.
pub fn separators<'a>(ui: &egui::Ui, tabs: impl IntoIterator<Item = (&'a egui::Response, bool)>) {
    let atlas = ThemeAtlas::from_ctx(ui.ctx());
    let Some(r) = atlas.as_ref().and_then(|atlas| atlas.resolved(ui.ctx())) else {
        return;
    };
    let tabs: Vec<(egui::Rect, WidgetState)> = tabs
        .into_iter()
        .map(|(tab, selected)| {
            let mut state = WidgetState::NONE;
            if selected {
                state |= WidgetState::SELECTED;
            }
            if !ui.is_enabled() {
                state |= WidgetState::DISABLED;
            } else if tab.hovered() {
                state |= WidgetState::HOVER;
            }
            (tab.rect, state)
        })
        .collect();
    for (&(first, a), &(second, b)) in tabs.iter().zip(tabs.iter().skip(1)) {
        let line = |state: WidgetState| r.tab.separator(state);
        if let Some(place) = boundary(first, second, &line(a | b)) {
            small_parts::paint(ui, place, a | b, line);
        }
    }
}

/// The place of `part`'s line between the neighbours `first` and `second` ([`separators`]).
fn boundary(
    first: egui::Rect,
    second: egui::Rect,
    part: &native_theme_egui::native_theme::PartStyle,
) -> Option<egui::Rect> {
    let [width, height] = small_parts::size(part);
    let width = width?;
    let rows = first.y_range().intersection(second.y_range());
    if rows.span() <= 0.0 {
        return None;
    }
    let ahead = second.center().x >= first.center().x;
    let gap = if ahead {
        second.left() - first.right()
    } else {
        first.left() - second.right()
    };
    // where the line begins past the first tab's edge, towards the second
    let past = if gap + NEAR >= width {
        0.5 * (gap - width)
    } else {
        -width
    };
    let left = if ahead {
        first.right() + past
    } else {
        first.left() - past - width
    };
    let [top, _, bottom, _] = small_parts::margin(part).map(Option::unwrap_or_default);
    let rows = egui::Rangef::new(rows.min + top, rows.max - bottom);
    let rows = match height {
        Some(height) => {
            let middle = rows.center();
            egui::Rangef::new(middle - 0.5 * height, middle + 0.5 * height)
        }
        None => rows,
    };
    let place = egui::Rect::from_x_y_ranges(egui::Rangef::new(left, left + width), rows);
    place.is_positive().then_some(place)
}

/// Draws the line `tab.bar` states round the bar `bar`, side by side as
/// `native_theme_egui::paint_edges` draws one, but not within `selected`, the selected tab's box
/// where there is one: a bar's rule along its lower side is so open under a selected tab whose
/// box reaches over it, and the tab opens into its page. Call it before the tabs are added, with
/// the selected tab's box of the pass before, or after them.
///
/// Nothing where no 0.8.0 theme is installed, or it states the bar no line.
pub fn bar_line(ui: &egui::Ui, bar: egui::Rect, selected: Option<egui::Rect>) {
    let atlas = ThemeAtlas::from_ctx(ui.ctx());
    let Some(r) = atlas.as_ref().and_then(|atlas| atlas.resolved(ui.ctx())) else {
        return;
    };
    let state = if ui.is_enabled() {
        WidgetState::NONE
    } else {
        WidgetState::DISABLED
    };
    let part = r.tab.bar(state);
    // a disabled bar's line of its own is final, no fade over it
    let own = part.stroke != r.tab.bar(WidgetState::NONE).stroke;
    let taken = crate::fade::outer_fade(ui).filter(|_| own);
    let painter = &small_parts::Unfaded::of(ui.painter(), taken).painter;
    let Some(tab) = selected
        .map(|tab| tab.intersect(bar))
        .filter(|tab| tab.is_positive())
    else {
        paint_edges(painter, bar, &part);
        return;
    };
    let beside = [
        egui::Rect::everything_left_of(tab.left()),
        egui::Rect::everything_right_of(tab.right()),
        egui::Rect::from_x_y_ranges(tab.x_range(), f32::NEG_INFINITY..=tab.top()),
        egui::Rect::from_x_y_ranges(tab.x_range(), tab.bottom()..=f32::INFINITY),
    ];
    for room in beside {
        let painter = painter.with_clip_rect(room);
        if painter.clip_rect().is_positive() {
            paint_edges(&painter, bar, &part);
        }
    }
}
