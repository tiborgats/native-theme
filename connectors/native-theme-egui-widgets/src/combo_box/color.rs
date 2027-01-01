//! The colours of a drop-down: the box in the field and the rows of its list
//! (`docs/todo_v0.8.3_correct-values-facts/kde-more.md` K133, K213, K214).

use native_theme_egui::convert::to_corner_radius;
use native_theme_egui::egui;
use native_theme_egui::native_theme::{
    Color, ColorSwatch, Direction, PartStated, ResolvedTheme as NtResolvedTheme, WidgetState,
};
use native_theme_egui::{Note, ThemeAtlas, to_color32};

use super::{Current, current_key, current_row, item_label, laid_row, list_row};
use crate::highlight::Highlight;
use crate::{fade, reads, small_parts, text};

/// A row of a colour's drop-down, `color` its colour and `selected` whether it is the chosen one
/// ([`ComboBox::selected_color`](super::ComboBox::selected_color)).
///
/// Where the theme states `combo_box.swatch`, the row is an item view's, as `KColorCombo`'s: the
/// text's line and twice the swatch's `row_inset` high, the colour a box that far inside it over
/// `list.highlight` at the swatch's `highlight_margin`: `SELECTED` the current row, the one of
/// [`row`](super::row), `HOVER` the row the pointer is on, `PRESSED` with it. Elsewhere it is
/// [`row`](super::row) with the box in its content's room.
pub fn color_row(ui: &mut egui::Ui, selected: bool, color: egui::Color32) -> egui::Response {
    draw(ui, false, selected, "", Some(color))
}

/// A row of a colour's drop-down with a text, for a colour of the application's own choosing:
/// `color` that colour where there is one yet, its box then under the text. What a click on the
/// row does is the application's, a colour dialog for one; an Enter that clicks it is not passed
/// on to the dialog the drop-down is in.
///
/// The text stands at the row's left in both directions, as KDE draws it; it is `list.item_label`'s
/// where the swatch is stated, every row an item view's then, else the drop-down's own row text
/// (`combo_box.item_label` alone, egui's own where it states nothing, K862); and over a box black or white by
/// the swatch's rule.
pub fn color_text_row(
    ui: &mut egui::Ui,
    selected: bool,
    text: &str,
    color: Option<egui::Color32>,
) -> egui::Response {
    let response = draw(ui, false, selected, text, color);
    if response.clicked() {
        let pass = ui.ctx().cumulative_pass_nr();
        let key = asked_key(ui.layer_id().id);
        ui.data_mut(|d| d.insert_temp(key, pass));
    }
    response
}

/// Where the pass is kept in which a [`color_text_row`] of the list `popup` was clicked.
fn asked_key(popup: egui::Id) -> egui::Id {
    popup.with("native-theme-color-asked")
}

/// Whether a [`color_text_row`] of the list `popup` was clicked in this pass.
pub(super) fn asked(ctx: &egui::Context, popup: egui::Id) -> bool {
    let pass = ctx.cumulative_pass_nr();
    ctx.data_mut(|d| d.remove_temp::<u64>(asked_key(popup))) == Some(pass)
}

/// [`color_text_row`], the list's keys moving its current row where it is `keyed`.
pub(super) fn draw(
    ui: &mut egui::Ui,
    keyed: bool,
    selected: bool,
    words: &str,
    color: Option<egui::Color32>,
) -> egui::Response {
    let atlas = ThemeAtlas::from_ctx(ui.ctx());
    let r = atlas.as_ref().and_then(|atlas| atlas.resolved(ui.ctx()));
    let response = match r.and_then(|r| Some((r, r.combo_box.swatch?))) {
        Some((r, swatch)) => swatch_row(ui, r, &swatch, selected, words, color),
        None => plain_row(ui, r, keyed, selected, words, color),
    };
    response.widget_info(|| {
        let name = match color {
            Some(color) if words.is_empty() => color.to_hex(),
            _ => words.to_owned(),
        };
        egui::WidgetInfo::selected(
            egui::accesskit::Role::Button,
            ui.is_enabled(),
            selected,
            name,
        )
    });
    response
}

/// The height of a row of the swatch's list: the text's line and twice its inset.
pub(super) fn row_height(ui: &egui::Ui, list: &egui::Style, swatch: &ColorSwatch) -> f32 {
    super::line(ui, list) + swatch.row_inset + swatch.row_inset
}

fn swatch_row(
    ui: &mut egui::Ui,
    r: &NtResolvedTheme,
    swatch: &ColorSwatch,
    selected: bool,
    words: &str,
    color: Option<egui::Color32>,
) -> egui::Response {
    let id = ui.next_auto_id();
    let (current, reveal) = current_row(ui, id, selected);
    let size = egui::vec2(ui.available_width(), row_height(ui, ui.style(), swatch));
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    if reveal {
        response.scroll_to_me_animation(None, egui::style::ScrollAnimation::none());
    }
    let mut state = WidgetState::NONE;
    if !ui.is_enabled() {
        state |= WidgetState::DISABLED;
        if response.contains_pointer() && reads::disabled_row_lights(r) {
            state |= WidgetState::HOVER;
        }
    } else {
        if current {
            state |= WidgetState::SELECTED;
        }
        if response.hovered() {
            state |= WidgetState::HOVER;
        }
        if response.is_pointer_button_down_on() {
            state |= WidgetState::HOVER | WidgetState::PRESSED;
        }
    }
    if state != WidgetState::NONE {
        let margin = swatch.highlight_margin;
        let under = egui::Rect::from_min_max(
            egui::pos2(rect.left() + margin.left, rect.top() + margin.top),
            egui::pos2(rect.right() - margin.right, rect.bottom() - margin.bottom),
        );
        let part = r.list.highlight(state);
        let lit = Highlight::of(Some(&part), own(ui, state), &mut Vec::new());
        lit.paint_part(ui, under, &part);
        let bar = r.combo_box.selection_indicator(state);
        let rtl = r.context.direction == Direction::Rtl;
        let bar = small_parts::bar(ui.painter(), under, &bar, rtl);
        ui.painter().extend(bar);
    }
    let room = rect.shrink(swatch.row_inset);
    if let Some(color) = color {
        paint(ui, room, Some(swatch), color);
    }
    if !words.is_empty() {
        let ink = color
            .map(|color| to_color32(swatch.text_on(stated(color))))
            .or_else(|| reads::text_color_of(&r.list.item_label(state)))
            .unwrap_or(ui.visuals().text_color());
        let at = egui::pos2(
            room.left() + swatch.text_inset,
            room.top() + swatch.text_inset,
        );
        let galley = text::line(
            ui,
            egui::RichText::new(words).color(ink),
            room.right() - at.x,
        );
        // the line as high as the room, `text_inset` lower ([`row_height`])
        let middle = room.center().y + swatch.text_inset;
        let label = r.list.item_label(state);
        let row = text::on_row(ui.pixels_per_point(), &galley, at.y, middle, &label);
        let at = egui::pos2(at.x, row.unwrap_or(at.y));
        // over a colour the words are in the one read best on it, which no state changes
        let own = fade::own_disabled_label(state, |q| r.list.item_label(q));
        let taken = fade::outer_fade(ui).filter(|_| own.is_some() && color.is_none());
        fade::unfaded(ui, taken, |ui| {
            ui.painter_at(rect).galley(at, galley, ink);
        });
    }
    response
}

/// The list's own row, a box in its content's room, square, and the text over it in the row's
/// colour, `combo_box.item_label`'s.
fn plain_row(
    ui: &mut egui::Ui,
    r: Option<&NtResolvedTheme>,
    keyed: bool,
    selected: bool,
    words: &str,
    color: Option<egui::Color32>,
) -> egui::Response {
    let Some(color) = color else {
        return list_row(ui, keyed, selected, words);
    };
    let (response, row) = laid_row(ui, keyed, selected, "");
    let padding = ui.spacing().button_padding;
    let room = row.shrink2(padding);
    paint(ui, room, None, color);
    if !words.is_empty() {
        let key = current_key(ui.layer_id().id);
        let current = ui
            .ctx()
            .data(|d| d.get_temp::<Current>(key))
            .map_or(selected, |current| current.is_last(selected));
        let state = if !ui.is_enabled() {
            WidgetState::DISABLED
        } else if current {
            WidgetState::HOVER
        } else {
            WidgetState::NONE
        };
        let ink = r
            .and_then(|r| reads::text_color_of(&item_label(r, state)))
            .unwrap_or(
                ui.style()
                    .interact_selectable(&response, selected)
                    .text_color(),
            );
        let own = r.and_then(|r| fade::own_disabled_label(state, |q| item_label(r, q)));
        let faded = fade::outer_fade(ui);
        // words the opacity dims with the box of the colour fade with it as one
        let whole = faded.zip(r).and_then(|((alpha, _), r)| {
            let ground = fade::ground_of(r, ui.stack().bg_color());
            fade::on_fill(ground, color, ink, alpha).filter(|_| own.is_none())
        });
        let ink = whole.map_or(ink, |(_, shown)| shown);
        let galley = text::line(ui, egui::RichText::new(words).color(ink), room.width());
        let label = r.map(|r| item_label(r, state));
        let top = text::centred(ui.ctx(), &galley, room.center().y, label.as_ref());
        let at = egui::pos2(room.left(), top);
        let taken = faded.filter(|_| own.is_some() || whole.is_some());
        fade::unfaded(ui, taken, |ui| {
            ui.painter_at(response.rect).galley(at, galley, ink);
        });
    }
    response
}

/// egui's look of a row at `state`, where the theme states no highlight.
fn own(ui: &egui::Ui, state: WidgetState) -> Highlight {
    let v = ui.visuals();
    let fill = if state.contains(WidgetState::DISABLED) {
        None
    } else if state.contains(WidgetState::SELECTED) {
        Some(v.selection.bg_fill)
    } else {
        Some(v.widgets.hovered.weak_bg_fill)
    };
    Highlight {
        fill,
        line: egui::Stroke::NONE,
        corners: v.widgets.inactive.corner_radius,
        under_line: 0.0,
    }
}

/// The box of `color` in `room`, at the swatch's corners.
pub(super) fn paint(
    ui: &egui::Ui,
    room: egui::Rect,
    swatch: Option<&ColorSwatch>,
    color: egui::Color32,
) {
    let corners = swatch.map_or(egui::CornerRadius::ZERO, |swatch| {
        to_corner_radius(egui::CornerRadius::ZERO, swatch.radius)
    });
    ui.painter().rect_filled(room, corners, color);
}

/// `room`, the label's, with the swatch's edges for the box in the field. The theme states them
/// for an arrow at the trailing side, at the left from right to left (`rtl`); egui's `ComboBox`
/// lays its arrow at the right, the edges with it, and the caller mirrors the box.
pub(super) fn in_field(room: egui::Rect, swatch: Option<&ColorSwatch>, rtl: bool) -> egui::Rect {
    let Some(inset) = swatch.map(|swatch| swatch.field_inset) else {
        return room;
    };
    let (left, right) = if rtl {
        (inset.right, inset.left)
    } else {
        (inset.left, inset.right)
    };
    egui::Rect::from_min_max(
        egui::pos2(room.left() + left, room.top() + inset.top),
        egui::pos2(room.right() - right, room.bottom() - inset.bottom),
    )
}

/// Tells a screen reader the colour the drop-down `id` shows.
pub(super) fn speak(ui: &egui::Ui, id: egui::Id, color: egui::Color32) {
    let _ = ui
        .ctx()
        .accesskit_node_builder(id, |node| node.set_value(color.to_hex()));
}

/// `color` as the theme's colours are.
fn stated(color: egui::Color32) -> Color {
    let [r, g, b, a] = color.to_srgba_unmultiplied();
    Color::from_srgb8(r, g, b, a)
}

/// The fills of the colour rows' highlight egui cannot paint, in every state a row has, where
/// the theme states a swatch.
pub(super) fn noted(r: &NtResolvedTheme, unmapped: &mut Vec<Note>) {
    if r.combo_box.swatch.is_none() {
        return;
    }
    let (selected, hover) = (WidgetState::SELECTED, WidgetState::HOVER);
    for state in [
        selected,
        hover,
        selected | hover,
        selected | hover | WidgetState::PRESSED,
        WidgetState::DISABLED | hover,
    ] {
        let part = r.list.highlight(state);
        if part.stated.contains(PartStated::FILL) {
            let _ = reads::fill(&part, "list.highlight.fill", unmapped);
        }
    }
}
