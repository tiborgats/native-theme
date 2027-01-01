//! What the Inputs page's samples of `demo::inputs_kit` report about
//! themselves.

use gpui_component::theme::Theme;
use native_theme::{ResolvedTheme as NtTheme, WidgetState};
use native_theme_gpui::{fill_of, stroke_color_of, stroke_width_of};

use super::{WidgetInfo, claim, edge_claim, inputs::upstream_combo_fill, stated_claim};

/// gpui-component's own `Select` whose rows are each as tall as their text
/// (`demo::inputs_kit::tall_select`). Its geometry line is recorded where the
/// builder is applied.
pub fn tall_select(t: &Theme, native: Option<&NtTheme>) -> WidgetInfo {
    let info = trigger(WidgetInfo::new("Select"), t, native, false);
    let refined = native.is_some_and(|r| native_theme_gpui::geometry::select(r).is_ok());
    let info = if refined {
        info.instance("trigger text", "combo_box.label(NONE).color, which geometry::select letters the trigger in over upstream's foreground: the trigger sets its text colour and then refines its style (gpui-component/select.rs, SelectState::render)")
    } else {
        info.color(claim(
            "trigger text",
            "foreground",
            t.foreground,
            "gpui-component/input/input.rs:214",
        ))
    };
    rows(
        info.color(claim(
            "focused border",
            "ring",
            t.ring,
            "gpui-component/select.rs:687",
        ))
        .color(claim(
            "placeholder",
            "muted_foreground",
            t.muted_foreground,
            "gpui-component/select.rs:579",
        )),
        t,
    )
    .instance("row height", "each row's own: Select::variable_item_height(true) measures every item instead of giving all the first one's height, and a text wider than the menu wraps instead of being cut (gpui-component/select.rs, Select::variable_item_height)")
    .not_themeable("own icons", super::own_icons("the caret's ChevronDown (select.rs, Caret), and in its open list Check beside the chosen row (searchable_list/item.rs, SearchableListItemElement)"))
}

/// gpui-component's own `Combobox` of several choices whose rows are each as
/// tall as their text (`demo::inputs_kit::tall_combobox`). Its geometry line
/// is recorded where the builder is applied.
pub fn tall_combobox(t: &Theme, native: Option<&NtTheme>) -> WidgetInfo {
    let info = trigger(
        WidgetInfo::new("Combobox").variant("multiple"),
        t,
        native,
        true,
    )
    .color(claim(
        "trigger text",
        "foreground",
        t.foreground,
        "gpui-component/input/input.rs:214",
    ))
    .color(claim(
        "focused border",
        "ring",
        t.ring,
        "gpui-component/combobox.rs:1103",
    ))
    .color(claim(
        "placeholder",
        "muted_foreground",
        t.muted_foreground,
        "gpui-component/combobox.rs:623",
    ));
    rows(info, t)
        .instance("row height", "each row's own: Combobox::variable_item_height(true) measures every item instead of giving all the first one's height, and a text wider than the menu wraps instead of being cut (gpui-component/combobox.rs, Combobox::variable_item_height)")
        .instance("several choices", "ComboboxState::multiple(true): a click or Enter checks a row or takes its check away and leaves the list open, and the trigger joins the chosen titles with commas (gpui-component/combobox.rs, ComboboxState::multiple)")
        .not_themeable("own icons", super::own_icons("the caret's ChevronDown (select.rs, Caret), and in its open list Check beside each chosen row (searchable_list/item.rs, SearchableListItemElement)"))
}

/// `info` of a trigger of gpui-component's own, a `Combobox`'s where
/// `combobox`, a `Select`'s where not: the fill and the line at rest
/// `demo::inputs_kit` refines it with where the theme states them, upstream's
/// otherwise.
fn trigger(info: WidgetInfo, t: &Theme, native: Option<&NtTheme>, combobox: bool) -> WidgetInfo {
    let Some(r) = native else {
        return upstream_combo_fill(info, t, combobox);
    };
    let rest = r.combo_box.field(WidgetState::NONE);
    if !matches!(fill_of(&rest, "combo_box.field(NONE).fill"), Ok(Some(_))) {
        return upstream_combo_fill(info, t, combobox).config("surface", "none: the theme states no value gpui can take at combo_box.field(NONE).fill, so the trigger keeps upstream's fill and edge");
    }
    info.colors(stated_claim(
        "trigger fill",
        "combo_box.field(NONE).fill",
        fill_of(&rest, "combo_box.field(NONE).fill"),
        "showcase",
    ))
    .colors(edge_claim(
        "trigger border",
        "combo_box.field(NONE).stroke.color",
        stroke_color_of(&rest),
        stroke_width_of(&rest),
        "showcase",
    ))
    .not_themeable("hover", "the trigger sets no hover style, and neither the Select nor the Combobox takes one from a caller, so combo_box.field(HOVER) has no receiver here; the page's other drop-downs draw it")
}

/// `info` with what an open list of gpui-component's `Select` or `Combobox`
/// paints on `t`.
fn rows(info: WidgetInfo, t: &Theme) -> WidgetInfo {
    info.color(claim(
        "popup bg",
        "popover",
        t.popover,
        "gpui-component/styled.rs:324",
    ))
    .color(claim(
        "row text",
        "foreground",
        t.foreground,
        "gpui-component/searchable_list/item.rs:109",
    ))
    .color(claim(
        "row hover, accent at 70%",
        "accent",
        t.accent.opacity(0.7),
        "gpui-component/searchable_list/item.rs:118",
    ))
    .color(claim(
        "row hover text",
        "accent_foreground",
        t.accent_foreground,
        "gpui-component/searchable_list/item.rs:119",
    ))
    .color(claim(
        "selected row",
        "accent",
        t.accent,
        "gpui-component/searchable_list/item.rs:124",
    ))
    .color(claim(
        "selected row text",
        "accent_foreground",
        t.accent_foreground,
        "gpui-component/searchable_list/item.rs:125",
    ))
    .instance("second line", "the item's own text, text_xs in the row's colour: an item draws its row itself (gpui-component/searchable_list/delegate.rs, SearchableListItem)")
}

/// A `DatePicker` whose today is the one of the time zone `zone`
/// (`demo::inputs_kit::zoned_date_picker`).
#[cfg(feature = "widgets")]
pub fn zoned_date_picker(t: &Theme, zone: &str) -> WidgetInfo {
    super::inputs::date_picker(t)
        .color(claim(
            "today",
            "accent",
            t.accent,
            "gpui-component/time/calendar.rs:199",
        ))
        .instance("time zone", format!("{zone}, by DatePickerState::time_zone: the day its calendar marks as today, and the month it opens on with no date, are that zone's and not the system's (gpui-component/time/date_picker.rs, DatePickerState::time_zone)"))
}
