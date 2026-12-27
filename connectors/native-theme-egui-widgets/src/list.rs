//! [`CheckRow`]: a list's row with a check box before its text (`list.item_check`;
//! `docs/todo_v0.8.3_correct-values-facts/kde-more.md` K822, K1007).

use native_theme_egui::egui;
use native_theme_egui::native_theme::{
    Direction, ListKind, ListQuery, ListVariant, PartStated, ResolvedTheme, WidgetState,
};
use native_theme_egui::{ThemeAtlas, padding_of};

use crate::highlight::Highlight;
use crate::{menu, reads, text};

/// A row of a list whose item can be checked: a check box before its text, as a `QListView`
/// draws a checkable item.
///
/// Where the theme states `list.item_check`'s size and its margin on the row's leading side and
/// before the text (kde-breeze, left to right), the row is as wide as the room it is given and
/// as high as `list.row`'s least height, else its text's line and egui's `button_padding` above
/// and below, and at least as high as the box and the margins above and below it where both are
/// stated (kde-more.md K822: rows 26 high with a box of 16, 24 without). The box stands the
/// leading margin from the row's leading edge, centred across the row, and the text starts the
/// margin before the text after the box (K822: the box at x 7, the text at 32). The box is the
/// check box's indicator as a checkable menu item paints it, `checkbox.indicator` at the row's
/// check state: disabled where the row is, hovered while the pointer is anywhere on the row but
/// in a disabled row, and in a selected row as in an unselected one (K1007). The row's
/// highlight is `list.highlight` at its state, selected ([`CheckRow::selected`]), hovered or
/// disabled, its text lettered `list.item_label` at that state, a plain list's.
///
/// A click on an enabled row's box toggles the check, which the response tells by `changed`,
/// and is no click of the row (K1007: it does not select the row); on a disabled row's box,
/// nothing. A click elsewhere on the row is the response's click, the caller selecting it.
///
/// Where the theme states no such place (right to left under kde-breeze, which the probe read
/// no ink of), or no atlas is installed, egui's own check box labelled by the row's text, the
/// nearest of egui's widgets: a click anywhere on it toggles it, and the selection is not
/// shown. Not drawn: a partly checked box.
#[must_use = "You should put this widget in a ui with `ui.add(widget);`"]
pub struct CheckRow<'a> {
    checked: &'a mut bool,
    text: egui::RichText,
    selected: bool,
    view_focused: bool,
}

impl<'a> CheckRow<'a> {
    /// A row of `text`, its box `checked`, not selected, in a view that holds the focus.
    pub fn new(checked: &'a mut bool, text: impl Into<egui::RichText>) -> Self {
        Self {
            checked,
            text: text.into(),
            selected: false,
            view_focused: true,
        }
    }

    /// Whether the row is drawn selected.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Whether the list the row stands in holds the focus, which the application keeps, as a
    /// row of it does: a row of a list without it, or in a window without the system's focus,
    /// takes its highlight and text `UNFOCUSED_VIEW` too, as KDE's inactive palette draws them
    /// (kde-more.md K1007: a selected row #c2e0f5 light where #3daee9 in a focused list).
    /// Unset, `true`.
    pub fn view_focused(mut self, focused: bool) -> Self {
        self.view_focused = focused;
        self
    }
}

/// Where a checkable row's box lies (`list.item_check`, kde-more.md K822): its size, its room
/// from the row's leading edge and before the row's text, and the least height of a row that
/// holds it.
#[derive(Clone, Copy, Debug)]
struct Place {
    size: egui::Vec2,
    leading: f32,
    before_text: f32,
    /// The box's height and its room above and below it, where both rooms are stated.
    high: Option<f32>,
}

impl Place {
    /// The place `list.item_check` states for `query` under `r`; `None` where it states no
    /// size, or no room on the row's leading side or before its text.
    fn of(r: &ResolvedTheme, query: ListQuery) -> Option<Self> {
        let part = r.list.item_check(query);
        let length = |v: f32| (v.is_finite() && v >= 0.0).then_some(v);
        let side =
            |flag: PartStated, v: f32| part.stated.contains(flag).then(|| length(v)).flatten();
        let m = &part.margin;
        let (leading, trailing) = if r.context.direction == Direction::Rtl {
            (
                side(PartStated::MARGIN_RIGHT, m.right),
                side(PartStated::MARGIN_LEFT, m.left),
            )
        } else {
            (
                side(PartStated::MARGIN_LEFT, m.left),
                side(PartStated::MARGIN_RIGHT, m.right),
            )
        };
        let [width, height] = part.min_size.map(|v| v.and_then(length));
        let (width, height) = (width?, height?);
        let above = side(PartStated::MARGIN_TOP, m.top);
        let below = side(PartStated::MARGIN_BOTTOM, m.bottom);
        Some(Self {
            size: egui::vec2(width, height),
            leading: leading?,
            before_text: trailing?,
            high: above
                .zip(below)
                .map(|(above, below)| above + height + below),
        })
    }
}

/// The query of a plain list's row in `state`.
fn query(state: WidgetState) -> ListQuery {
    ListQuery::new(state).variant(ListKind {
        variant: ListVariant::Plain,
        alternate: false,
    })
}

/// egui's own highlight of a row in `state`: the selection's fill while selected, the hovered
/// widget's while hovered, none while disabled.
fn own(ui: &egui::Ui, state: WidgetState) -> Highlight {
    let v = ui.visuals();
    let fill = if state.contains(WidgetState::DISABLED) {
        None
    } else if state.contains(WidgetState::SELECTED) {
        Some(v.selection.bg_fill)
    } else if state.contains(WidgetState::HOVER) {
        Some(v.widgets.hovered.weak_bg_fill)
    } else {
        None
    };
    Highlight {
        fill,
        line: egui::Stroke::NONE,
        corners: v.widgets.inactive.corner_radius,
        under_line: 0.0,
    }
}

impl egui::Widget for CheckRow<'_> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let CheckRow {
            checked,
            text,
            selected,
            view_focused,
        } = self;
        let atlas = ThemeAtlas::from_ctx(ui.ctx());
        let themed = atlas
            .as_ref()
            .and_then(|atlas| atlas.resolved(ui.ctx()))
            .and_then(|r| Place::of(r, query(WidgetState::NONE)).map(|place| (r, place)));
        let Some((r, place)) = themed else {
            return ui.checkbox(checked, text);
        };
        let rtl = r.context.direction == Direction::Rtl;
        let enabled = ui.is_enabled();
        let rest = query(WidgetState::NONE);
        let [top, right, bottom, left] = padding_of(&r.list.row(rest));
        let own_padding = ui.spacing().button_padding;
        let label = r.list.item_label(rest);
        let galley = text::line(ui, text.clone(), f32::INFINITY);
        let line = galley.size().y;
        let stated = r.list.row(rest).min_size[1].filter(|h| h.is_finite() && *h > 0.0);
        let lined = line + top.unwrap_or(own_padding.y) + bottom.unwrap_or(own_padding.y);
        let height = stated
            .unwrap_or(lined)
            .max(place.high.unwrap_or(place.size.y));
        let size = egui::vec2(ui.available_width(), height);
        let (rect, mut response) = ui.allocate_exact_size(size, egui::Sense::click());
        let box_left = if rtl {
            rect.right() - place.leading - place.size.x
        } else {
            rect.left() + place.leading
        };
        let box_rect = egui::Rect::from_min_size(
            egui::pos2(box_left, rect.center().y - 0.5 * place.size.y),
            place.size,
        );
        // laid after the row, so that a press on it is the box's, not the row's
        let check = ui.interact(box_rect, response.id.with("check"), egui::Sense::click());
        if enabled && check.clicked() {
            *checked = !*checked;
            response.mark_changed();
        }
        let on = response.contains_pointer() || check.contains_pointer();
        let mut state = WidgetState::NONE;
        if !enabled {
            state |= WidgetState::DISABLED;
        } else if selected {
            state |= WidgetState::SELECTED;
        }
        if on {
            state |= WidgetState::HOVER;
        }
        // a list without the focus, or in a window without the system's, draws its rows from
        // the Inactive group (kde-more.md K310, K1007)
        if !view_focused || !ui.input(|i| i.focused) {
            state |= WidgetState::UNFOCUSED_VIEW;
        }
        if state.difference(WidgetState::UNFOCUSED_VIEW) != WidgetState::NONE {
            let part = r.list.highlight(query(state));
            let margin = &part.margin;
            let inset = |flag: PartStated, v: f32| {
                if part.stated.contains(flag) && v.is_finite() {
                    v
                } else {
                    0.0
                }
            };
            let under = egui::Rect::from_min_max(
                egui::pos2(
                    rect.left() + inset(PartStated::MARGIN_LEFT, margin.left),
                    rect.top() + inset(PartStated::MARGIN_TOP, margin.top),
                ),
                egui::pos2(
                    rect.right() - inset(PartStated::MARGIN_RIGHT, margin.right),
                    rect.bottom() - inset(PartStated::MARGIN_BOTTOM, margin.bottom),
                ),
            );
            Highlight::of(Some(&part), own(ui, state), &mut Vec::new()).paint(ui, under);
        }
        // the box as in an unselected row, unchanged by the pointer in a disabled one (K1007)
        let box_state = if !enabled {
            WidgetState::DISABLED
        } else if on {
            WidgetState::HOVER
        } else {
            WidgetState::NONE
        };
        menu::paint_check_box(ui, r, box_rect, (box_state, *checked));
        let words = r.list.item_label(query(state));
        let ink = reads::text_color_of(&words)
            .or_else(|| reads::text_color_of(&label))
            .unwrap_or(ui.visuals().text_color());
        let start = place.size.x + place.leading + place.before_text;
        let end = if rtl {
            left.unwrap_or(own_padding.x)
        } else {
            right.unwrap_or(own_padding.x)
        };
        let room = (rect.width() - start - end).max(0.0);
        let galley = text::line(ui, text.color(ink), room);
        let x = if rtl {
            rect.right() - start - galley.size().x
        } else {
            rect.left() + start
        };
        let centred = rect.center().y - 0.5 * galley.size().y;
        let y = text::on_row(
            ui.pixels_per_point(),
            &galley,
            centred,
            rect.center().y,
            &words,
        )
        .unwrap_or(centred);
        let name = galley.text().to_owned();
        ui.painter_at(rect).galley(egui::pos2(x, y), galley, ink);
        let on_now = *checked;
        response.widget_info(|| {
            egui::WidgetInfo::selected(egui::accesskit::Role::CheckBox, enabled, on_now, &name)
        });
        response
    }
}
