//! Where a drop-down's open list stands against its field: `combo_box.list`'s margin, its room
//! round the field (`docs/todo_v0.8.3_correct-values-facts/kde-more.md` K132, K909, K981).

use native_theme_egui::egui;
use native_theme_egui::egui::emath::TSTransform;
use native_theme_egui::native_theme::{PartStated, ResolvedTheme as NtResolvedTheme, WidgetState};

/// The room between a field and its open list: below it where the list opens below, above it
/// where that opens above, and by which the list is narrower than the field at each side; the
/// list reaches over the field, or past it, where it is negative.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Room {
    top: f32,
    right: f32,
    bottom: f32,
    left: f32,
}

impl Room {
    /// `combo_box.list(NONE)`'s margin; none at a side the theme does not state, or states as no
    /// length.
    pub(super) fn of(r: Option<&NtResolvedTheme>) -> Self {
        let Some(r) = r else {
            return Self::default();
        };
        let list = r.combo_box.list(WidgetState::NONE);
        let side = |bit: PartStated, room: f32| {
            if list.stated.contains(bit) && room.is_finite() {
                room
            } else {
                0.0
            }
        };
        Self {
            top: side(PartStated::MARGIN_TOP, list.margin.top),
            right: side(PartStated::MARGIN_RIGHT, list.margin.right),
            bottom: side(PartStated::MARGIN_BOTTOM, list.margin.bottom),
            left: side(PartStated::MARGIN_LEFT, list.margin.left),
        }
    }

    /// The width of the list of a field `width` wide.
    pub(super) fn width(self, width: f32) -> f32 {
        (width - self.left - self.right).max(0.0)
    }

    /// The rectangle round `field` that egui lays a popup against, right below it or above it
    /// and as wide, for the list to stand with this room.
    pub(super) fn round(self, field: egui::Rect) -> egui::Rect {
        let left = field.left() + self.left;
        egui::Rect::from_min_max(
            egui::pos2(left, field.top() - self.bottom),
            egui::pos2(left + self.width(field.width()), field.bottom() + self.top),
        )
    }

    /// Widens the list of a field `width` wide, in its rows' `ui` before the first of them,
    /// where it is wider than the field: egui lays its popup as wide as the field, or as wide as
    /// it was in the last pass. egui makes none narrower than its field.
    pub(super) fn widen(self, ui: &mut egui::Ui, width: f32) {
        let list = ui.stack().iter().find(|stack| stack.is_area_ui());
        let Some(list) = list.map(|area| area.max_rect.width()) else {
            return;
        };
        let more = self.width(width) - list;
        if more > 0.0 && self.left + self.right < 0.0 {
            ui.set_min_width(ui.available_width() + more);
        }
    }
}

/// The layer of a drop-down moved while egui's `ComboBox` shows it, so that egui lays the open
/// list with its room: it takes no anchor of its own and lays the list against the button where
/// the button's layer stands (`egui-0.38.1/src/containers/popup.rs`, `PopupAnchor`). Nothing of
/// the drop-down is drawn or hit there: egui reads where a layer stands for the two at the end
/// of the pass and at the start of one.
pub(super) struct Moved {
    layer: egui::LayerId,
    before: Option<TSTransform>,
}

impl Moved {
    /// For the list `popup` of the drop-down that `button` was in the last pass, with `room`;
    /// `None` where egui's own place is the theme's.
    pub(super) fn begin(
        ui: &egui::Ui,
        room: Room,
        popup: egui::Id,
        button: egui::Id,
    ) -> Option<Self> {
        let ctx = ui.ctx();
        let button = ctx
            .read_response(button)
            .filter(|_| room != Room::default())?;
        let layer = ui.layer_id();
        let before = ctx.layer_transform_to_global(layer);
        let round = room.round(button.interact_rect);
        let side = egui::Popup::from_response(&button)
            .id(popup)
            .anchor(before.map_or(round, |before| before.mul_rect(round)))
            .gap(0.0)
            .width(button.rect.width())
            .get_best_align();
        let down = match (side.parent.y(), side.child.y()) {
            (egui::Align::Max, egui::Align::Min) => room.top,
            (egui::Align::Min, egui::Align::Max) => -room.bottom,
            // beside the field
            _ => 0.0,
        };
        // a list egui cannot make narrower stays at the field's side
        let across = if room.left + room.right > 0.0 {
            0.0
        } else {
            room.left
        };
        let by = egui::vec2(across, down);
        if by == egui::Vec2::ZERO {
            return None;
        }
        // `by` on top of what moved the layer before
        let mut moved = before.unwrap_or(TSTransform::IDENTITY);
        moved.translation = egui::vec2(moved.translation.x + by.x, moved.translation.y + by.y);
        ctx.set_transform_layer(layer, moved);
        Some(Self { layer, before })
    }

    /// The layer back where it stands.
    pub(super) fn end(self, ctx: &egui::Context) {
        ctx.set_transform_layer(self.layer, self.before.unwrap_or(TSTransform::IDENTITY));
    }
}
