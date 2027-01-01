//! The mark of the chosen row of a drop-down's open list, and the list's stated greatest height.

use native_theme_egui::egui;
use native_theme_egui::native_theme::{
    IconStyle, MarkShape, ResolvedTheme as NtResolvedTheme, RowCheckPlacement, WidgetState,
};

use crate::{fade, menu, reads, scope};

/// The mark `combo_box.item_check` in its place, `combo_box.item_check_placement`.
pub(super) struct Check<'t> {
    r: &'t NtResolvedTheme,
    place: RowCheckPlacement,
    shape: Option<&'t MarkShape>,
}

impl<'t> Check<'t> {
    /// `None` where the theme states no place: no row has a mark.
    pub(super) fn of(r: Option<&'t NtResolvedTheme>) -> Option<Self> {
        let r = r?;
        Some(Self {
            r,
            place: r.combo_box.item_check_placement?,
            shape: r.marks.check.as_ref(),
        })
    }

    /// The styles a mark at `state` has its size and pen of: its own, else the check box's.
    fn styles(&self, state: WidgetState) -> [IconStyle; 2] {
        [
            self.r.combo_box.item_check(state),
            self.r.checkbox.checkmark(state | WidgetState::CHECKED),
        ]
    }

    /// The room of the mark in the row of `atoms`, its content in reading order, as every row has
    /// it: before the row's icon and text, egui's gap after it part of the room, or after them, as
    /// wide as the mark.
    pub(super) fn make_room(&self, ui: &egui::Ui, atoms: &mut egui::Atoms<'_>) {
        use egui::AtomExt as _;
        let room = |width: f32| egui::Atom::default().atom_size(egui::vec2(width, 0.0));
        match self.place {
            RowCheckPlacement::Leading { room: stated, .. } => {
                if let Some(stated) = scope::length(stated) {
                    atoms.push_left(room((stated - ui.spacing().icon_spacing).max(0.0)));
                }
            }
            _ => {
                let [own, box_s] = self.styles(WidgetState::NONE);
                atoms.push_right(room(menu::check_side(ui, [&own, &box_s])));
            }
        }
    }

    /// Draws the mark of the chosen row `row` at `state`, centred in its height, in its stated
    /// colour, else in the row's text's: `label` where the disabled text is shown in a colour
    /// that takes no fade, `text` otherwise. `rtl`: the row's content is laid from its right edge,
    /// which it is not in a row egui lays by itself.
    pub(super) fn paint(
        &self,
        ui: &mut egui::Ui,
        (row, rtl): (egui::Rect, bool),
        state: WidgetState,
        (label, text): (Option<fade::Shown>, egui::Color32),
    ) {
        let [own, box_s] = self.styles(state);
        let side = menu::check_side(ui, [&own, &box_s]);
        // from the row's leading edge, as from its left
        let from_left = match self.place {
            RowCheckPlacement::Leading { inset, .. } => inset,
            _ => row.width() - ui.spacing().button_padding.x - side,
        };
        let left = if rtl {
            row.right() - from_left - side
        } else {
            row.left() + from_left
        };
        let top = row.center().y - 0.5 * side;
        let rect = egui::Rect::from_min_size(egui::pos2(left, top), egui::Vec2::splat(side));
        let stated = reads::icon(&own);
        let of = |q| reads::icon(&self.r.combo_box.item_check(q));
        let (color, whole) = match (stated, label) {
            (Some(color), _) => (color, fade::own_disabled(state, of).is_some()),
            (None, Some((_, shown))) => (shown, true),
            (None, None) => (text, false),
        };
        let taken = fade::outer_fade(ui).filter(|_| whole);
        fade::unfaded(ui, taken, |ui| {
            menu::check_mark(ui, rect, self.shape, [&own, &box_s], Some(color));
        });
    }
}

/// The open list's greatest height for its rows, laid in `list`: `rows`, where the theme states
/// how many it shows, and `combo_box.list(NONE)`'s greatest height less the frame round the rows,
/// the lower where it states both.
pub(super) fn rows_within(
    r: Option<&NtResolvedTheme>,
    list: &egui::Style,
    rows: Option<f32>,
) -> Option<f32> {
    let most = r.and_then(|r| {
        let [_, most] = r.combo_box.list(WidgetState::NONE).max_size;
        most.and_then(scope::length)
    });
    let Some(most) = most else {
        return rows;
    };
    let inside = (most - egui::Frame::popup(list).total_margin().sum().y).max(0.0);
    Some(rows.map_or(inside, |rows| rows.min(inside)))
}
