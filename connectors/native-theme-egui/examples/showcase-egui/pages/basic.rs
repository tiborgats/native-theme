//! Basic: the controls the three showcases all draw, in the same order, with the same labels,
//! values and states, packed onto one screen in one to five columns, so the gpui, iced and egui
//! captures compare control by control. Each control goes through the seam its palette page
//! gives it; what egui leaves to the call site is applied per call from the theme. Every
//! element of `docs/showcase-elements.toml` the page draws is placed where it is drawn, its
//! parts too, for `--dump-layout` and Widget Info.

use egui::Button;
use egui::IntoAtoms as _;
use egui::class::Classes;
use egui::widget_style::{ButtonStyle, CheckboxStyle, StyleArgs, TextEditStyle, WidgetState};
use native_theme::WidgetState as NtState;
use native_theme::icons::IconRole;
use native_theme::icons::IconSet;
use native_theme::{ListInteraction, ListKind, ListQuery, ListVariant, PartStated, ResolvedTheme};
use native_theme_egui::convert::{to_corner_radius, to_margin};
use native_theme_egui::{NativeThemeUiExt as _, Role, RoleVariant, Surface, TextRole};
use native_theme_egui_widgets::button::{Button as ThemedButton, ButtonKind, in_tool_margin};
use native_theme_egui_widgets::check_box::CheckBox;
use native_theme_egui_widgets::combo_box::{self, ComboBox};
use native_theme_egui_widgets::expander::Expander;
use native_theme_egui_widgets::links;
use native_theme_egui_widgets::parts::Parts;
use native_theme_egui_widgets::progress_bar::ProgressBar;
use native_theme_egui_widgets::radio_button::RadioButton;
use native_theme_egui_widgets::segmented_control::SegmentedControl;
use native_theme_egui_widgets::slider::Slider;
use native_theme_egui_widgets::spin_box::SpinBox;
use native_theme_egui_widgets::spinner::Spinner;
use native_theme_egui_widgets::switch::Switch;
use native_theme_egui_widgets::table::Table;
use native_theme_egui_widgets::table::egui_extras::Column;

use super::{
    DemoState, Field, Framed, button_min_size, caption, field_frame, input_min_size,
    paint_field_edges, text_area_frame,
};
use crate::app::OldAtlas;
use crate::demo::{self, Registry};

/// The width of the Basic page's text fields, drop-down, number input, slider and progress
/// bar, and of a switch whose label and track lie at its ends (`switch.label_gap_stretches`).
/// The model states no such width; it is the Basic page's own, the gpui showcase's and
/// the iced showcase's `BASIC_WIDTH` too, so the three pages lay the same controls out alike.
pub(crate) const BASIC_WIDTH: f32 = 140.0;

/// The width of the Basic page's text area, list, expander, card, separator and table: the
/// Basic page's own, as `BASIC_WIDTH`, and the gpui and iced showcases' `BASIC_WIDE`.
pub(crate) const BASIC_WIDE: f32 = 170.0;

/// The fewest and the most columns the page lays its groups out in.
const MIN_COLUMNS: usize = 1;
const MAX_COLUMNS: usize = 5;

/// The Segmented control's group, by its index in reading order.
const SEGMENTED_GROUP: usize = 10;

/// The drop-down's rows.
const FRUITS: [&str; 3] = ["Apple", "Banana", "Cherry"];

/// The progress bar's value: the datum on display, not a style value.
const PROGRESS: f32 = 0.4;

/// The tab bar's tabs, and the segmented control's segments.
const TABS: [&str; 2] = ["One", "Two"];
const SEGMENTS: [&str; 3] = ["Day", "Week", "Month"];

/// The list's rows, and how many of them it shows: data of the page.
pub(crate) const LIST_ROWS: usize = 8;
pub(crate) const LIST_VISIBLE: usize = 3;
/// The list's disabled row, its third (`basic.list.row_3`), as in the gpui and iced showcases.
pub(crate) const LIST_DISABLED: usize = 2;

/// The text area's text, three lines.
pub(crate) const AREA_TEXT: &str = "Line one\nLine two\nLine three";
const AREA_ROWS: usize = 3;

/// The number input's value, range and step: data of the page.
pub(crate) const NUMBER: f64 = 42.0;
const NUMBER_RANGE: std::ops::RangeInclusive<f64> = 0.0..=100.0;
const NUMBER_STEP: f64 = 1.0;

/// The table's header and rows, and the row shown selected (the second): data of the page.
const TABLE_HEADER: [&str; 2] = ["Name", "Size"];
pub(crate) const TABLE_ROWS: [[&str; 2]; 2] = [["a.txt", "1 KB"], ["b.png", "20 KB"]];
pub(crate) const TABLE_SELECTED: usize = 1;

/// The page's groups in reading order (Basic page v6): the five columns' groups, left to right,
/// each column top to bottom, which the tests check the page against.
#[cfg(test)]
pub(crate) const GROUPS: [&str; 20] = [
    "Buttons",
    "Checkboxes",
    "Radio buttons",
    "Drop-down",
    "Text inputs",
    "Text area",
    "Slider",
    "Switches",
    "Number input",
    "Spinner",
    "Segmented control",
    "Card",
    "Typography",
    "Separator",
    "Progress bar",
    "List",
    "Icons",
    "Tabs",
    "Expander",
    "Table",
];

/// Each column's groups, top to bottom, as indices of the groups in reading order, for the
/// page's five, four, three, two and one columns: the gpui and iced pages' arrangements
/// (docs/showcase-elements.toml, the Basic page).
pub(crate) const FIVE: [&[usize]; 5] = [
    &[0, 1, 2, 3],
    &[4, 5, 6],
    &[7, 8, 9, 10, 11],
    &[12, 13, 14, 15],
    &[16, 17, 18, 19],
];
pub(crate) const FOUR: [&[usize]; 4] = [
    &[0, 1, 2, 3, 18],
    &[4, 5, 6, 16],
    &[7, 8, 9, 10, 11, 17],
    &[12, 13, 14, 15, 19],
];
pub(crate) const THREE: [&[usize]; 3] = [
    &[0, 1, 2, 3, 15, 18],
    &[4, 5, 6, 13, 14, 16, 19],
    &[7, 8, 9, 10, 11, 12, 17],
];
pub(crate) const TWO: [&[usize]; 2] = [
    &[0, 1, 2, 3, 7, 12, 15, 17, 18],
    &[4, 5, 6, 8, 9, 10, 11, 13, 14, 16, 19],
];
pub(crate) const ONE: [&[usize]; 1] = [&[
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19,
]];

/// The groups of each column of a page of `columns` columns.
pub(crate) fn arrangement(columns: usize) -> &'static [&'static [usize]] {
    match columns {
        5 => &FIVE,
        4 => &FOUR,
        3 => &THREE,
        2 => &TWO,
        _ => &ONE,
    }
}

/// Whether a page of `columns` columns lays the Segmented control out in its last column, which
/// the page's right margin follows.
fn segmented_in_last_column(columns: usize) -> bool {
    arrangement(columns)
        .last()
        .is_some_and(|column| column.contains(&SEGMENTED_GROUP))
}

/// What the page's column rule ([`column_count`]) reads of the installed 0.8.0 theme, each
/// length egui's own where the theme states none (0.8.0 spec §10, rule 0): the space egui itself
/// puts at that place, and so too without an installed 0.8.0 theme.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ColumnRule {
    /// `layout.window_margin`, the content panel's inner margin on each side; where unstated,
    /// egui's own `Frame::central_panel` margin, which the panel then keeps (egui-0.37.0
    /// `src/containers/frame.rs:191-193`, `inner_margin(8)`, the same on every side).
    pub(crate) margin: f32,
    /// `layout.section_gap`, between the columns; where unstated, the gap egui lays columns
    /// out apart, `item_spacing.x` (egui-0.37.0 `src/ui.rs:2665`, `Ui::columns`).
    pub(crate) gap: f32,
    /// `layout.widget_gap`, the gap between neighbouring widgets of a row; where unstated,
    /// egui's own `item_spacing.x`, which the connector then leaves (egui-0.37.0
    /// `src/style.rs:1565`).
    pub(crate) widget_gap: f32,
    /// `scrollbar.overlay_mode` where the connector writes the scroll style ([`written_bar`]),
    /// else egui's own `ScrollStyle::floating`, which the style then keeps.
    pub(crate) overlay: bool,
    /// The scroll bar's groove width, `native_theme_egui::scrollbar_groove_width`, where the connector writes
    /// the scroll style ([`written_bar`]), else egui's own `ScrollStyle::bar_width`.
    pub(crate) groove: f32,
    /// The widest fixed-width control the theme states on the page: `combo_box.field(NONE)
    /// .min_size[0]`, the two tabs at `tab.tab(NONE).min_size[0]` `tab.item_gap` apart (where
    /// unstated, the page style's `item_spacing.x`, which the tab scope keeps) with room
    /// for both of the selected tab's flares, `2 * tab.active_outward_corner_radius` where the
    /// tab bar draws them (`demo::outward_radius`), `BASIC_WIDE` and `BASIC_WIDTH`.
    pub(crate) widest: f32,
}

impl ColumnRule {
    /// The rule of the installed 0.8.0 theme `r`, where `own` is the page's egui style, whose
    /// item spacing, central panel margin and scroll style an unstated length keeps.
    pub(crate) fn of(r: Option<&native_theme::ResolvedTheme>, own: &egui::Style) -> Self {
        let metric = |read: fn(&native_theme::LayoutMetrics) -> Option<f32>, own: f32| {
            r.and_then(|r| read(&r.layout)).unwrap_or(own)
        };
        let panel = egui::Frame::central_panel(own).inner_margin;
        let rows = own.spacing.item_spacing;
        let scroll = &own.spacing.scroll;
        let tab_min = r
            .and_then(|r| r.tab.tab(NtState::NONE).min_size[0])
            .unwrap_or_default();
        // As the tab bar lays its tabs out (`demo::TabLook::of`): the tab scope's
        // `item_spacing.x`, `tab.item_gap` where stated, else the page style's, which the scope
        // keeps.
        let item_gap = r.and_then(|r| r.tab.item_gap).unwrap_or(rows.x);
        let flare = r.and_then(demo::outward_radius).unwrap_or_default();
        let tabs = tab_min + tab_min + item_gap + flare + flare;
        let bar = r.and_then(written_bar);
        Self {
            margin: metric(|l| l.window_margin, panel.leftf()),
            gap: metric(|l| l.section_gap, rows.x),
            widget_gap: metric(|l| l.widget_gap, rows.x),
            overlay: bar.map_or(scroll.floating, |(overlay, _)| overlay),
            groove: bar.map_or(scroll.bar_width, |(_, groove)| groove),
            widest: combo_min_width(r)
                .unwrap_or_default()
                .max(tabs)
                .max(BASIC_WIDE)
                .max(BASIC_WIDTH),
        }
    }
}

/// `scrollbar.overlay_mode` and the groove width (`native_theme_egui::scrollbar_groove_width`) where the
/// connector writes them into the egui scroll style: only where the theme states both the
/// groove's and the thumb's width, `scrollbar.track(NONE; orientation=Vertical).min_size[0]` and
/// `scrollbar.thumb(NONE; orientation=Vertical).min_size[0]` (the connector's
/// `style/derived.rs`, `apply_base`); else `None`, and the style keeps egui's own
/// `ScrollStyle`, its floating and its width both (0.8.0 spec §10, rule 0).
pub(crate) fn written_bar(r: &ResolvedTheme) -> Option<(bool, f32)> {
    let vertical = native_theme::StyleQuery::<()>::new(NtState::NONE)
        .orientation(native_theme::Orientation::Vertical);
    let groove = native_theme_egui::scrollbar_groove_width(r).ok()?;
    r.scrollbar.thumb(vertical).min_size[0]?;
    Some((r.scrollbar.overlay_mode, groove))
}

/// How many columns the page lays its groups out in, from the theme alone (`rule`, each length
/// egui's own where the theme states none), as the gpui and iced pages count them: the most, of five down to one, whose width,
/// `(page - (n - 1) * layout.section_gap) / n`, holds the widest fixed-width control the theme
/// states on the page (`ColumnRule::widest`), where `page` is `content_width` less
/// `layout.window_margin` on both sides and, where `scrollbar.overlay_mode` is false, the groove
/// width a scrolling page keeps free. The column also holds `segmented`, the Segmented
/// control's own width as egui laid it out (`DemoState::segmented_width`), whose segments stay
/// on one row: the control may reach into the section gap after its column, but keeps
/// `layout.widget_gap`, the gap the page's rows keep between neighbouring widgets (Button and
/// Primary), from the next column's left edge (M9-166); in the last column it may reach into
/// the page's right margin, `layout.window_margin`, keeping `layout.widget_gap` from the content
/// panel's edge or its scroll bar: where `scrollbar.overlay_mode` is true the bar floats over
/// that margin, its groove width taken off the room. One where not even one does: the page is
/// then wider than its area.
pub(crate) fn column_count(rule: &ColumnRule, content_width: f32, segmented: f32) -> usize {
    let ColumnRule {
        margin,
        gap,
        widget_gap,
        overlay,
        groove,
        widest,
    } = *rule;
    let gutter = if overlay { 0.0 } else { groove };
    // a floating bar takes no width of the page, and is drawn over its right margin
    let overlay = if overlay { groove } else { 0.0 };
    let page = content_width - margin - margin - gutter;
    (MIN_COLUMNS..=MAX_COLUMNS)
        .rev()
        .find(|&n| {
            let column = (page - (n as f32 - 1.0) * gap) / n as f32;
            // past the column into the section gap, or in the last column into the page's
            // right margin, keeping `layout.widget_gap` from what lies beyond either: the
            // scroll area's edge, or a floating bar drawn over the margin
            let room = if segmented_in_last_column(n) {
                column + margin - overlay - widget_gap
            } else {
                column + gap - widget_gap
            };
            column >= widest && room >= segmented
        })
        .unwrap_or(MIN_COLUMNS)
}

/// One group of the page, by its index in reading order.
fn group(
    ix: usize,
    reg: &mut Registry,
    state: &mut DemoState,
    atlas: &OldAtlas,
    ui: &mut egui::Ui,
    chosen: &(IconSet, Option<String>),
) {
    match ix {
        0 => buttons(reg, atlas, ui),
        1 => checkboxes(reg, atlas, ui),
        2 => radios(reg, state, ui),
        // The companion crate's drop-down (docs/archive/todo_egui-widgets-spec.md §4.6).
        3 => drop_down(reg, state, atlas, ui),
        4 => text_inputs(reg, state, atlas, ui),
        5 => text_area(reg, state, atlas, ui),
        // The companion crate's slider (docs/archive/todo_egui-widgets-spec.md §4.2).
        6 => slider(reg, state, ui),
        7 => switches(reg, atlas, ui),
        8 => number_input(reg, state, ui),
        9 => spinner(reg, ui),
        10 => segmented(reg, state, ui),
        11 => card(reg, atlas, ui),
        12 => typography(reg, ui),
        13 => separator(reg, ui),
        14 => progress_bar(reg, ui),
        15 => list_group(reg, state, atlas, ui),
        16 => icons_group(reg, state, atlas, ui, chosen),
        17 => tabs(reg, state, atlas, ui),
        18 => expander(reg, ui),
        _ => table_group(reg, ui),
    }
}

/// Columns of equal width, as many as [`column_count`] counts from the content panel's width,
/// `layout.section_gap` apart, the gap the count takes, and where the theme states none egui's
/// own gap between columns, `item_spacing.x` (`ColumnRule::gap`); each a stack of groups
/// top-aligned, `layout.section_gap` apart and, where unstated, egui's own gap between the
/// widgets of a top-down `Ui`, `item_spacing.y` (egui-0.37.0 `src/layout.rs:759`,
/// `Layout::advance_after_rects`), each group in a top-down `Ui` of its own with its rows the
/// connector's `item_spacing` apart (`layout.widget_gap`, else egui's own): each column is laid
/// out in a `Ui` of its own at its place, so a group wider than its column shows as the
/// overflow it is, and the next column does not move.
pub(crate) fn show(
    reg: &mut Registry,
    state: &mut DemoState,
    atlas: &OldAtlas,
    ui: &mut egui::Ui,
    chosen: &(IconSet, Option<String>),
) {
    let rule = ColumnRule::of(atlas.shown(ui.ctx()), ui.style());
    let gap = rule.gap;
    let below = demo::metric(ui, |l| l.section_gap).unwrap_or(ui.spacing().item_spacing.y);
    let origin = ui.cursor().min;
    let count = column_count(&rule, state.content_width, state.segmented_width);
    let columns = count as f32;
    let page_width = ui.available_width();
    let width = ((page_width - gap * (columns - 1.0)) / columns).max(0.0);
    let mut used = egui::Rect::NOTHING;
    let pixels = ui.pixels_per_point();
    for (column, members) in arrangement(count).iter().enumerate() {
        // The left edge on a whole pixel, so a one-pixel border a control at the column's start
        // draws is one pixel wide, not two half-covered ones; the column the width the page
        // gives it, fraction and all, as the iced page's, so a row wraps where theirs does.
        let left = origin.x + column as f32 * (width + gap);
        let snap = |x: f32| egui::emath::GuiRounding::round_to_pixels(x, pixels);
        let rect = egui::Rect::from_x_y_ranges(
            snap(left)..=snap(left) + width,
            origin.y..=origin.y + ui.available_height(),
        );
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .id_salt(("basic column", column))
                .max_rect(rect)
                .layout(egui::Layout::top_down(egui::Align::Min)),
        );
        // The groups follow one another `below` apart and no more: the column adds no
        // `item_spacing` between them, each group's own `Ui` puts it between its rows, and a
        // group's heading, first in its `Ui`, adds nothing (`caption`).
        let rows = child.spacing().item_spacing;
        child.spacing_mut().item_spacing.y = 0.0;
        for (place, &ix) in members.iter().enumerate() {
            if place > 0 {
                child.add_space(below);
            }
            let _laid = child.scope_builder(
                egui::UiBuilder::new()
                    .id_salt(("basic group", ix))
                    .layout(egui::Layout::top_down(egui::Align::Min)),
                |ui| {
                    ui.spacing_mut().item_spacing = rows;
                    group(ix, reg, state, atlas, ui, chosen);
                },
            );
            #[cfg(test)]
            reg.basic_groups.push((ix, _laid.response.rect));
        }
        let content = child.min_rect();
        // The column's edges on the pixels egui paints them on, both rounded the same way: the
        // left one snapped above, the right one, `width` on from it, snapped too, not a rounded
        // left edge with the unrounded width.
        let right = snap(rect.right());
        reg.place(
            ui,
            &format!("basic.column_{}", column.saturating_add(1)),
            egui::Rect::from_min_max(rect.min, egui::pos2(right, rect.top() + content.height())),
        );
        used = used.union(content);
    }
    if used.is_positive() {
        reg.place(
            ui,
            "basic.page",
            egui::Rect::from_min_size(origin, egui::vec2(page_width, used.max.y - origin.y)),
        );
        // The page takes its own width, whatever reaches into its right margin (the Segmented
        // control in the last column may, `column_count`): a wider rectangle would widen the
        // margin's frame, the scroll area and the panel past the window.
        let page = egui::Rect::from_min_max(
            used.min,
            egui::pos2(used.max.x.min(origin.x + page_width), used.max.y),
        );
        ui.advance_cursor_after_rect(page);
    }
}

/// A group's heading, the element `id`.
fn heading(reg: &mut Registry, ui: &mut egui::Ui, id: &str, text: &str) {
    let response = caption(reg, ui, text);
    reg.tag(id, &response);
}

/// `text` as a widget of `ui` lays it out (`egui/src/atomics/atom_kind.rs:134-135`): on one
/// line, in `font`.
fn text_size(
    ui: &egui::Ui,
    text: impl Into<egui::WidgetText>,
    font: egui::FontSelection,
) -> egui::Vec2 {
    text.into()
        .into_galley(ui, Some(egui::TextWrapMode::Extend), f32::INFINITY, font)
        .size()
}

/// `rect` less `margin` on each side, spelled in `f32` as egui's `Rect - MarginF32` computes it
/// (`epaint/src/margin_f32.rs:269-279`).
fn inside(rect: egui::Rect, margin: egui::epaint::MarginF32) -> egui::Rect {
    egui::Rect::from_min_max(
        egui::pos2(rect.min.x + margin.left, rect.min.y + margin.top),
        egui::pos2(rect.max.x - margin.right, rect.max.y - margin.bottom),
    )
}

/// Where a text-only `Button` of `ui` laid its label out: the text in the button style's font,
/// placed in the button less its frame's margin by the layout's alignment
/// (`egui/src/widgets/button.rs:325-367`, `egui/src/widget_style.rs:146-171`,
/// `egui/src/atomics/atom_layout.rs:340-342`, `:619`).
fn button_label(
    ui: &egui::Ui,
    button: &egui::Response,
    text: impl Into<egui::WidgetText>,
) -> egui::Rect {
    let style = ui
        .ctx()
        .get_widget_style::<ButtonStyle>(&StyleArgs {
            classes: &Classes::default(),
            state: WidgetState::Inactive,
            stack: ui.stack(),
            style: ui.style(),
            ctx: ui.ctx(),
        })
        .atom_layout;
    let size = text_size(
        ui,
        text,
        egui::FontSelection::FontId(style.text_style.font_id),
    );
    let inner = inside(button.rect, style.frame.total_margin());
    let layout = ui.layout();
    egui::Align2([layout.horizontal_align(), layout.vertical_align()])
        .align_size_within_rect(size, inner)
}

/// The parts of an egui `Checkbox` of `ui` (`egui/src/widgets/checkbox.rs:76-140`): its box
/// atom `checkbox_size` wide at the start of the row, the box that size square on the row's
/// centre line, the check mark `check_size` square in it (drawn only when checked), the label
/// `icon_spacing` after the atom, centred on the row.
fn checkbox_parts(
    ui: &egui::Ui,
    control: &egui::Response,
    text: egui::RichText,
    checked: bool,
) -> Vec<(&'static str, egui::Rect)> {
    let style = ui.ctx().get_widget_style::<CheckboxStyle>(&StyleArgs {
        classes: &Classes::default(),
        state: WidgetState::Inactive,
        stack: ui.stack(),
        style: ui.style(),
        ctx: ui.ctx(),
    });
    let inner = inside(control.rect, style.atom_layout.frame.total_margin());
    let atom = egui::Rect::from_x_y_ranges(
        inner.left()..=inner.left() + style.checkbox_size,
        inner.y_range(),
    );
    let indicator = egui::Rect::from_center_size(
        egui::pos2(atom.left() + 0.5 * style.checkbox_size, atom.center().y),
        egui::Vec2::splat(style.checkbox_size),
    );
    let size = text_size(ui, text, egui::FontSelection::Default);
    let label = egui::Rect::from_min_size(
        egui::pos2(
            atom.right() + ui.spacing().icon_spacing,
            atom.center().y - 0.5 * size.y,
        ),
        size,
    );
    let mut parts = vec![("indicator", indicator)];
    if checked {
        parts.push((
            "mark",
            egui::Rect::from_center_size(indicator.center(), egui::Vec2::splat(style.check_size)),
        ));
    }
    parts.push(("label", label));
    parts
}

/// A companion-crate widget's `Parts`, each placed as `<id>.<element part>`: `names` pairs the
/// widget's part with the element list's.
fn place_parts(
    reg: &mut Registry,
    ui: &egui::Ui,
    id: &str,
    response: &egui::Response,
    names: &[(&str, &str)],
) {
    let Some(parts) = Parts::of(response) else {
        return;
    };
    for (part, element) in names {
        if let Some(rect) = parts.get(part) {
            reg.place(ui, &format!("{id}.{element}"), rect);
        }
    }
}

/// A text-only button in the button role's `variant`, the element `id`, its label placed as
/// `<id>.label`: `add` adds it with its label `text`, one line box tall (`demo::lined`).
fn text_button(
    reg: &mut Registry,
    ui: &mut egui::Ui,
    (id, kind, variant): (&str, &'static str, RoleVariant),
    text: &str,
    add: impl FnOnce(&mut egui::Ui, egui::RichText) -> egui::Response,
) -> egui::Response {
    let mut label = None;
    // `demo::scoped` wraps the row before the button where it does not fit
    let response = demo::scoped(reg, ui, Role::Button, variant, kind, |ui| {
        // The label on one line, as the other two showcases set it: in a wrapping row egui
        // would wrap it to the room left (`TextWrapMode::Wrap`), where the row wraps before the
        // button instead (`demo::wrap_before`).
        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
        let text = demo::lined(ui, text, egui::TextStyle::Button);
        let r = add(ui, text.clone());
        label = Some(button_label(ui, &r, text));
        r
    });
    reg.tag(id, &response);
    if let Some(label) = label {
        reg.place(ui, &format!("{id}.label"), label);
    }
    response
}

/// [`demo::in_row`] for the item `key` of this page added through a scope of its own.
fn in_row<R>(
    ui: &mut egui::Ui,
    key: &str,
    add: impl FnOnce(&mut egui::Ui) -> egui::InnerResponse<R>,
) -> egui::InnerResponse<R> {
    demo::in_row(ui, egui::Id::unique(("basic wrap", key)), add)
}

/// Buttons (the toggle buttons and a dialog's default button their third row), check boxes,
/// radio buttons, the drop-down.
/// The Buttons group: two rows of two buttons and a third of three, each row wrapping onto a
/// further line where the column is too narrow for it (`horizontal_wrapped`), as the gpui
/// (`flex_wrap`) and iced (`Row::wrap`) pages' rows wrap.
fn buttons(reg: &mut Registry, atlas: &OldAtlas, ui: &mut egui::Ui) {
    let r = atlas.shown(ui.ctx());
    let normal = RoleVariant::Normal;
    // `button.body(NONE).min_size[0]`, which egui's `Button` never reads from the style: it
    // raises only its height, to `interact_size.y`, the button scope's, so the width is the
    // application's, per call (connector spec §5.3, `Button::min_size`); egui's own, none, where
    // the theme states none.
    let min = button_min_size(r);
    // The plain buttons: the widgets crate's push button, as the toggle pair beside them, so
    // the group is drawn alike (its outer shadow, which egui's own button cannot draw).
    let plain =
        |ui: &mut egui::Ui, text: egui::RichText| ui.add(ThemedButton::new(text).min_size(min));
    // The primary button: the widgets crate's button of the primary kind, in the theme's
    // `button.body(<state>; variant=Primary)`, `.label` and `.icon` of the state it is drawn in.
    let primary = |ui: &mut egui::Ui, text: egui::RichText| {
        ui.add(
            ThemedButton::new(text)
                .kind(ButtonKind::Primary)
                .min_size(min),
        )
    };

    heading(reg, ui, "basic.buttons.heading", "Buttons");
    ui.horizontal_wrapped(|ui| {
        let kind = ("basic.buttons.default", "button (enabled)", normal);
        text_button(reg, ui, kind, "Button", plain);
        let kind = ("basic.buttons.primary", "button (suggested action)", normal);
        text_button(reg, ui, kind, "Primary", primary);
    });
    ui.horizontal_wrapped(|ui| {
        let kind = (
            "basic.buttons.disabled",
            "button (disabled)",
            RoleVariant::Disabled,
        );
        text_button(reg, ui, kind, "Disabled", |ui, text| {
            ui.add(ThemedButton::new(text).enabled(false).min_size(min))
        });
        let kind = ("basic.buttons.tooltip", "tooltip button", normal);
        let owner = text_button(reg, ui, kind, "Tooltip", plain);
        let bubble = demo::surfaced(
            reg,
            ui,
            Surface::Tooltip,
            false,
            Some((Role::Tooltip, normal)),
            "tooltip",
            |_, chrome, reg| {
                let mut tip = egui::Tooltip::for_enabled(&owner);
                tip.popup = tip.popup.frame(chrome.frame);
                if let Some(modifier) = chrome.modifier {
                    tip.popup = tip.popup.style(modifier);
                }
                tip.show(|ui| {
                    let text = demo::scoped(reg, ui, Role::Tooltip, normal, "tooltip text", |ui| {
                        ui.label(demo::lined(ui, "A tooltip", egui::TextStyle::Body))
                    });
                    reg.tag("basic.buttons.tooltip.bubble.text", &text);
                })
                .map(|out| out.response)
            },
        );
        if let Some(bubble) = bubble {
            reg.tag("basic.buttons.tooltip.bubble", &bubble);
        }
    });
    // A toggle button: `Off` the widgets crate's button held off, `On` the same button held on,
    // drawn in the theme's `button.body(<state>|CHECKED)` and `.label` of the state it is drawn
    // in, and heard as a toggle (`Button::selected`).
    let on = toggle_on_at(r, native_theme::ButtonQuery::new(NtState::CHECKED));
    // A dialog's default button, the one Enter activates: where the theme gives it a look of its
    // own (a rule stating `button.body(DEFAULT).fill`), the widgets crate's default button, the
    // push button's parts asked with `DEFAULT` in the state it is drawn in; else, also where the
    // theme states that look in a form egui cannot draw (`native_theme_egui::Unmapped`), the
    // primary button, as the gpui showcase's (`demo::dialog_default_button`).
    let own_look = r.is_some_and(|r| matches!(native_theme_egui::default_button(r), Ok(Some(_))));
    let default_kind = if own_look {
        ButtonKind::Default
    } else {
        ButtonKind::Primary
    };
    let default = |ui: &mut egui::Ui, text: egui::RichText| {
        ui.add(ThemedButton::new(text).kind(default_kind).min_size(min))
    };
    ui.horizontal_wrapped(|ui| {
        let held = |on: bool| {
            move |ui: &mut egui::Ui, text: egui::RichText| {
                ui.add(ThemedButton::new(text).selected(on).min_size(min))
            }
        };
        let kind = ("basic.buttons.toggle_off", "toggle button (off)", normal);
        text_button(reg, ui, kind, "Off", held(false));
        let kind = ("basic.buttons.toggle_on", "toggle button (on)", normal);
        text_button(reg, ui, kind, "On", held(true));
        let kind = (
            "basic.buttons.dialog_default",
            "button (dialog default)",
            normal,
        );
        text_button(reg, ui, kind, "OK", default);
    });
    // Where the theme states no checked colour, what the toggle is drawn in instead.
    let unstated = [
        on.fill_note("button.body(CHECKED).fill"),
        on.text_note("button.label(CHECKED).color"),
    ];
    for (what, note) in unstated.into_iter().flatten() {
        reg.note_element("basic.buttons.toggle_on", what, &note);
    }
}

/// A toggle button while on, the Basic page's, the edit switch or the status bar's side-panel
/// toggle, at rest: the colours the installed 0.8.0 theme states for the checked state, each
/// `None` where it states none, and so egui's own selected button's, which the widgets crate's
/// button keeps there (`native_theme_egui_widgets::button::Button`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ToggleOn {
    pub(crate) fill: Option<egui::Color32>,
    pub(crate) text: Option<egui::Color32>,
}

impl ToggleOn {
    /// What an unstated checked fill is drawn in.
    pub(crate) const OWN_FILL: &'static str =
        "egui's own selected button fill (Button::selected: visuals.selection.bg_fill)";
    /// What an unstated checked text colour is drawn in.
    pub(crate) const OWN_TEXT: &'static str =
        "egui's own selected button text (Button::selected: visuals.selection.stroke)";

    /// The note naming what the fill is drawn in where the theme leaves it unstated at `home`,
    /// as `(what, text)`; `None` where it states it.
    pub(crate) fn fill_note(&self, home: &str) -> Option<(&'static str, String)> {
        self.fill.is_none().then(|| {
            (
                "fill while on",
                format!("not stated by the theme ({home}): {}", Self::OWN_FILL),
            )
        })
    }

    /// The note naming what the text is drawn in where the theme leaves its colour unstated at
    /// `home`, as `(what, text)`; `None` where it states it.
    pub(crate) fn text_note(&self, home: &str) -> Option<(&'static str, String)> {
        self.text.is_none().then(|| {
            (
                "text colour while on",
                format!("not stated by the theme ({home}): {}", Self::OWN_TEXT),
            )
        })
    }
}

/// A toggle button's colours while on, at rest, of the installed 0.8.0 theme `r`
/// (docs/platform-facts.md §2.3), each asked with `on`, a query with the checked flag alone:
/// the fill a rule states for `button.body(on)`, the text colour a rule states for
/// `button.label(on)`, as the widgets crate's button reads them at rest
/// (`native_theme_egui_widgets::button::Button`). Neither falls back to another state's: what
/// the theme leaves unstated, and both without an installed 0.8.0 theme, is egui's own way of
/// drawing a button that is on, its selected button (`Button::selected`: `visuals.selection`'s
/// fill and stroke), as the connector themes it (0.8.0 spec §10, rules 0 and 0a).
pub(crate) fn toggle_on_at(
    r: Option<&native_theme::ResolvedTheme>,
    on: native_theme::ButtonQuery,
) -> ToggleOn {
    ToggleOn {
        fill: r.and_then(|r| demo::drawn_state_fill(&r.button.body(on))),
        text: r.and_then(|r| native_theme_egui::state_text_color_of(&r.button.label(on))),
    }
}

/// The Checkboxes group.
fn checkboxes(reg: &mut Registry, atlas: &OldAtlas, ui: &mut egui::Ui) {
    // The page's ground the disabled box fades over: `colors.window.background` of the installed
    // 0.8.0 theme, egui's own panel fill where it states none or none is installed.
    let ground = atlas
        .shown(ui.ctx())
        .and_then(|r| r.colors.window.background)
        .map_or(ui.visuals().panel_fill, native_theme_egui::to_color32);
    let normal = RoleVariant::Normal;
    // Each control shows one state and is held in it: a click changes a copy made for the pass.
    // One per row, each in its own checkbox scope, whose `interact_size.y` is the indicator.
    // The disabled box is checked: the `SelectedDisabled` cell, the checked box with the
    // theme's disabled fill where it states one, faded as one by its `disabled_alpha`,
    // `checkbox.disabled_opacity` (docs/platform-facts.md §2.1.6).
    heading(reg, ui, "basic.checkboxes.heading", "Checkboxes");
    for (label, checked, variant, enabled, kind, id) in [
        (
            "Unchecked",
            false,
            normal,
            true,
            "checkbox (unchecked)",
            "basic.checkboxes.unchecked",
        ),
        (
            "Checked",
            true,
            RoleVariant::Selected,
            true,
            "checkbox (checked)",
            "basic.checkboxes.checked",
        ),
        (
            "Disabled",
            true,
            RoleVariant::SelectedDisabled,
            false,
            "checkbox (disabled)",
            "basic.checkboxes.disabled",
        ),
    ] {
        let mut value = checked;
        let mut parts = Vec::new();
        // The companion crate's check box (the 0.8.3 spec's E12): egui's, its mark the theme's
        // `marks.check` where stated, faded as one over the page while disabled (the rule its
        // switch and radio button follow too); it opens the checkbox scope itself.
        let response = demo::widget(reg, ui, Role::Checkbox, variant, kind, |ui| {
            let text = demo::lined(ui, label, egui::TextStyle::Body);
            let r = ui.add(
                CheckBox::new(&mut value, text.clone())
                    .enabled(enabled)
                    .backdrop(ground),
            );
            if Parts::of(&r).is_none() {
                parts = checkbox_parts(ui, &r, text, checked);
            }
            r
        });
        reg.tag(id, &response);
        place_parts(
            reg,
            ui,
            id,
            &response,
            &[
                ("indicator", "indicator"),
                ("mark", "mark"),
                ("label", "label"),
            ],
        );
        for (part, rect) in parts {
            reg.place(ui, &format!("{id}.{part}"), rect);
        }
    }
}

/// The Radio buttons group: the companion crate's radio button
/// (docs/archive/todo_egui-widgets-spec.md §4.8): egui's, in `RoleVariant::Selected` while selected as
/// on the Selection page, its dot `radio.dot(NONE).min_size[0]` across where the theme states
/// one. The two are one group (`RadioButton::group`), whose arrows choose under GNOME.
fn radios(reg: &mut Registry, state: &mut DemoState, ui: &mut egui::Ui) {
    let normal = RoleVariant::Normal;
    heading(reg, ui, "basic.radios.heading", "Radio buttons");
    for (i, (label, id)) in [
        ("Option A", "basic.radios.option_a"),
        ("Option B", "basic.radios.option_b"),
    ]
    .into_iter()
    .enumerate()
    {
        let selected = state.basic_radio == i;
        let variant = if selected {
            RoleVariant::Selected
        } else {
            normal
        };
        let r = demo::widget(reg, ui, Role::Radio, variant, "RadioButton", |ui| {
            let text = demo::lined(ui, label, egui::TextStyle::Body);
            let group = egui::Id::unique("basic.radios");
            ui.add(RadioButton::new(selected, text).group(group))
        });
        reg.tag(id, &r);
        let names = [
            ("indicator", "indicator"),
            ("dot", "dot"),
            ("label", "label"),
        ];
        place_parts(reg, ui, id, &r, &names);
        if r.clicked() {
            state.basic_radio = i;
        }
    }
}

/// What a switch drawn under the 0.8.0 theme `r` notes under *Not themeable*: the state glyphs
/// `switch.show_state_glyphs` asks for, which the companion crate's switch does not draw
/// (`Switch::glyphs_unmapped`).
pub(crate) fn note_switch(reg: &mut Registry, r: Option<&ResolvedTheme>) {
    if let Some(native_theme_egui::Note::Unmapped { path: home, .. }) =
        r.and_then(Switch::glyphs_unmapped)
    {
        reg.note_last(
            "state glyphs",
            &format!(
                "not mapped: the theme states {home} true, the track's on and off glyphs, \
                 which the switch does not draw: the model states no glyph, nor its size, colour \
                 or place on the track, and egui's own Checkbox draws none \
                 (native-theme-egui-widgets, switch::Switch::glyphs_unmapped)"
            ),
        );
    }
}

/// The Switches group: the companion crate's switch (docs/archive/todo_egui-widgets-spec.md §4.1),
/// `switch.*`'s track and thumb, which no egui widget draws, the label beside it on
/// `switch.label_side`'s side; `.enabled(false)` is the platform's disabled switch. Each is held
/// in its state, as the check boxes are. Where `switch.label_gap_stretches` is true a switch is
/// laid out `BASIC_WIDTH` wide, the label and the track at its ends, as the gpui and iced
/// showcases lay theirs; elsewhere it is no wider than its content.
fn switches(reg: &mut Registry, atlas: &OldAtlas, ui: &mut egui::Ui) {
    let theme = atlas.shown(ui.ctx());
    let stretches = theme.is_some_and(|r| r.switch.label_gap_stretches == Some(true));
    let normal = RoleVariant::Normal;
    heading(reg, ui, "basic.switches.heading", "Switches");
    for (label, on, enabled, kind, id) in [
        ("Off", false, true, "switch (off)", "basic.switches.off"),
        ("On", true, true, "switch (on)", "basic.switches.on"),
        (
            "Disabled",
            true,
            false,
            "switch (disabled)",
            "basic.switches.disabled",
        ),
    ] {
        let variant = if enabled {
            normal
        } else {
            RoleVariant::Disabled
        };
        let mut value = on;
        let r = demo::widget(reg, ui, Role::Switch, variant, kind, |ui| {
            let text = demo::lined(ui, label, egui::TextStyle::Body);
            let switch = Switch::new(&mut value).label(text).enabled(enabled);
            if stretches {
                let size = egui::vec2(BASIC_WIDTH, ui.spacing().interact_size.y);
                let layout = egui::Layout::top_down_justified(egui::Align::Min);
                ui.allocate_ui_with_layout(size, layout, |ui| ui.add(switch))
                    .inner
            } else {
                ui.add(switch)
            }
        });
        note_switch(reg, theme);
        reg.tag(id, &r);
        let names = [("track", "track"), ("thumb", "thumb"), ("label", "label")];
        place_parts(reg, ui, id, &r, &names);
    }
}

/// A text field of the Basic page, built inside its `Role::Input` scope (`ui` is the scope's), so
/// its frame is the style it paints in: the disabled field takes the disabled cell's fill.
/// `input.field(NONE).min_size[1]` is a per-instance `min_size`, which a `TextEdit` never reads
/// from the style: it is one row plus its margin tall, at least its `min_size` (connector spec
/// §5.4); the row is centred in the height the minimum adds, as the platform centres a field's
/// text. `frame` is [`field_frame`]'s, egui's own where it is `None`.
fn field<'a>(
    text: &'a mut String,
    id: egui::Id,
    r: Option<&native_theme::ResolvedTheme>,
    frame: Option<egui::Frame>,
) -> egui::TextEdit<'a> {
    egui::TextEdit::singleline(text)
        .desired_width(BASIC_WIDTH)
        .min_size(egui::vec2(BASIC_WIDTH, input_min_size(r).y))
        .align(egui::Align2::LEFT_CENTER)
        .id(id)
        .framed(frame)
}

/// `text` in rows as tall as a `TextEdit` of `ui` lays them, its font's row and the `Ui`'s
/// `extra_text_line_spacing` (`egui/src/widgets/text_edit/builder.rs`), whatever set that.
fn edit_rows(ui: &egui::Ui, text: &str) -> egui::RichText {
    let font = egui::FontSelection::Default.resolve(ui.style());
    let row = ui.fonts_mut(|f| f.row_height(&font));
    egui::RichText::new(text).line_height(Some(row + ui.spacing().extra_text_line_spacing))
}

/// The frame a `TextEdit` of `ui` draws in: `frame` where the page hands it one, else egui's own,
/// the `TextEditStyle` of the scope at rest (`egui/src/widgets/text_edit/builder.rs`, which
/// takes its `atom_layout.frame` where it is given none).
fn drawn_frame(ui: &egui::Ui, frame: Option<egui::Frame>) -> egui::Frame {
    frame.unwrap_or_else(|| {
        ui.ctx()
            .get_widget_style::<TextEditStyle>(&StyleArgs {
                classes: &Classes::default(),
                state: WidgetState::Inactive,
                stack: ui.stack(),
                style: ui.style(),
                ctx: ui.ctx(),
            })
            .atom_layout
            .frame
    })
}

/// Where a `TextEdit` of `ui` laid `text` out: at the start of its frame's content, on the
/// row's centre line for a single-line field, at its top for a multi-line one
/// (`egui/src/widgets/text_edit/builder.rs`), in the field's font, each row as tall as `text`
/// gives it, the rows the `TextEdit` lays ([`edit_rows`]): a single-line field's at the field's
/// line the `Role::Input` scope sets, a text area's at its own.
fn field_text(
    ui: &egui::Ui,
    field: &egui::Response,
    frame: &egui::Frame,
    text: egui::RichText,
    centred: bool,
) -> egui::Rect {
    let inner = inside(field.rect, frame.total_margin());
    let size = text_size(ui, text, egui::FontSelection::Default);
    let top = if centred {
        inner.center().y - 0.5 * size.y
    } else {
        inner.top()
    };
    egui::Rect::from_min_size(egui::pos2(inner.left(), top), size)
}

/// A single-line field of the Basic page in `variant` of the input role, the element `id`: its
/// text placed as `<id>.text`, `shown` the text it holds (or its hint). `add` builds the field
/// in the frame [`field_frame`] gives in the scope, `native_theme_egui::input_frame` of the installed 0.8.0
/// theme `r`.
fn text_field(
    reg: &mut Registry,
    ui: &mut egui::Ui,
    (id, kind, variant): (&str, &'static str, RoleVariant),
    r: Option<&native_theme::ResolvedTheme>,
    shown: &str,
    add: impl FnOnce(&mut egui::Ui, egui::Id, Option<egui::Frame>) -> egui::Response,
) -> egui::Response {
    let edit_id = ui.make_persistent_id(id);
    let mut text = None;
    let response = demo::scoped(reg, ui, Role::Input, variant, kind, |ui| {
        // the scope lays the field's text at the field's line (K253)
        let frame = field_frame(ui, edit_id, r, native_theme_egui::input_frame);
        let field = add(ui, edit_id, frame).accessible_name(kind);
        paint_field_edges(ui, &field, r, (Field::Input, frame.is_some()));
        let frame = drawn_frame(ui, frame);
        text = Some(field_text(ui, &field, &frame, edit_rows(ui, shown), true));
        field
    });
    reg.tag(id, &response);
    if let Some(text) = text {
        reg.place(ui, &format!("{id}.text"), text);
    }
    response
}

/// Text inputs (the focused one their fourth row), the text area, the slider.
/// The Text inputs group.
fn text_inputs(reg: &mut Registry, state: &mut DemoState, atlas: &OldAtlas, ui: &mut egui::Ui) {
    let r = atlas.shown(ui.ctx());
    let normal = RoleVariant::Normal;

    heading(reg, ui, "basic.text_inputs.heading", "Text inputs");
    let kind = ("basic.text_inputs.placeholder", "TextEdit (hint)", normal);
    text_field(reg, ui, kind, r, "Placeholder", |ui, id, frame| {
        let hint = edit_rows(ui, "Placeholder");
        ui.add(field(&mut state.basic_hint, id, r, frame).hint_text(hint))
    });
    let kind = ("basic.text_inputs.filled", "TextEdit (single line)", normal);
    let shown = state.basic_text.clone();
    text_field(reg, ui, kind, r, &shown, |ui, id, frame| {
        ui.add(field(&mut state.basic_text, id, r, frame))
    });
    let kind = (
        "basic.text_inputs.disabled",
        "TextEdit (disabled)",
        RoleVariant::Disabled,
    );
    let mut disabled = "Disabled".to_string();
    text_field(reg, ui, kind, r, "Disabled", |ui, id, frame| {
        ui.add_enabled(false, field(&mut disabled, id, r, frame))
    });
    // A text field holding the keyboard focus from the start, so its focus border shows.
    let kind = ("basic.text_inputs.focused", "TextEdit (focused)", normal);
    let shown = state.basic_focused.clone();
    let focused = text_field(reg, ui, kind, r, &shown, |ui, id, frame| {
        ui.add(field(&mut state.basic_focused, id, r, frame))
    });
    if !state.basic_focus_given {
        focused.request_focus();
        state.basic_focus_given = true;
    }
}

/// The Text area group: its frame `native_theme_egui::text_area_frame` of the installed 0.8.0 theme
/// ([`text_area_frame`]), egui's own where the theme states none egui can take, its lines at the
/// text area's own line (`native_theme_egui::text_area_line`, `text_area.text(NONE).line_height`
/// where stated, its size times `typography.line_height_multiplier` where not), its notes under
/// *Not themeable*.
fn text_area(reg: &mut Registry, state: &mut DemoState, atlas: &OldAtlas, ui: &mut egui::Ui) {
    let r = atlas.shown(ui.ctx());
    let normal = RoleVariant::Normal;
    heading(reg, ui, "basic.text_area.heading", "Text area");
    let id = ui.make_persistent_id("basic/area");
    let mut text = None;
    let mut notes = Vec::new();
    let kind = "TextEdit (multiline)";
    let area = demo::scoped(reg, ui, Role::Input, normal, kind, |ui| {
        // the scope lays a single-line field's text at the field's line; a text area's lines
        // are its own, the line Qt lays a `QPlainTextEdit`'s blocks at (K174)
        let line = r.and_then(|r| native_theme_egui::text_area_line(ui, r).err());
        let frame;
        (frame, notes) = text_area_frame(ui, id, r);
        notes.extend(line.map(|e| native_theme_egui::Note::unmapped(e.home())));
        let field = ui
            .add(
                egui::TextEdit::multiline(&mut state.basic_area)
                    .desired_width(BASIC_WIDE)
                    .desired_rows(AREA_ROWS)
                    .id(id)
                    .framed(frame),
            )
            .accessible_name(kind);
        paint_field_edges(ui, &field, r, (Field::TextArea, frame.is_some()));
        let frame = drawn_frame(ui, frame);
        text = Some(field_text(
            ui,
            &field,
            &frame,
            edit_rows(ui, AREA_TEXT),
            false,
        ));
        field
    });
    reg.notes_last("frame", &notes);
    reg.tag("basic.text_area.field", &area);
    if let Some(text) = text {
        reg.place(ui, "basic.text_area.field.text", text);
    }
}

/// The Slider group: the companion crate's slider (docs/archive/todo_egui-widgets-spec.md §4.2),
/// `slider.*`'s rail, trailing fill and a knob in `slider.thumb(NONE).fill`, which egui paints in
/// the rail's colour.
fn slider(reg: &mut Registry, state: &mut DemoState, ui: &mut egui::Ui) {
    let normal = RoleVariant::Normal;
    heading(reg, ui, "basic.slider.heading", "Slider");
    let kind = "Slider (horizontal)";
    let slider = demo::widget(reg, ui, Role::Slider, normal, kind, |ui| {
        ui.scope(|ui| {
            ui.spacing_mut().slider_width = BASIC_WIDTH;
            ui.add(Slider::new(&mut state.basic_slider, 0.0..=100.0))
                .accessible_name(kind)
        })
        .inner
    });
    reg.tag("basic.slider.control", &slider);
    let names = [("track", "track"), ("fill", "fill"), ("thumb", "thumb")];
    place_parts(reg, ui, "basic.slider.control", &slider, &names);
}

/// The Progress bar group: the companion crate's progress bar
/// (docs/archive/todo_egui-widgets-spec.md §4.9), egui's, rounded `progress_bar.track(NONE).corners`
/// and outlined as `progress_bar.track(NONE).stroke` states, which egui's `ProgressBar` does not draw.
fn progress_bar(reg: &mut Registry, ui: &mut egui::Ui) {
    let normal = RoleVariant::Normal;
    heading(reg, ui, "basic.progress_bar.heading", "Progress bar");
    let bar = demo::scoped(reg, ui, Role::ProgressBar, normal, "ProgressBar", |ui| {
        ui.add(ProgressBar::new(PROGRESS).desired_width(BASIC_WIDTH))
    });
    reg.tag("basic.progress_bar.bar", &bar);
    place_parts(reg, ui, "basic.progress_bar.bar", &bar, &[("fill", "fill")]);
}

/// `combo_box.field(NONE).min_size[0]` of the installed 0.8.0 theme `r`, the drop-down's least
/// width; `None` where it states none or none is installed.
fn combo_min_width(r: Option<&native_theme::ResolvedTheme>) -> Option<f32> {
    r.and_then(|r| {
        let [width, _] = r.combo_box.field(NtState::NONE).min_size;
        width
    })
}

/// The Drop-down group: the companion crate's drop-down (docs/archive/todo_egui-widgets-spec.md §4.6),
/// egui's own `ComboBox` in the combo-box scope, as tall as its text and padding make it, at
/// least `combo_box.field(NONE).min_size[1]`, where egui's square arrow box would make it taller;
/// its rows `combo_box::row`, the list's one current row with its line (kde-more.md K132).
fn drop_down(reg: &mut Registry, state: &mut DemoState, atlas: &OldAtlas, ui: &mut egui::Ui) {
    let r = atlas.shown(ui.ctx());
    let normal = RoleVariant::Normal;
    heading(reg, ui, "basic.drop_down.heading", "Drop-down");
    let current = FRUITS.get(state.basic_combo).copied().unwrap_or_default();
    // `BASIC_WIDTH`, and at least `combo_box.field(NONE).min_size[0]` of the installed 0.8.0
    // theme, which egui's `ComboBox` never reads from the style: the width is the application's,
    // per call, as the gpui page's select's refinement and the iced page's pick list take it;
    // egui's own least width, none, where the theme states none.
    let width = BASIC_WIDTH.max(combo_min_width(r).unwrap_or_default());
    let list_role = demo::combo_list_role(ui);
    let combo = demo::scoped_popup(
        reg,
        ui,
        (Role::ComboBox, list_role),
        normal,
        "ComboBox",
        |ui, modifier, row, reg| {
            let mut combo = ComboBox::from_id_salt("basic/combo")
                .selected_text(demo::lined(ui, current, egui::TextStyle::Button))
                .width(width);
            if let Some(modifier) = modifier {
                combo = combo.popup_style(modifier);
            }
            combo
                .show_ui(ui, |ui| {
                    for (i, fruit) in FRUITS.into_iter().enumerate() {
                        row.add(reg, ui, "ComboBox row", |ui| {
                            let chosen = state.basic_combo == i;
                            let mut picked = combo_box::row(ui, chosen, fruit);
                            if picked.clicked() && !chosen {
                                state.basic_combo = i;
                                picked.mark_changed();
                            }
                            picked
                        });
                    }
                })
                .response
                .accessible_name("ComboBox")
        },
    );
    reg.tag("basic.drop_down.trigger", &combo);
    let names = [("text", "text"), ("arrow", "arrow")];
    place_parts(reg, ui, "basic.drop_down.trigger", &combo, &names);
}

/// The switches, the number input, the spinner, the segmented control, a card.
/// The Number input group.
fn number_input(reg: &mut Registry, state: &mut DemoState, ui: &mut egui::Ui) {
    // the companion crate's spin box (egui's own number widget, `DragValue`, has no arrows),
    // `BASIC_WIDTH` wide, stepping by 1
    heading(reg, ui, "basic.number_input.heading", "Number input");
    let number = demo::widget(
        reg,
        ui,
        Role::Input,
        RoleVariant::Normal,
        "spin box",
        |ui| {
            ui.add(
                SpinBox::new(&mut state.basic_number, NUMBER_RANGE)
                    .step(NUMBER_STEP)
                    .width(BASIC_WIDTH),
            )
            .accessible_name("spin box")
        },
    );
    reg.tag("basic.number_input.field", &number);
    place_parts(
        reg,
        ui,
        "basic.number_input.field",
        &number,
        &[("text", "text")],
    );
}

/// The Segmented control group: the companion crate's segmented control
/// (docs/archive/todo_egui-widgets-spec.md §4.4): one control of joined buttons in one
/// `Role::SegmentedControl` scope, whose cell carries the segment height, padding and colours;
/// one outline in `border`, `separator_width` dividers between the segments, or, where the theme
/// states `segment_gap`, each segment a box of its own and no divider; a radio group. Its
/// segments stay on one row at their own widths, as the platforms' segmented controls do; the
/// page's column count gives the control a column it overruns by at most the section gap less
/// `layout.widget_gap` ([`column_count`], M9-166).
fn segmented(reg: &mut Registry, state: &mut DemoState, ui: &mut egui::Ui) {
    let normal = RoleVariant::Normal;
    heading(reg, ui, "basic.segmented.heading", "Segmented control");
    let control = demo::widget(
        reg,
        ui,
        Role::SegmentedControl,
        normal,
        "segmented control",
        |ui| {
            let segments = SEGMENTS.map(|s| demo::lined(ui, s, egui::TextStyle::Button));
            ui.add(SegmentedControl::new(&mut state.basic_segment, segments))
        },
    );
    // Its width for the next pass's column count ([`column_count`]): on one row its width does
    // not depend on the column, so a pass that learns a new width is run again with it.
    let width = control.rect.width();
    if (width - state.segmented_width).abs() > 0.01 {
        state.segmented_width = width;
        ui.ctx().request_discard("the segmented control's width");
        ui.ctx().request_repaint();
    }
    reg.tag("basic.segmented.control", &control);
    if let Some(parts) = Parts::of(&control) {
        for (part, id) in [
            ("segment_0", "basic.segmented.day"),
            ("divider_0", "basic.segmented.divider_1"),
            ("segment_1", "basic.segmented.week"),
            ("divider_1", "basic.segmented.divider_2"),
            ("segment_2", "basic.segmented.month"),
        ] {
            if let Some(rect) = parts.get(part) {
                reg.place(ui, id, rect);
            }
        }
    }
}

/// The Tabs group: a tab bar of two tabs, the first selected, on the installed 0.8.0 theme
/// (`demo::TabLook::of`), padded by `tab.bar(NONE).padding` where the theme states it, but a
/// `QTabBar`'s, which stands alone (`demo::TabBar::padding`).
fn tabs(reg: &mut Registry, state: &mut DemoState, atlas: &OldAtlas, ui: &mut egui::Ui) {
    heading(reg, ui, "basic.tabs.heading", "Tabs");
    let tabs: Vec<(usize, &'static str)> = TABS.into_iter().enumerate().collect();
    let padding = demo::tab_bar_padding(ui);
    let picked = demo::tab_bar(
        reg,
        ui,
        &demo::TabLook::of(atlas.shown(ui.ctx())),
        demo::TabBar {
            kind: "TabBar · Basic",
            tab_kind: "Tab · Basic",
            tabs: &tabs,
            current: state.basic_tab,
            padding,
            scroll: false,
            full_width: false,
            element: "basic.tabs.bar",
            tab_elements: &["basic.tabs.one", "basic.tabs.two"],
            alone: true,
            icons: None,
        },
        |_, _| {},
    );
    if let Some(tab) = picked {
        state.basic_tab = tab;
    }
}

/// The Spinner group: the companion crate's spinner (docs/archive/todo_egui-widgets-spec.md §4.3),
/// the icon set's busy icon, turned in `spinner.room`, where `spinner.kind` is an icon, its loading
/// indicator at `spinner.diameter`, or an arc at `spinner.stroke_width`, which egui's `Spinner`
/// hardcodes.
fn spinner(reg: &mut Registry, ui: &mut egui::Ui) {
    heading(reg, ui, "basic.spinner.heading", "Spinner");
    let spinner = demo::widget(
        reg,
        ui,
        Role::Spinner,
        RoleVariant::Normal,
        "Spinner",
        |ui| ui.add(Spinner::new()),
    );
    reg.tag("basic.spinner.indicator", &spinner);
}

/// One line of the Typography group in `role` (the base style's `Body`, `typography.body`, for
/// `None`), the element `id`.
fn typography_line(
    reg: &mut Registry,
    ui: &mut egui::Ui,
    role: Option<TextRole>,
    text: &str,
    id: &str,
) {
    let line = demo::base(reg, ui, "Label (typography)", |ui| match role {
        Some(role) => ui.label(demo::role_text(ui, role, text)),
        None => ui.label(demo::lined(ui, text, egui::TextStyle::Body)),
    });
    reg.tag(id, &line);
}

/// The Typography group.
fn typography(reg: &mut Registry, ui: &mut egui::Ui) {
    let normal = RoleVariant::Normal;

    // One line in each of the theme's text roles: the text-scale roles through
    // `demo::role_text`, the body in the base style's `Body` (`typography.body`), the link
    // in the link role, the monospace line in the base style's `Monospace`
    // (`typography.monospace`).
    heading(reg, ui, "basic.typography.heading", "Typography");
    typography_line(
        reg,
        ui,
        Some(TextRole::Caption),
        "Caption",
        "basic.typography.caption",
    );
    typography_line(reg, ui, None, "Body", "basic.typography.body");
    // The companion crate's link (docs/archive/todo_egui-widgets-spec.md §4.5): egui's `Link` in the
    // link scope, its text in `link.*`'s rest, hover, pressed and disabled colours and
    // underlined at rest where `link.label(NONE).decoration` says so, which egui's `Link` never
    // reads: it underlines only on hover or focus (`egui/src/widgets/hyperlink.rs:50-54`).
    let link = demo::widget(reg, ui, Role::Link, normal, "Link", |ui| {
        let link = links::link(ui, demo::lined(ui, "Link", egui::TextStyle::Body));
        ui.add(link)
    });
    reg.tag("basic.typography.link", &link);
    for (role, text, id) in [
        (
            TextRole::SectionHeading,
            "Section heading",
            "basic.typography.section_heading",
        ),
        (
            TextRole::DialogTitle,
            "Dialog title",
            "basic.typography.dialog_title",
        ),
    ] {
        typography_line(reg, ui, Some(role), text, id);
    }
    // One line box of the monospace style tall (`demo::lined`).
    let mono = demo::base(reg, ui, "Label (monospace)", |ui| {
        ui.label(demo::lined(ui, "Monospace", egui::TextStyle::Monospace).monospace())
    });
    reg.tag("basic.typography.monospace", &mono);
}

/// The Separator group.
fn separator(reg: &mut Registry, ui: &mut egui::Ui) {
    let normal = RoleVariant::Normal;
    heading(reg, ui, "basic.separator.heading", "Separator");
    ui.scope(|ui| {
        ui.set_max_width(BASIC_WIDE);
        let mut width = 0.0;
        let line = demo::scoped(
            reg,
            ui,
            Role::Separator,
            normal,
            "Separator (horizontal)",
            |ui| {
                width = ui.visuals().widgets.noninteractive.bg_stroke.width;
                // The line alone: the group's spacing is the room around it.
                ui.add(egui::Separator::default().horizontal().spacing(width))
            },
        );
        reg.name("basic.separator.line", &line);
        reg.place(
            ui,
            "basic.separator.line",
            crate::chrome::separator_line(&line, width),
        );
    });
}

/// The List group.
fn list_group(reg: &mut Registry, state: &mut DemoState, atlas: &OldAtlas, ui: &mut egui::Ui) {
    heading(reg, ui, "basic.list.heading", "List");
    list(reg, state, atlas, ui);
}

/// The Icons group's first row: five icon-only tool buttons, as the toolbar's
/// (`crate::chrome`'s toolbar): the chosen set's Copy, Paste, Delete, Edit and Save at
/// `toolbar.button_icon(NONE).size` of the installed 0.8.0 theme ([`demo::tool_icon_size`]; where it
/// states none, each button's label in place of its icon, which its Widget Info names), each icon
/// in the middle of that size's square whatever its own shape ([`demo::in_icon_square`]), in the
/// toolbar's scope, its items the scope's `item_spacing.x` apart (`toolbar.item_gap`, else the
/// connector's `layout.widget_gap`, else egui's own), each a toolbar button
/// ([`demo::toolbar_button`]: filled at rest where `toolbar.button(NONE).fill` is stated; at
/// least `toolbar.button(NONE).min_size` where stated, [`demo::tool_least_size`]), and
/// one showing its label alone the widgets crate's tool button, a push button, where the theme
/// draws such a button so ([`demo::text_tool_pushed`]), which Widget Info records as one
/// (`demo::Registry::pushed_tool_last`), Edit's colours while on the On toggle's
/// ([`toggle_on_at`]),
/// its icon loaded in `toolbar.button_icon(<state>).color` where stated, in the state of its
/// previous response ([`demo::tool_icon_color`]). Edit is an edit-mode switch
/// (`DemoState::basic_edit`), on at start: the widgets crate's tool button
/// (`native_theme_egui_widgets::button::Button`, `ButtonKind::Tool`), drawn in the theme's
/// `toolbar.button(<state>)` and `.button_label` of the state it is drawn in, with `CHECKED`
/// while on, each value the theme leaves unstated the toolbar scope's own, which its Widget Info
/// names while on ([`edit_look`]), its icon loaded white and tinted by the button in the icon
/// colour the theme states for the state, else its label's
/// (`Button::image_tint_follows_icon_color`). Save is disabled, the one that is never enabled, in the toolbar's
/// Disabled cell ([`demo::disabled_toolbar_button`]), its icon in the greys of its colours where
/// the theme states that mode for it ([`demo::disabled_tool_gray_image`]), else loaded in
/// `toolbar.button_icon(DISABLED).color` where a rule states it for the state
/// ([`demo::disabled_tool_icon_color`]); an OS icon theme's is drawn in the disabled colour the
/// theme states over its own ([`demo::disabled_tool_tint`], [`demo::role_image_in`]).
fn icon_buttons(
    reg: &mut Registry,
    state: &mut DemoState,
    atlas: &OldAtlas,
    ui: &mut egui::Ui,
    chosen: &(IconSet, Option<String>),
) {
    let r = atlas.shown(ui.ctx());
    let size = demo::tool_icon_size(r);
    let (set, icon_theme) = chosen;
    let image_at = |ui: &egui::Ui, role| {
        size.and_then(|size| demo::role_image(ui, role, *set, icon_theme.as_deref(), size))
    };
    let unsized_note = |reg: &mut Registry| {
        if size.is_none() {
            reg.note_last(
                "icon size",
                "not stated by the theme (toolbar.button_icon(NONE).size): the button's label \
                 in place of its icon",
            );
        }
    };
    demo::scoped_container(
        reg,
        ui,
        Role::Toolbar,
        RoleVariant::Normal,
        "icon buttons",
        |ui, bar, reg| {
            // A line as tall as its buttons, and the lines as far apart as the buttons, as the
            // gpui (`flex_wrap` under one gap) and iced (`Row::wrap`) rows lay theirs out: the
            // toolbar scope's `interact_size.y` is `toolbar.bar(NONE).min_size[1]`, a bar's, which this row
            // of tool buttons is not, and a wrapping row takes its first line's height from it
            // when it opens (`egui/src/ui.rs:2376-2379`).
            ui.spacing_mut().interact_size.y = 0.0;
            // Wrapping onto a further line where the column is too narrow for the five.
            ui.horizontal_wrapped(|ui| {
                let spacing = ui.spacing_mut();
                spacing.item_spacing.y = spacing.item_spacing.x;
                for (role, label, id) in [
                    (IconRole::ActionCopy, "Copy", "basic.icons.copy"),
                    (IconRole::ActionPaste, "Paste", "basic.icons.paste"),
                    (IconRole::ActionDelete, "Delete", "basic.icons.delete"),
                ] {
                    let key = egui::Id::unique(("basic state", id));
                    let was = demo::previous_state(ui, key);
                    let mut filled = false;
                    let tint = demo::tool_icon_color(r, was, false);
                    let image = demo::loaded_in(ui, tint, |ui| image_at(ui, role));
                    let drawn = image.is_some();
                    let pushed = !drawn && demo::text_tool_pushed(r);
                    let response = if pushed {
                        // its label alone, a push button, as Edit's is drawn
                        bar.add(reg, ui, "icon button", |ui| {
                            let r = ui.add(ThemedButton::new(label).kind(ButtonKind::Tool));
                            r.widget_info(|| {
                                egui::WidgetInfo::labeled(egui::Role::Button, true, label)
                            });
                            r
                        })
                    } else {
                        // wrapped in its row by the box it takes, its margin round its frame,
                        // as `in_tool_margin` lays it, and by the scope's where it states no
                        // margin
                        in_tool_margin(ui, |ui| {
                            in_row(ui, id, |ui| {
                                ui.scope(|ui| {
                                    // One line, as `text_button`'s label.
                                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
                                    filled = demo::toolbar_button(ui, r);
                                    bar.add(reg, ui, "icon button", |ui| {
                                        let button = match image.zip(size) {
                                            Some((image, size)) => {
                                                Button::new(demo::in_icon_square(image, size))
                                            }
                                            None => Button::new(label),
                                        };
                                        let r = ui.add(demo::tool_least_size(button, r));
                                        r.widget_info(|| {
                                            egui::WidgetInfo::labeled(
                                                egui::Role::Button,
                                                true,
                                                label,
                                            )
                                        });
                                        r
                                    })
                                })
                            })
                            .inner
                        })
                    };
                    demo::remember_state(ui, key, was, &response);
                    if pushed {
                        reg.pushed_tool_last(RoleVariant::Normal);
                    } else {
                        reg.tool_rest_last(filled);
                    }
                    unsized_note(reg);
                    reg.tag(id, &response);
                    if let Some(size) = size.filter(|_| drawn) {
                        crate::chrome::place_icon(reg, ui, id, &response, size);
                    }
                }
                // The edit-mode switch: the one toolbar button that is ever checked.
                let id = "basic.icons.edit";
                let on = state.basic_edit;
                let key = egui::Id::unique(("basic state", id));
                let was: (bool, bool) = demo::previous_state(ui, key);
                // The icon loaded white and tinted by the switch: in the colour the theme states
                // for the icon at the state it is drawn in, else the one it letters a label in
                // there (`Button::image_tint_follows_icon_color`). White in its bytes too, as an
                // icon whose own stylesheet colours it takes no tint where it is loaded
                // (`demo::role_image_in`), and the switch's tint multiplies.
                let image = size.and_then(|size| {
                    demo::role_image_in(
                        ui,
                        (IconRole::ActionEdit, *set),
                        icon_theme.as_deref(),
                        size,
                        egui::Color32::WHITE,
                    )
                });
                let drawn = image.is_some();
                let pushed = !drawn && demo::text_tool_pushed(r);
                let kind = if on {
                    "icon button, checked"
                } else {
                    "icon button"
                };
                // wrapped in its row by the box it takes, as the crate's tool button lays itself
                let response = bar.add(reg, ui, kind, |ui| {
                    let atoms = match image.zip(size) {
                        Some((image, size)) => demo::in_icon_square(image, size).into_atoms(),
                        None => "Edit".into_atoms(),
                    };
                    let r = ui.add(
                        ThemedButton::new(atoms)
                            .kind(ButtonKind::Tool)
                            .selected(on)
                            .image_tint_follows_icon_color(true),
                    );
                    r.widget_info(|| {
                        egui::WidgetInfo::selected(egui::Role::Button, true, on, "Edit")
                    });
                    r
                });
                demo::remember_state(ui, key, was, &response);
                if response.clicked() {
                    state.basic_edit = !on;
                }
                // Off, its frame hidden at rest, as a Ghost button's, where the theme fills a
                // toolbar button at rest in nothing.
                if pushed {
                    reg.pushed_tool_last(RoleVariant::Normal);
                } else if !on {
                    let filled = r
                        .and_then(|r| demo::drawn_fill(&r.toolbar.button(NtState::NONE)))
                        .is_some();
                    reg.tool_rest_last(filled);
                }
                unsized_note(reg);
                if on {
                    // drawn as a push button, the On toggle's checked colours and their homes
                    let unstated = if pushed {
                        let look =
                            toggle_on_at(r, native_theme::ButtonQuery::new(NtState::CHECKED));
                        [
                            look.fill_note("button.body(CHECKED).fill"),
                            look.text_note("button.label(CHECKED).color"),
                        ]
                    } else {
                        let look = edit_look(r);
                        [
                            look.fill_note("toolbar.button(CHECKED).fill"),
                            look.text_note(
                                "toolbar.button_label(CHECKED).color, else, over a stated fill, \
                                 button.label(CHECKED).color",
                            ),
                        ]
                    };
                    for (what, note) in unstated.into_iter().flatten() {
                        reg.note_last(what, &note);
                    }
                }
                reg.tag(id, &response);
                if let Some(size) = size.filter(|_| drawn) {
                    crate::chrome::place_icon(reg, ui, id, &response, size);
                }
                // Save, disabled: the one toolbar button that is never enabled, in the toolbar's
                // Disabled cell, its capsule `toolbar.button(DISABLED)`'s where stated
                // (`demo::disabled_toolbar_button`), added disabled (`Ui::add_enabled`),
                // which egui draws in its resting entry, faded by the cell's `disabled_alpha`.
                let id = "basic.icons.save";
                let (mut drawn, mut filled, mut pushed) = (false, false, false);
                // the margin inside the cell, whose style sets the row a button's margin counts in;
                // `demo::scoped` wraps the row before it by the box it takes
                let response = demo::scoped(
                    reg,
                    ui,
                    Role::Toolbar,
                    RoleVariant::Disabled,
                    "icon button, disabled",
                    |ui| {
                        // the cell sets the bar's row again, which the row's buttons are not
                        ui.spacing_mut().interact_size.y = 0.0;
                        let tint = r.and_then(demo::disabled_tool_icon_color);
                        // An OS icon theme's icon in the disabled colour the theme states, over
                        // a colour its own stylesheet sets (`demo::disabled_tool_tint`).
                        let os_tint = r
                            .and_then(demo::disabled_tool_tint)
                            .filter(|_| *set == IconSet::Freedesktop);
                        // In its greys where the theme draws a disabled icon so.
                        let save = (IconRole::ActionSave, *set);
                        let grey = r.zip(size).and_then(|(r, size)| {
                            demo::disabled_tool_gray_image(ui, r, save, icon_theme.as_deref(), size)
                        });
                        let image = match (os_tint, size) {
                            _ if grey.is_some() => grey,
                            (Some(colour), Some(size)) => demo::role_image_in(
                                ui,
                                (IconRole::ActionSave, *set),
                                icon_theme.as_deref(),
                                size,
                                colour,
                            ),
                            _ => demo::loaded_in(ui, tint, |ui| image_at(ui, IconRole::ActionSave)),
                        };
                        drawn = image.is_some();
                        pushed = !drawn && demo::text_tool_pushed(r);
                        if pushed {
                            // its label alone, a disabled push button, as Edit's is drawn
                            let r = ui.add(
                                ThemedButton::new("Save")
                                    .kind(ButtonKind::Tool)
                                    .enabled(false),
                            );
                            r.widget_info(|| {
                                egui::WidgetInfo::labeled(egui::Role::Button, false, "Save")
                            });
                            return r;
                        }
                        in_tool_margin(ui, |ui| {
                            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
                            filled = demo::disabled_toolbar_button(ui, r);
                            let button = match image.zip(size) {
                                Some((image, size)) => {
                                    Button::new(demo::in_icon_square(image, size))
                                }
                                None => Button::new("Save"),
                            };
                            let r = ui.add_enabled(false, demo::tool_least_size(button, r));
                            r.widget_info(|| {
                                egui::WidgetInfo::labeled(egui::Role::Button, false, "Save")
                            });
                            r
                        })
                    },
                );
                if pushed {
                    reg.pushed_tool_last(RoleVariant::Disabled);
                } else if filled {
                    reg.note_last(
                        "border",
                        "transparent, the border's width kept, as a Ghost button's; its fill \
                         toolbar.button(DISABLED).fill, which the theme states",
                    );
                } else {
                    reg.ghost_last();
                }
                unsized_note(reg);
                reg.tag(id, &response);
                if let Some(size) = size.filter(|_| drawn) {
                    crate::chrome::place_icon(reg, ui, id, &response, size);
                }
            })
            .response
        },
    );
}

/// The Basic page's edit-mode switch's colours while on, at rest, of the installed 0.8.0 theme
/// `r`, each asked with the checked flag alone and `None` where no rule states it, as the widgets
/// crate's tool button reads them at rest: the fill `toolbar.button(CHECKED).fill`, the
/// toolbar's checked fill, and the text colour `toolbar.button_label(CHECKED).color`, the
/// toolbar's checked label, where a rule states it, else, over a stated fill,
/// `button.label(CHECKED).color`, the checked button text (the table of homes'
/// `toolbar.button_checked_background` and `button.checked_text_color`), as iced's tool button
/// letters it
/// (`styles::toolbar_button_from`). Neither falls back to a state other than the checked one:
/// what the theme leaves unstated, and both without an installed 0.8.0 theme, is egui's own
/// selected button's, as the toggle's ([`toggle_on_at`], 0.8.0 spec §10, rules 0 and 0a).
pub(crate) fn edit_look(r: Option<&ResolvedTheme>) -> ToggleOn {
    let fill = r.and_then(|r| demo::drawn_state_fill(&r.toolbar.button(NtState::CHECKED)));
    ToggleOn {
        fill,
        text: r.and_then(|r| {
            let push = || native_theme_egui::state_text_color_of(&r.button.label(NtState::CHECKED));
            native_theme_egui::state_text_color_of(&r.toolbar.button_label(NtState::CHECKED))
                .or_else(|| fill.and_then(|_| push()))
        }),
    }
}

/// The Icons group's second row: the chosen set's open folder at the theme's three icon sizes,
/// `icons.sizes`' small, toolbar and large of the installed 0.8.0 theme `r`, never another set's;
/// a size the theme states none of is not drawn, and a line names it.
fn icons(
    reg: &mut Registry,
    r: Option<&native_theme::ResolvedTheme>,
    ui: &mut egui::Ui,
    chosen: &(IconSet, Option<String>),
) {
    use native_theme_egui::icons::IconContext;
    let (set, icon_theme) = chosen;
    let size = |context| r.and_then(|r| native_theme_egui::icon_size(r, context).ok());
    let sizes = [
        (size(IconContext::Small), "small", "basic.icons.small"),
        (size(IconContext::Toolbar), "toolbar", "basic.icons.toolbar"),
        (size(IconContext::Large), "large", "basic.icons.large"),
    ];
    let unstated: Vec<&str> = sizes
        .iter()
        .filter(|(size, _, _)| size.is_none())
        .map(|(_, name, _)| *name)
        .collect();
    ui.scope(|ui| {
        // One row, as tall as the largest icon, each icon centred on it: `ui.horizontal`
        // centres on the row's `interact_size.y` (`egui/src/ui.rs:2376-2379`).
        ui.spacing_mut().interact_size.y = sizes
            .iter()
            .filter_map(|(size, _, _)| *size)
            .fold(0.0, f32::max);
        // Wrapping onto a further line where the column is too narrow for the three.
        ui.horizontal_wrapped(|ui| {
            for (size, _, id) in sizes {
                let Some(size) = size else {
                    continue;
                };
                let Some(image) =
                    demo::role_image(ui, IconRole::FolderOpen, *set, icon_theme.as_deref(), size)
                else {
                    continue;
                };
                // Drawn in the base style it is recorded with: the row's own height above is
                // the row's alone, not the icon's.
                let icon = in_row(ui, id, |ui| {
                    ui.scope(|ui| {
                        *ui.style_mut() = ui.ctx().global_style().as_ref().clone();
                        demo::base(reg, ui, "Image · icon", |ui| ui.add(image))
                    })
                })
                .inner;
                reg.tag(id, &icon);
            }
        });
    });
    if !unstated.is_empty() {
        let names = unstated.join(", ");
        demo::base(reg, ui, "Label · no icon size", |ui| {
            ui.label(
                egui::RichText::new(format!(
                    "The theme states no icons.sizes {names}: those icons are not drawn"
                ))
                .small()
                .weak(),
            )
        });
    }
}

/// The Icons group: the icon buttons, then the icons at the theme's three sizes.
fn icons_group(
    reg: &mut Registry,
    state: &mut DemoState,
    atlas: &OldAtlas,
    ui: &mut egui::Ui,
    chosen: &(IconSet, Option<String>),
) {
    heading(reg, ui, "basic.icons.heading", "Icons");
    icon_buttons(reg, state, atlas, ui, chosen);
    icons(reg, atlas.shown(ui.ctx()), ui, chosen);
}

/// The Expander group.
fn expander(reg: &mut Registry, ui: &mut egui::Ui) {
    let normal = RoleVariant::Normal;
    // The companion crate's expander (docs/archive/todo_egui-widgets-spec.md §4.10): the arrow in
    // `expander.arrow(NONE).color` at `expander.arrow(NONE).size` on `expander.arrow_side`,
    // `arrow_gap` from the title, the body `content_indent` in, framed as `frame_enabled`
    // states; the header `expander.header(NONE).min_size[1]` tall (the expander scope's
    // `interact_size.y`) at a text scale of 1 or less, its title one line, and above 1 grown to
    // hold its scaled line box and padding, the one rule every stated row height takes (M9-150).
    heading(reg, ui, "basic.expander.heading", "Expander");
    ui.scope(|ui| {
        ui.set_max_width(BASIC_WIDE);
        for (title, body, open, kind, id) in [
            (
                "Details",
                "Expanded content",
                true,
                "Expander (expanded)",
                "basic.expander.details",
            ),
            (
                "More",
                "More content",
                false,
                "Expander (collapsed)",
                "basic.expander.more",
            ),
        ] {
            let mut shown = None;
            let header = demo::scoped(reg, ui, Role::Expander, normal, kind, |ui| {
                let out = Expander::new(demo::lined(ui, title, egui::TextStyle::Button))
                    .id_salt(("basic/expander", title))
                    .default_open(open)
                    .show(ui, |ui| {
                        ui.label(demo::lined(ui, body, egui::TextStyle::Body))
                    });
                shown = out.body_returned;
                out.header_response
            });
            reg.name(id, &header);
            // The expander: its frame where `frame_enabled` draws one, else its header and, while
            // open, its body's text, `content_indent` in.
            let frame = Parts::of(&header).and_then(|parts| parts.get("frame"));
            let whole = frame.unwrap_or_else(|| {
                shown
                    .as_ref()
                    .map_or(header.rect, |label| header.rect.union(label.rect))
            });
            reg.place(ui, id, whole);
            let names = [("header", "header"), ("arrow", "arrow"), ("title", "title")];
            place_parts(reg, ui, id, &header, &names);
            // The body's label, laid out in the expander's scope, recorded once it is drawn.
            if let Some(label) = shown {
                reg.place(ui, &format!("{id}.body"), label.rect);
                reg.record(
                    &label,
                    demo::info(
                        "expander body",
                        vec![demo::Seam::Role(Role::Expander, normal)],
                    ),
                    false,
                );
                reg.name(id, &label);
            }
        }
    });
}

/// The Table group.
fn table_group(reg: &mut Registry, ui: &mut egui::Ui) {
    heading(reg, ui, "basic.table.heading", "Table");
    table(reg, ui);
}

/// The Card group: the card surface's frame (`card.container(NONE)`),
/// `BASIC_WIDE` across its border.
fn card(reg: &mut Registry, atlas: &OldAtlas, ui: &mut egui::Ui) {
    let r = atlas.shown(ui.ctx());
    let normal = RoleVariant::Normal;
    heading(reg, ui, "basic.card.heading", "Card");
    // A side of `card.container(NONE)`'s padding the installed 0.8.0 theme leaves unstated is
    // `layout.container_margin`, inside its border (R11, D-card: KDE and macOS state no card
    // padding, the card pads by the container margin), where the surface's frame would keep
    // egui's own; the border is the stated stroke width, else the frame's own. Without an
    // installed 0.8.0 theme, or a container margin, the surface's frame as it is.
    let pad_unstated = |frame: &mut egui::Frame| {
        let Some((margin, card)) =
            r.and_then(|r| Some((r.layout.container_margin?, r.card.container(NtState::NONE))))
        else {
            return;
        };
        let width = native_theme_egui::stroke_width_of(&card).unwrap_or(frame.stroke.width);
        let unstated = native_theme_egui::padding_of(&card)
            .map(|stated| stated.is_none().then_some(margin + width));
        frame.inner_margin = to_margin(frame.inner_margin, unstated);
    };
    ui.scope(|ui| {
        ui.set_max_width(BASIC_WIDE);
        let card = demo::framed_with(
            reg,
            ui,
            (Surface::Card, pad_unstated),
            Some((Role::Card, normal)),
            "card",
            |ui, reg| {
                // The room inside the frame: `BASIC_WIDE` less its margins and border.
                ui.set_min_width(ui.available_width());
                let text = demo::scoped(reg, ui, Role::Card, normal, "card label", |ui| {
                    ui.label(demo::lined(ui, "Card content", egui::TextStyle::Body))
                });
                reg.tag("basic.card.text", &text);
            },
        );
        reg.tag("basic.card.frame", &card.response);
    });
}

/// The query of a row of a list of `variant`, the Basic list's `Plain` or the table's `Table`,
/// in `state`: a row of either is never an alternate one, as neither is striped.
pub(crate) fn list_query(variant: ListVariant, state: NtState) -> ListQuery {
    ListQuery::new(state).variant(ListKind {
        variant,
        alternate: false,
    })
}

/// `NONE`, `DISABLED` in a disabled `Ui`: the state a list's frame and bar are asked at.
fn view_state(ui: &egui::Ui) -> NtState {
    if ui.is_enabled() {
        NtState::NONE
    } else {
        NtState::DISABLED
    }
}

/// The frame a list of `variant` draws, of the installed 0.8.0 theme `r`:
/// `list.container(view)`'s fill, stroke and corners, each where the theme states it, else
/// egui's own, a frame with none (`Frame::NONE`), and all of them without an installed 0.8.0
/// theme; `list.container(view)`'s padding on each side the theme states it, the room between
/// the line and the rows (kde-breeze's blank pixel, kde.md D42: a framed view's rows start 2
/// in, kde-more.md K267), egui's own frame's none on a side it leaves unstated (a row pads its
/// text). With it, the radius of the inside of its line, its corners' radius less its stroke's
/// width (egui lays a frame's content inside its stroke), none where that is not a positive
/// length, the caller taking the padding off as `table::Table` does; a pill's inside is a pill,
/// the same largest radius (`native_theme_egui::radius_of`), which epaint clamps to each fill.
pub(crate) fn list_frame(
    r: Option<&ResolvedTheme>,
    variant: ListVariant,
    view: NtState,
) -> (egui::Frame, f32) {
    let mut frame = egui::Frame::NONE;
    let own = f32::from(frame.corner_radius.nw);
    let Some(r) = r else {
        return (frame, own);
    };
    let part = r.list.container(list_query(variant, view));
    if let Some(fill) = demo::drawn_fill(&part) {
        frame = frame.fill(fill);
    }
    let width = native_theme_egui::stroke_width_of(&part);
    if let (Some(width), Some(colour)) = (width, native_theme_egui::stroke_color_of(&part)) {
        frame = frame.stroke(egui::Stroke::new(width, colour));
    }
    let radius = native_theme_egui::radius_of(&part).unwrap_or(own);
    frame = frame.corner_radius(to_corner_radius(frame.corner_radius, radius));
    let padding = native_theme_egui::padding_of(&part);
    frame = frame.inner_margin(native_theme_egui::convert::to_margin(
        frame.inner_margin,
        padding,
    ));
    let pill = part.stated.contains(PartStated::CORNERS)
        && matches!(part.corners.radius, native_theme::CornerRadius::Pill);
    if pill {
        return (frame, radius);
    }
    (frame, (radius - frame.stroke.width).max(own))
}

/// `inner`, the radius of [`list_frame`]'s inside, on the corners `[nw, ne, sw, se]` marks,
/// square on the others: a fill where a row meets the frame keeps inside the frame's arcs.
pub(crate) fn inner_corners(inner: f32, [nw, ne, sw, se]: [bool; 4]) -> egui::CornerRadius {
    let radius = to_corner_radius(egui::CornerRadius::ZERO, inner);
    let at = |rounded: bool, r: u8| if rounded { r } else { 0 };
    egui::CornerRadius {
        nw: at(nw, radius.nw),
        ne: at(ne, radius.ne),
        sw: at(sw, radius.sw),
        se: at(se, radius.se),
    }
}

/// A list row's height, its text's inset and its line box, of the installed 0.8.0 theme `r`, of
/// a list of `variant`: the stated height, `list.row(NONE).min_size[1]`, grown above a text
/// scale of 1 to hold the row's line, its padding and `rule`, the width of a line drawn inside
/// it (`demo::grown`, as gpui's list rows grow); else as tall as its content, the platform's
/// "sizes to content" (docs/platform-facts.md §2.15): one line box of `font`, the font as drawn,
/// in `list.item_label(NONE)`, `demo::line_box`, and the row's padding above and below it, its
/// text the row's left padding in. A side the theme leaves unstated is `own`'s, what egui gives
/// a selectable row there, the scope's `button_padding` (`egui/src/widgets/button.rs:333-337`).
/// `own` is the top, right, bottom and left side. Without an installed 0.8.0 theme, egui's own
/// line, the font's row height, padded by `own`.
pub(crate) fn row_metrics(
    ui: &egui::Ui,
    r: Option<&ResolvedTheme>,
    variant: ListVariant,
    font: &egui::FontId,
    [own_top, _, own_bottom, own_left]: [f32; 4],
    rule: f32,
) -> (f32, f32, f32) {
    let (height, inset, line) = match r {
        None => {
            let line = ui.ctx().fonts_mut(|f| f.row_height(font));
            (line + own_top + own_bottom, own_left, line)
        }
        Some(r) => {
            let l = &r.list;
            let q = list_query(variant, NtState::NONE);
            let part = l.row(q);
            let label = l.item_label(q);
            let stated = part.min_size[1];
            let [top, _, bottom, left] = native_theme_egui::padding_of(&part);
            let padding_y = top.unwrap_or(own_top) + bottom.unwrap_or(own_bottom);
            let line = demo::line_box(r, &label, font.size);
            let height = match stated {
                Some(h) => {
                    let at_size = demo::line_box(r, &label, label.size_px);
                    demo::grown(r, h, at_size, padding_y, rule)
                }
                None => line + padding_y,
            };
            (height, left.unwrap_or(own_left), line)
        }
    };
    // On egui's layout grid (`emath::GUI_ROUNDING`), as `allocate_exact_size` lays each row out,
    // so `n` rows are `n` row heights tall.
    (egui::emath::GuiRounding::round_ui(height), inset, line)
}

/// egui's own selectable row in `ui`, the list's scope, as `Button::selectable` draws one: the
/// widget visuals of the row's interaction, `response`'s (`Widgets::style`; a painted row
/// without one, the table's, at rest), with `selection.bg_fill` and `selection.stroke` while
/// `selected` (egui-0.37.0 `src/style.rs`, `Style::interact_selectable`, as
/// `src/theme/default_style.rs` lays them on a selected button); its frame, the fill and
/// stroke, hidden at rest while not selected (`Button::frame_when_inactive(selected)`,
/// `src/widgets/button.rs`). Its fill, stroke (none where egui paints nothing of it) and text
/// colour.
fn own_row(
    ui: &egui::Ui,
    selected: bool,
    response: Option<&egui::Response>,
) -> (Option<egui::Color32>, egui::Stroke, egui::Color32) {
    let visuals = &ui.style().visuals;
    let widgets = &visuals.widgets;
    let at = response.map_or(&widgets.inactive, |response| widgets.style(response));
    let mut v = *at;
    if selected {
        v.weak_bg_fill = visuals.selection.bg_fill;
        v.fg_stroke = visuals.selection.stroke;
    }
    if !selected && std::ptr::eq(at, &widgets.inactive) {
        (None, egui::Stroke::NONE, v.text_color())
    } else {
        // a line egui paints nothing of (no width, or transparent) is no line
        let line = if v.bg_stroke.width > 0.0 && v.bg_stroke.color.a() > 0 {
            v.bg_stroke
        } else {
            egui::Stroke::NONE
        };
        (Some(v.weak_bg_fill), line, v.text_color())
    }
}

/// One property of a row in a state: `stated`, what a rule states for the state, where one
/// does; else egui's own row's value in the state (`own.1`) where it differs from egui's own
/// row at rest (`own.0`), and `rest`, the row's value at rest, where egui makes no change
/// (0.8.0 spec §10, rule 0).
fn in_state<T: PartialEq>(stated: Option<T>, rest: T, own: (T, T)) -> T {
    match stated {
        Some(value) => value,
        None if own.1 == own.0 => rest,
        None => own.1,
    }
}

/// What a list or table row draws, of the installed 0.8.0 theme: the row's own fill under its
/// highlight, `list.row(<state>).fill` where the theme states it (`None` for none, egui's own
/// selectable row filling nothing under its frame); its highlight's fill (`None` for none) and
/// stroke, its text colour, the highlight's margin, top, right, bottom and left, each where
/// stated, and its corners' radius where stated; and the properties egui's own selectable row
/// gives it, for its Widget Info.
pub(crate) struct RowLook {
    pub(crate) row: Option<egui::Color32>,
    pub(crate) fill: Option<egui::Color32>,
    pub(crate) stroke: egui::Stroke,
    pub(crate) text: egui::Color32,
    pub(crate) margin: [Option<f32>; 4],
    pub(crate) corners: Option<f32>,
    pub(crate) own: Vec<&'static str>,
    /// The flags the row's highlight is asked with.
    pub(crate) state: NtState,
}

/// What a row's *Not themeable* line names, where egui's own row gives it a property.
pub(crate) const OWN_ROW: &str = "highlight where unstated";

impl RowLook {
    /// The look of a row of a list of `variant` in `ui`, its `Role::List` scope, of the
    /// installed 0.8.0 theme `r` (0.8.0 spec §5, the list's `row` and `highlight`): in every state
    /// the row's fill `list.row(<state>).fill` where the theme states it, under the highlight; not
    /// selected and not under
    /// the pointer, no highlight, its text `list.item_label(<view>).color`, else egui's own;
    /// selected or under the pointer, `list.highlight(<state>)`'s fill and stroke and
    /// `list.item_label(<state>).color` where a rule states them for the state (0.8.0 spec §2,
    /// `from_state`; the state `SELECTED` while `selected`, `HOVER` too while `response` is
    /// hovered, a disabled one under the pointer where the theme states `list.interaction`
    /// `QtItemView` alone, `UNFOCUSED_VIEW` too while the window is not active, egui's
    /// `InputState::focused`, as every view of an inactive window lacks the keyboard focus, and
    /// on every row while the list lacks it, `focused` false, a selected one and a hovered one,
    /// as the table's (D38, kde-more.md K310),
    /// `DISABLED` too in a disabled `ui`),
    /// each one left unstated egui's own selectable row's ([`own_row`]) where egui changes it
    /// from its row at rest, else the row's at rest ([`in_state`]); the margin and corners of
    /// the highlight in that state. Without an installed 0.8.0 theme, egui's own row.
    pub(crate) fn of(
        ui: &egui::Ui,
        r: Option<&ResolvedTheme>,
        variant: ListVariant,
        (selected, focused): (bool, bool),
        response: Option<&egui::Response>,
    ) -> Self {
        let rest = own_row(ui, false, None);
        let own = own_row(ui, selected, response);
        let Some(r) = r else {
            return Self {
                row: None,
                fill: own.0,
                stroke: own.1,
                text: own.2,
                margin: [None; 4],
                corners: None,
                own: vec!["fill", "stroke", "text colour"],
                state: NtState::NONE,
            };
        };
        let l = &r.list;
        let view = if ui.ctx().input(|input| input.focused) {
            NtState::NONE
        } else {
            NtState::UNFOCUSED_VIEW
        };
        let view = view.union(view_state(ui));
        // a list without the focus draws its rows from the Inactive group, a hovered one too
        // (kde-more.md K310)
        let view = if focused {
            view
        } else {
            view.union(NtState::UNFOCUSED_VIEW)
        };
        let label = native_theme_egui::text_color_of(&l.item_label(list_query(variant, view)));
        // a disabled row lights up in Qt's item view, the one measured (kde-more.md K275 (1));
        // elsewhere not, as egui hovers no disabled widget
        let lights = l.interaction == Some(ListInteraction::QtItemView);
        let hovered = response.is_some_and(|response| {
            response.hovered() || lights && !response.enabled() && response.contains_pointer()
        });
        let mut state = view;
        if selected {
            state = state.union(NtState::SELECTED);
        }
        if hovered {
            state = state.union(NtState::HOVER);
        }
        let q = list_query(variant, state);
        let row = demo::drawn_fill(&l.row(q));
        let part = l.highlight(q);
        let margin = {
            let side = |bit: PartStated, v: f32| part.stated.contains(bit).then_some(v);
            let m = &part.margin;
            [
                side(PartStated::MARGIN_TOP, m.top),
                side(PartStated::MARGIN_RIGHT, m.right),
                side(PartStated::MARGIN_BOTTOM, m.bottom),
                side(PartStated::MARGIN_LEFT, m.left),
            ]
        };
        let corners = native_theme_egui::radius_of(&part);
        if !selected && !hovered {
            return Self {
                row,
                fill: None,
                stroke: egui::Stroke::NONE,
                text: label.unwrap_or(rest.2),
                margin,
                corners,
                own: if label.is_some() {
                    Vec::new()
                } else {
                    vec!["text colour"]
                },
                state,
            };
        }
        let fill = demo::drawn_state_fill(&part);
        let stroke = demo::state_pen(&part);
        let text = native_theme_egui::state_text_color_of(&l.item_label(q));
        let mut taken = Vec::new();
        for (name, unstated, changed) in [
            ("fill", fill.is_none(), rest.0 != own.0),
            ("stroke", stroke.is_none(), rest.1 != own.1),
            ("text colour", text.is_none(), rest.2 != own.2),
        ] {
            if unstated && changed {
                taken.push(name);
            }
        }
        Self {
            row,
            fill: in_state(fill.map(Some), None, (rest.0, own.0)),
            stroke: in_state(stroke, egui::Stroke::NONE, (rest.1, own.1)),
            text: in_state(text, label.unwrap_or(rest.2), (rest.2, own.2)),
            margin,
            corners,
            own: taken,
            state,
        }
    }

    /// `row`, a row's rectangle, inset by the highlight's margin on each side the theme
    /// states it, as wide and as tall as `row` on a side it leaves unstated, as egui's own
    /// selectable row fills its whole rectangle; no less than empty.
    pub(crate) fn highlight_box(&self, row: egui::Rect) -> egui::Rect {
        let [top, right, bottom, left] = self.margin;
        let mut inset = row;
        if let Some(top) = top {
            inset.min.y += top;
        }
        if let Some(right) = right {
            inset.max.x -= right;
        }
        if let Some(bottom) = bottom {
            inset.max.y -= bottom;
        }
        if let Some(left) = left {
            inset.min.x += left;
        }
        inset.max = inset.max.max(inset.min);
        inset
    }

    /// The *Not themeable* line naming what egui's own row gives this one; `None` where the
    /// theme states all of it.
    fn own_note(&self) -> Option<String> {
        (!self.own.is_empty()).then(|| {
            format!(
                "{}: egui's own selectable row's, Style::interact_selectable \
                 (egui-0.37.0 src/style.rs), where egui changes it from the row at rest",
                self.own.join(", ")
            )
        })
    }
}

/// The list: `LIST_ROWS` selectable rows in a `ScrollArea` `LIST_VISIBLE` rows tall, framed by
/// `list_frame`, in one `Role::List` scope (its selection colours and item font), of the
/// installed 0.8.0 theme. egui has no list widget, and the leaves egui never reads from the
/// style are per call (connector spec §5.4, T18(a)): each row is painted here, `row_metrics`
/// tall and inset, in its `RowLook` (0.8.0 spec §5, the list's `row` and `highlight`: the row's
/// fill where stated, then its highlight inset by its margin), a property the theme leaves unstated
/// egui's own selectable
/// row's, which the row's Widget Info names. Where the theme states `list.interaction`
/// `QtItemView` (kde-breeze), it runs Qt's item view: its current item (kde-more.md K271) is
/// kept whatever the selection: a press on a row makes it current, the list taking the focus
/// otherwise with none current makes the first row current, and the keys move it
/// ([`list_keys`]), choosing the row they move to. Where it states none, the list is
/// press-only, as egui-widgets' table: a left press on a row chooses it, no key acts on the
/// rows, a press gives no focus, no press starts a wait and none pairs with another, and each
/// row is one stop of egui's Tab.
fn list(reg: &mut Registry, state: &mut DemoState, atlas: &OldAtlas, ui: &mut egui::Ui) {
    let r = atlas.shown(ui.ctx());
    let qt = r.is_some_and(|r| r.list.interaction == Some(ListInteraction::QtItemView));
    let own_disabled_label = r.is_some_and(|r| {
        let label = |state| r.list.item_label(list_query(ListVariant::Plain, state));
        let own = native_theme_egui::text_color_of(&label(NtState::DISABLED));
        own.is_some() && own != native_theme_egui::text_color_of(&label(NtState::NONE))
    });
    let mut rows_drawn: Vec<egui::Response> = Vec::new();
    let mut second_clicked = false;
    let mut labels_drawn: Vec<egui::Rect> = Vec::new();
    let mut dead_row = None;
    let mut bar = None;
    // the keys act on the current item while a row holds the focus (kde-more.md K271), the row
    // a key chose selected and given egui's focus, egui's own move of the focus by an arrow
    // called off
    // any key the list receives while a row holds the focus, one that changes nothing too, but
    // the Tab or Shift+Tab that takes the focus out of it (Ctrl+Tab, which egui moves no focus
    // for, ends it, as K363 measured), ends the wait a press started, with no scroll at its end
    // (kde-more.md K362, K363), Escape too; egui tells a modifier as the set held changing,
    // so one that goes down is a set holding one the last did not, and a release, a modifier let
    // go while another stays held too, ends nothing (K444: a key's release ends no wait)
    let modifiers_id = egui::Id::unique("basic/list/modifiers");
    let before = ui.data(|d| d.get_temp::<egui::Modifiers>(modifiers_id));
    let now = ui.input(|i| i.modifiers);
    ui.data_mut(|d| d.insert_temp(modifiers_id, now));
    let mut held = before.unwrap_or_default();
    let key_down = qt
        && state.basic_list_focused
        && ui.input(|i| {
            i.events.iter().any(|event| match event {
                egui::Event::Key {
                    key,
                    pressed,
                    modifiers,
                    ..
                } => {
                    let out = *key == egui::Key::Tab
                        && (modifiers.is_none() || *modifiers == egui::Modifiers::SHIFT);
                    *pressed && !out
                }
                egui::Event::ModifiersChanged(now) => {
                    let added = !held.contains(*now);
                    held = *now;
                    added
                }
                _ => false,
            })
        });
    let keyed = if qt && state.basic_list_focused {
        let page = state.basic_list_page;
        list_keys(ui, &mut state.basic_list_current, page, LIST_DISABLED)
    } else {
        None
    };
    if let Some((row, toggled)) = keyed {
        let deselected = toggled && state.basic_list == Some(row);
        state.basic_list = (!deselected).then_some(row);
    }
    let chosen = keyed.map(|(row, _)| row);
    // the row a key chose in an earlier pass of this frame (K569, below)
    let frame = ui.ctx().cumulative_frame_nr();
    let keyed_id = egui::Id::unique("basic/list/keyed");
    if let Some(row) = chosen {
        ui.data_mut(|d| d.insert_temp(keyed_id, (row, frame)));
    }
    let asked = ui
        .data(|d| d.get_temp::<(usize, u64)>(keyed_id))
        .filter(|&(_, at)| at == frame && chosen.is_none())
        .map(|(row, _)| row);
    // the list is one stop of the Tab key, as KDE's (review S, question (b)): a Tab or a
    // Shift+Tab from a row goes on from the list's last enabled row or its first, as the last
    // pass laid them, past the other rows, each of which egui counts as a stop
    let stops_id = egui::Id::unique("basic/list/stops");
    if qt && state.basic_list_focused {
        let tab = ui.input(|i| {
            i.events.iter().find_map(|event| match event {
                egui::Event::Key {
                    key: egui::Key::Tab,
                    pressed: true,
                    modifiers,
                    ..
                } if modifiers.is_none() => Some(false),
                egui::Event::Key {
                    key: egui::Key::Tab,
                    pressed: true,
                    modifiers,
                    ..
                } if *modifiers == egui::Modifiers::SHIFT => Some(true),
                _ => None,
            })
        });
        let stops = ui.data(|d| d.get_temp::<(egui::Id, egui::Id)>(stops_id));
        if let (Some(back), Some((first, last))) = (tab, stops) {
            let (edge, way) = if back {
                (first, egui::FocusDirection::Previous)
            } else {
                (last, egui::FocusDirection::Next)
            };
            ui.memory_mut(|m| {
                m.request_focus(edge);
                m.move_focus(way);
            });
        }
    }
    // a press on a row scrolls nothing; the double-click interval and 100 ms after it
    // (`timings.row_reveal_wait_ms()`, counted from the press, each press on a row starting it
    // anew; K503) the list scrolls the least that shows the row current then whole, as KDE's
    // views do (kde-more.md K303, K348); none where the theme states no interval
    let seconds = |ms: u32| std::time::Duration::from_millis(ms.into()).as_secs_f64();
    let timings = r.map(|r| r.timings).unwrap_or_default();
    let reveal = timings.row_reveal_wait_ms().map(seconds).filter(|_| qt);
    let (now, went_down, press_time) = ui.input(|i| {
        let pointer = &i.pointer;
        (
            i.time,
            pointer.any_pressed(),
            pointer.press_start_time().unwrap_or(i.time),
        )
    });
    // every press of the pass paired with the one before by the theme's double-click interval
    // and distance (egui's own rule where it states them not: its delay, and its click distance
    // as a straight line), as the table's
    // (`views::Presses`)
    if qt {
        state.basic_list_presses.take(ui.ctx(), &timings);
    }
    // so does a scroll of the list that moves it (K362, K363: a wheel, the scroll bar's
    // handle dragged or its groove pressed, the application's scroll; not a press on the
    // handle that moves nothing), below; the focus leaving the list does not
    if key_down {
        state.basic_list_wait = None;
    }
    let waited = state.basic_list_wait.is_some_and(|end| now >= end);
    if waited {
        state.basic_list_wait = None;
    }
    let running = state.basic_list_wait.is_some();
    let wait_before = state.basic_list_wait;
    let window = ui.input(|i| i.focused);
    let ctrl = qt && ui.input(|i| i.modifiers.ctrl);
    let frame_response = demo::scoped_container(
        reg,
        ui,
        Role::List,
        RoleVariant::Normal,
        "List",
        |ui, rows, reg| {
            let font = egui::TextStyle::Body.resolve(ui.style());
            let padding = ui.spacing().button_padding;
            let (row_height, inset, line) = row_metrics(
                ui,
                r,
                ListVariant::Plain,
                &font,
                [padding.y, padding.x, padding.y, padding.x],
                0.0,
            );
            let (frame, line_radius) = list_frame(r, ListVariant::Plain, view_state(ui));
            // the rows inside the frame's padding too, rounded by the radius less it, as
            // `table::Table` rounds its corners
            let padded = frame.inner_margin;
            let inner_radius = (line_radius - f32::from(padded.top.max(padded.left))).max(0.0);
            let inner = (BASIC_WIDE - frame.total_margin().sum().x).max(0.0);
            let visible = row_height * LIST_VISIBLE as f32;
            frame
                .show(ui, |ui| {
                    ui.set_width(inner);
                    demo::no_unstated_edge_fade(ui, r);
                    let room = ui.max_rect();
                    // The frame's inside: the scroll area fills it, `visible` tall.
                    let edges = egui::Rect::from_min_size(room.min, egui::vec2(inner, visible));
                    // The bar is painted over the frame and not clipped to its arcs, so its track
                    // stops where its outer side meets them: the groove's, out to the frame's
                    // line, where it has a fill, else the handle's; epaint clamps the frame's
                    // radius to half its sides.
                    let arc = inner_radius.min(0.5 * edges.width().min(edges.height()));
                    let clear = r
                        .and_then(|r| demo::drawn_fill(&vertical_track(r, view_state(ui))))
                        .is_some_and(|fill| fill == egui::Color32::TRANSPARENT);
                    let scroll = ui.spacing().scroll;
                    let off = if clear || scroll.floating {
                        scroll.bar_outer_margin
                    } else {
                        0.0
                    };
                    let end = arc_inset(arc, off);
                    let track =
                        egui::Rect::from_x_y_ranges(edges.x_range(), edges.y_range().shrink(end));
                    // nested in the page's, which a row scrolled to brings the list into view of;
                    // the list has the focus where one of its rows has it
                    let area = demo::nested_scroll(ui, |ui| {
                        let area = egui::ScrollArea::vertical()
                            .id_salt("basic/list")
                            .auto_shrink([false, false])
                            .min_scrolled_height(visible)
                            .max_height(visible)
                            .scroll_bar_rect(track);
                        ui.native_scroll(area, state.basic_list_focused, |ui| {
                            ui.spacing_mut().item_spacing.y = 0.0;
                            for i in 0..LIST_ROWS {
                                let text = format!("Item {}", i.saturating_add(1));
                                // a disabled row is drawn in the `DISABLED` look, never selected
                                // (kde-more.md K275 (1))
                                let dead = i == LIST_DISABLED;
                                let selected = state.basic_list == Some(i) && !dead;
                                let focused = state.basic_list_focused;
                                let lit = demo::rows_focused(ui, focused);
                                // ringed while the list holds the focus in an active window
                                let current =
                                    qt && focused && window && state.basic_list_current == Some(i);
                                let mut note = None;
                                let row = rows.add(reg, ui, "List row", |ui| {
                                    // the disabled row dimmed once: by its label's own disabled
                                    // colour, else, where that is the resting one (adwaita), by
                                    // egui's fade of a disabled `Ui`, `colors.disabled_opacity`
                                    // (platform-facts.md §2.1.6)
                                    let fade = ui.visuals().disabled_alpha;
                                    if own_disabled_label {
                                        ui.visuals_mut().disabled_alpha = 1.0;
                                    }
                                    let shown = ui.add_enabled_ui(!dead, |ui| {
                                        ui.visuals_mut().disabled_alpha = fade;
                                        list_row(
                                            ui,
                                            r,
                                            (edges, inner_radius),
                                            &text,
                                            (selected, lit, current),
                                            (row_height, inset, line),
                                            &font,
                                        )
                                    });
                                    ui.visuals_mut().disabled_alpha = fade;
                                    let (row, label, own) = shown.inner;
                                    labels_drawn.push(label);
                                    note = own;
                                    row
                                });
                                if dead {
                                    dead_row = Some(row.rect);
                                }
                                if let Some(note) = note {
                                    reg.note_last(OWN_ROW, &note);
                                }
                                // a press on a row gives the list the focus, as the table's does,
                                // and makes it current; a right or a middle one as a left one
                                // (kde-more.md K293: a right press in a list; K300: both in a
                                // table; K564: the list's middle press); a Ctrl+right or
                                // a Ctrl+middle click on the selected row deselects it as a
                                // Ctrl+click (not measured)
                                let clicked = row.clicked()
                                    || qt && (row.secondary_clicked() || row.middle_clicked());
                                // press-only: a left press chooses the row, the others nothing
                                // (egui-widgets' `table::Look::chosen_by_press`)
                                let left = ui.input(|i| {
                                    i.pointer.button_pressed(egui::PointerButton::Primary)
                                });
                                if !qt
                                    && went_down
                                    && left
                                    && (row.is_pointer_button_down_on() || clicked)
                                {
                                    state.basic_list = Some(i);
                                    state.basic_list_current = Some(i);
                                }
                                // a press and its release in one pass (a tap, a slow frame)
                                // leave no button held on the row, egui telling a click of it
                                if qt && (row.is_pointer_button_down_on() || (went_down && clicked))
                                {
                                    // a double click's second press: of the same button on
                                    // the same row, less than the interval after the first
                                    // and within the distance of it on each axis (K500, K502,
                                    // K505, K541, K542; K549 to K553)
                                    if went_down {
                                        state.basic_list_presses.on(i);
                                        let button = state.basic_list_presses.double_on(i);
                                        let left = button == Some(egui::PointerButton::Primary);
                                        state.basic_list_second = button.is_some();
                                        // the wait ends interval + 100 ms after the press
                                        // (K503); a left double click's second press ends it
                                        // with no scroll (K465, K501), a right or a middle
                                        // one's leaves the first's running (K552)
                                        if button.is_none() || left {
                                            state.basic_list_wait = reveal
                                                .filter(|_| !left)
                                                .map(|wait| press_time + wait);
                                        }
                                    }
                                    // the second press, of any button, leaves the current row
                                    // where it is, where a key moved it since the first too
                                    // (K504; probe Q13)
                                    if !state.basic_list_second {
                                        state.basic_list_current = Some(i);
                                    }
                                }
                                if waited && state.basic_list_current == Some(i) {
                                    show_whole(ui, row.rect, ui.style().scroll_animation);
                                }
                                // asked only where the row has it not: egui's `request_focus`
                                // puts back the default event filter, which would drop the one
                                // that keeps the focus at Escape (K381)
                                // the pointer's press and click of a double click's second
                                // leave the focus on the current row
                                let by_pointer = row.clicked_by(egui::PointerButton::Primary)
                                    || row.secondary_clicked()
                                    || row.middle_clicked();
                                let pressed = row.is_pointer_button_down_on();
                                let second =
                                    qt && state.basic_list_second && (pressed || by_pointer);
                                if qt && (pressed || clicked) && !row.has_focus() && !second {
                                    row.request_focus();
                                }
                                second_clicked |= second && by_pointer;
                                // a key's choice is given the focus and brought into view in the
                                // key's own frame, as KDE's view paints it in the first frame
                                // after the key (kde-more.md K569): scrolled at once, and the
                                // pass laid again while it lays the row out of view, the area
                                // taking the scroll after it lays its rows (egui 0.38.0
                                // `src/containers/scroll_area.rs`, `ScrollArea::begin`)
                                let mut unmade =
                                    asked == Some(i) && whole_delta(ui, row.rect).is_some();
                                if chosen == Some(i) && !row.has_focus() {
                                    row.request_focus();
                                    let at_once = egui::style::ScrollAnimation::none();
                                    unmade |= show_whole(ui, row.rect, at_once);
                                }
                                if unmade {
                                    ui.ctx()
                                        .request_discard("the Basic list's key scrolls to a row");
                                }
                                // a click chooses the row; a Ctrl+click on the selected row
                                // takes the selection away, the row kept current, as a
                                // `QListWidget`'s (kde-more.md K271); a double click's second
                                // of any button changes nothing more, a Ctrl double click
                                // deselecting once (K447; probe Q13), the second press timed as
                                // above
                                if qt && clicked && !second && chosen != Some(i) {
                                    state.basic_list = if ctrl && state.basic_list == Some(i) {
                                        None
                                    } else {
                                        Some(i)
                                    };
                                }
                                rows_drawn.push(row);
                            }
                        })
                    });
                    // egui takes the focus from the current row at the click of a double
                    // click's second press on another (`SurrenderFocusOn::Clicks`), where KDE's
                    // view keeps it and the current item (K560)
                    if second_clicked
                        && let Some(row) = state.basic_list_current.and_then(|i| rows_drawn.get(i))
                        && !row.has_focus()
                    {
                        row.request_focus();
                    }
                    // a press on the bar or on the disabled row gives the list the focus and
                    // leaves the current item and the selection as they were (kde-more.md K273
                    // (2), K274 (6), K276 (3), (4)): the focus on its row that has it, else the
                    // selected one, else the current one, else the first that is not disabled
                    let held = rows_drawn.iter().find(|row| row.has_focus());
                    let at_rest = state.basic_list.or(state.basic_list_current);
                    let at_rest = at_rest
                        .and_then(|i| rows_drawn.get(i))
                        .filter(|r| r.enabled());
                    let first = || rows_drawn.iter().find(|row| row.enabled());
                    let any_pressed = ui.input(|i| i.pointer.any_pressed());
                    if let Some(row) = held.or(at_rest).or_else(first).filter(|_| qt) {
                        native_theme_egui::scroll_bar_focuses_view(ui, area.id, row.id);
                        let dead_pressed = any_pressed
                            && dead_row.is_some_and(|dead| {
                                ui.rect_contains_pointer(dead.intersect(area.inner_rect))
                            });
                        let key = area.id.with("disabled row");
                        native_theme_egui::press_focuses_view(ui, key, row.id, dead_pressed);
                    }
                    let held = rows_drawn.iter().find(|row| row.has_focus());
                    let focused = held.is_some() && window;
                    let mut enabled = rows_drawn.iter().filter(|row| row.enabled());
                    if let (Some(first), Some(last)) = (enabled.next(), enabled.next_back()) {
                        let stops = (first.id, last.id);
                        ui.data_mut(|d| d.insert_temp(stops_id, stops));
                    }
                    // Escape leaves the list the focus, the current item and the selection, as
                    // KDE's list in a window (K381), where egui would take the focus away; the
                    // key is not consumed, so a dialog around the list would close (K445)
                    if let Some(row) = held.filter(|_| qt) {
                        let escape = egui::EventFilter {
                            escape: true,
                            ..Default::default()
                        };
                        ui.memory_mut(|m| m.set_focus_lock_filter(row.id, escape));
                    }
                    // the list taking the focus otherwise than by a press (a Tab or Shift+Tab
                    // into it, the window activated) with no current item makes the first row
                    // that is not disabled current, unselected (kde-more.md K271, K275 (2)); a
                    // press, which gives the focus in the pass after it, leaves the current item
                    // to the row pressed, and none where it was elsewhere; a key's focus goes on
                    // to the current row, where the keys act (kde-more.md K271)
                    let pressed = any_pressed && ui.rect_contains_pointer(edges);
                    let pressed_before = std::mem::replace(&mut state.basic_list_pressed, pressed);
                    if qt && focused && !state.basic_list_focused && !pressed && !pressed_before {
                        let first = (0..LIST_ROWS).find(|&row| row != LIST_DISABLED);
                        if state.basic_list_current.is_none() {
                            state.basic_list_current = first;
                        }
                        let by_key = held
                            .is_some_and(|row| native_theme_egui::focus_by_key(ui.ctx(), row.id));
                        if by_key
                            && let Some(row) =
                                state.basic_list_current.and_then(|i| rows_drawn.get(i))
                            && row.enabled()
                            && !row.has_focus()
                        {
                            row.request_focus();
                            row.scroll_to_me(None);
                        }
                    }
                    if std::mem::replace(&mut state.basic_list_focused, focused) != focused {
                        ui.ctx().request_repaint();
                    }
                    // one page: the rows the view's height holds whole less one (kde-more.md
                    // K275 (3)), from a view scrolled part of a row too (K472: 5 of 6.5, as
                    // at a whole-row scroll), a row's stride its height and the gap under it;
                    // with one row, the rows drawn
                    let whole = match (rows_drawn.first(), rows_drawn.get(1)) {
                        (Some(a), Some(b)) if b.rect.top() > a.rect.top() => {
                            let stride = b.rect.top() - a.rect.top();
                            let gap = stride - a.rect.height();
                            let height = area.inner_rect.height() + gap + laid_off(ui);
                            (height / stride).floor() as usize
                        }
                        _ => rows_drawn.len(),
                    };
                    state.basic_list_page = whole.saturating_sub(1);
                    // a move a pixel can show: egui works a pressed handle's offset out again
                    // from the pointer, which seldom keeps its last bits where nothing moves
                    // (egui-0.38.0 `src/containers/scroll_area.rs`, `Prepared::end`); moves
                    // under that a pass add up from the place the last one it showed left, or
                    // from the press
                    let offset = area.state.clamped_offset().y;
                    let before = state.basic_list_offset.replace(offset);
                    let from = state.basic_list_moved_from.or(before);
                    let pixel = 0.5 / ui.pixels_per_point();
                    let moved = from.is_some_and(|from| (from - offset).abs() >= pixel);
                    // not a scroll still moving at the press, egui's smoothing of a wheel's
                    // notch or an animated scroll, until the list stands still or the user
                    // scrolls it again (review S, question (a))
                    let started =
                        state.basic_list_wait.is_some() && state.basic_list_wait != wait_before;
                    let (user, smoothing) = ui.input(|i| {
                        let wheel = i
                            .events
                            .iter()
                            .any(|event| matches!(event, egui::Event::MouseWheel { .. }));
                        let dragged = i.pointer.any_down() && i.pointer.delta() != egui::Vec2::ZERO;
                        (
                            wheel || dragged || i.pointer.any_pressed(),
                            i.is_scrolling(),
                        )
                    });
                    state.basic_list_coasting =
                        (moved || smoothing) && (started || state.basic_list_coasting && !user);
                    if running && moved && !started && !state.basic_list_coasting {
                        state.basic_list_wait = None;
                    }
                    if moved || started || from.is_none() {
                        state.basic_list_moved_from = Some(offset);
                    }
                    bar = scroll_bar(ui, r, &area, room, track.y_range());
                })
                .response
        },
    );
    if let Some(end) = state.basic_list_wait {
        ui.ctx()
            .request_repaint_after_secs((end - now).max(0.0) as f32);
    }
    if let Some((groove, thumb)) = bar {
        reg.place(ui, "basic.list.scrollbar", groove);
        reg.place(ui, "basic.list.scrollbar.thumb", thumb);
    }
    reg.tag("basic.list.frame", &frame_response);
    for (i, (row, label)) in rows_drawn
        .iter()
        .zip(&labels_drawn)
        .take(LIST_VISIBLE)
        .enumerate()
    {
        let id = format!("basic.list.row_{}", i.saturating_add(1));
        reg.place(ui, &id, row.rect);
        reg.place(ui, &format!("{id}.text"), *label);
    }
}

/// Scrolls the scroll area whose content `ui` is the least that shows `rect` whole, its edge at
/// the view's, as KDE's view stands (kde-more.md K298), and nothing where it is whole in view; a
/// row taller than the view with its top at the view's top, from above and from below (K540):
/// `Response::scroll_to_me` would keep the area's own `item_spacing` between them
/// (`egui-0.38.0/src/containers/scroll_area.rs`, `Prepared::end`), the scroll bar role's, which
/// the rows' own spacing does not change. By `animation`; whether it scrolled.
fn show_whole(ui: &egui::Ui, rect: egui::Rect, animation: egui::style::ScrollAnimation) -> bool {
    let Some(delta) = whole_delta(ui, rect) else {
        return false;
    };
    let down = egui::Vec2 {
        y: delta,
        ..egui::Vec2::ZERO
    };
    ui.scroll_with_delta_animation(down, animation);
    true
}

/// The scroll down that shows `rect` whole in the view of `ui` as [`show_whole`] makes it; none
/// where it is shown so.
fn whole_delta(ui: &egui::Ui, rect: egui::Rect) -> Option<f32> {
    let view = ui.clip_rect();
    let half = 0.5 / ui.pixels_per_point();
    if rect.height() > view.height() {
        ((rect.top() - view.top()).abs() >= half).then(|| view.top() - rect.top())
    } else if rect.top() < view.top() && rect.bottom() < view.bottom() {
        Some(view.top() - rect.top())
    } else if rect.bottom() > view.bottom() && rect.top() > view.top() {
        Some(view.bottom() - rect.bottom())
    } else {
        None
    }
}

/// The nearest row to `target` that is not the disabled row `dead`, from `target` back toward
/// `from`, `from` left out; none where there is none.
fn short_of(target: usize, from: usize, dead: usize) -> Option<usize> {
    let enabled = |row: &usize| *row != dead;
    if target > from {
        (from.saturating_add(1)..=target).rev().find(enabled)
    } else {
        (target..from).find(enabled)
    }
}

/// The keys of a list on its current item `current` (kde-more.md K271, a `QListWidget`'s), each
/// taken from egui's input so no row acts on it too, an arrow's move of egui's focus called
/// off: Down and Up to the next row below and above that is not disabled (kde-more.md K274 (6),
/// K275 (2)); PageDown and PageUp `page` rows further, the rows wholly in view less one (K275
/// (3)), Home and End to the first and the last row, each where that row is disabled to the
/// nearest one short of it that is not (KDE's list does nothing there, a defect not copied: the
/// connector README's Limits); Space keeps it, on a disabled row choosing nothing (K275 (5)),
/// each choosing the row it leaves current; with Ctrl each key reaches the row it reaches
/// without and turns that row's selection over, as a row-selecting table does (the design
/// ruling's T6): Ctrl+Space on the current row (kde-more.md K273 (4)), Ctrl+Down and Ctrl+Up
/// onto another row, which they select (K277), and Ctrl with PageDown, PageUp, Home or End onto
/// another row, as without Ctrl (K290); at an edge a key changes nothing, and
/// Left and Right with a current item change nothing, egui's focus staying (kde-more.md K282). With
/// no current item every moving key makes the first row that is not disabled current and chooses
/// it (K277), Left and Right too, with Ctrl (K293) and without, and Ctrl+PageUp and Ctrl+PageDown
/// as the plain ones (kde-more.md K349: the second row where the first is disabled), and Space
/// and Ctrl+Space do nothing. The keys act in the order they were pressed; one with Alt or the
/// Mac's Command held is left to the application; Shift is ignored, a key with it acting as the
/// key alone (K282). `dead` is the
/// list's disabled row ([`LIST_DISABLED`]). The row the last key chose, and whether Ctrl was held
/// for it.
pub(crate) fn list_keys(
    ui: &egui::Ui,
    current: &mut Option<usize>,
    page: usize,
    dead: usize,
) -> Option<(usize, bool)> {
    use egui::Key;
    let last = LIST_ROWS.saturating_sub(1);
    // Left and Right make the first row current where none is, and do nothing where one is,
    // egui's move of the focus to the widget beside the list called off (kde-more.md K282)
    let taken = |key: Key, modifiers: egui::Modifiers| {
        let moving = matches!(
            key,
            Key::ArrowDown
                | Key::ArrowUp
                | Key::PageDown
                | Key::PageUp
                | Key::Home
                | Key::End
                | Key::ArrowLeft
                | Key::ArrowRight
        );
        let free = !modifiers.alt && !modifiers.mac_cmd;
        free && (key == Key::Space || moving)
    };
    let keys = ui.input_mut(|i| {
        let mut keys = Vec::new();
        i.events.retain(|event| match event {
            egui::Event::Key {
                key,
                pressed: true,
                modifiers,
                ..
            } if taken(*key, *modifiers) => {
                keys.push((*key, modifiers.ctrl));
                false
            }
            _ => true,
        });
        keys
    });
    let moving = keys.iter().any(|&(key, _)| key != Key::Space);
    if moving && !ui.input(|i| i.key_pressed(Key::Tab)) {
        ui.memory_mut(|memory| memory.move_focus(egui::FocusDirection::None));
    }
    let mut chosen = None;
    let enabled = |row: &usize| *row != dead;
    let page = page.max(1);
    for (key, ctrl) in keys {
        let to = match (*current, key) {
            (None, Key::Space) => None,
            (None, _) => (0..=last).find(enabled),
            (Some(row), Key::ArrowDown) => (row.saturating_add(1)..=last).find(enabled),
            (Some(row), Key::ArrowUp) => (0..row).rev().find(enabled),
            (Some(row), Key::PageDown) => short_of(row.saturating_add(page).min(last), row, dead),
            (Some(row), Key::PageUp) => short_of(row.saturating_sub(page), row, dead),
            (Some(row), Key::Home) => short_of(0, row, dead),
            (Some(row), Key::End) => short_of(last, row, dead),
            (Some(row), _) => Some(row).filter(enabled),
        };
        let Some(to) = to else {
            continue;
        };
        if key == Key::Space || Some(to) != *current {
            *current = Some(to);
            chosen = Some((to, ctrl));
        }
    }
    chosen
}

/// How far in from an edge of a rounded rectangle's inside, of radius `inner`, a square end lying
/// `off` in from the adjacent edge meets the corner's arc: none where it lies past the arc.
fn arc_inset(inner: f32, off: f32) -> f32 {
    let off = off.max(0.0);
    if off >= inner {
        return 0.0;
    }
    let along = (off * (2.0 * inner - off)).max(0.0).sqrt();
    (inner - along).max(0.0)
}

/// `scrollbar.track` of a vertical bar in `state`.
fn vertical_track(r: &ResolvedTheme, state: NtState) -> native_theme::PartStyle {
    let vertical = native_theme::Orientation::Vertical;
    r.scrollbar
        .track(native_theme::StyleQuery::new(state).orientation(vertical))
}

/// Where a vertical `ScrollArea` of `ui` whose output is `area`, laid out in `room`, its bar on
/// `track` (`ScrollArea::scroll_bar_rect`), painted its solid bar at rest (egui-0.38.0
/// `src/containers/scroll_area.rs`, `Prepared::end`, `calculate_handle_rect`): the groove from
/// the content's right edge to `room`'s, as tall as the track, and the thumb across the groove
/// less the bar's inner and outer margins, as long as the view's share of the content, measured
/// on the track, and at least `handle_min_length`, at the track's top while nothing is scrolled.
/// `native_scroll` moves the thumb across to the middle of what the line of the theme `r`'s track
/// leaves of the groove, on whole physical pixels. `None` for a floating bar, which is not shown at rest.
fn scroll_bar(
    ui: &egui::Ui,
    r: Option<&ResolvedTheme>,
    area: &egui::scroll_area::ScrollAreaOutput<()>,
    room: egui::Rect,
    track: egui::Rangef,
) -> Option<(egui::Rect, egui::Rect)> {
    let style = &ui.spacing().scroll;
    if style.floating {
        return None;
    }
    let view = area.inner_rect;
    let groove = egui::Rect::from_x_y_ranges(view.right()..=room.right(), track);
    let cross = (view.right() + style.bar_inner_margin)..=(room.right() - style.bar_outer_margin);
    let content = area.content_size.y;
    let offset = area.state.clamped_offset().y;
    let from_content = |at: f32| egui::remap_clamp(at, 0.0..=content, track.min..=track.max);
    let length =
        (from_content(offset + view.height()) - from_content(offset)).max(style.handle_min_length);
    let start = egui::remap_clamp(
        offset,
        0.0..=content - view.height(),
        track.min..=track.max - length,
    );
    let thumb = egui::Rect::from_x_y_ranges(cross, start..=start + length);
    let [_, right, _, left] = r
        .map(|r| native_theme_egui::edge_strokes_of(&vertical_track(r, view_state(ui))))
        .unwrap_or_default()
        .map(|line| line.map(|line| line.width).unwrap_or_default());
    let mut thumb = thumb;
    thumb.min.x += left.midpoint(-right);
    thumb.max.x += left.midpoint(-right);
    let thumb = egui::emath::GuiRounding::round_to_pixels(thumb, ui.pixels_per_point());
    Some((groove, thumb))
}

/// How far an edge the list's scroll area lays may stand from where it is meant to: the area lays
/// the rows out on whole pixels and then on egui's layout grid
/// (`egui/src/containers/scroll_area.rs:797-803`; `emath/src/gui_rounding.rs:58-70`), which moves
/// each edge by at most half a pixel and half a grid step from the frame's inside: half a point
/// under a 0.5 pt line at one pixel per point. A row is far taller, and a solid bar's groove far
/// wider, than that.
fn laid_off(ui: &egui::Ui) -> f32 {
    0.5 / ui.pixels_per_point() + 0.5 * egui::emath::GUI_ROUNDING
}

/// What the list's view, `ui`'s clip, shows of `b`, a box across a row, rounded by `inner`, the
/// frame's inner radius, at each corner where it meets a corner of `edges`, the frame's inside,
/// square elsewhere; `None` where the view shows none of it.
fn in_view(
    ui: &egui::Ui,
    b: egui::Rect,
    (edges, inner): (egui::Rect, f32),
) -> Option<(egui::Rect, egui::CornerRadius)> {
    let view = ui.clip_rect();
    let shown = egui::Rect::from_x_y_ranges(
        b.x_range(),
        b.top().max(view.top())..=b.bottom().min(view.bottom()),
    );
    if !shown.is_positive() {
        return None;
    }
    let off = laid_off(ui);
    let meets = |a: f32, b: f32| (a - b).abs() <= off;
    let top = meets(shown.top(), edges.top());
    let bottom = meets(shown.bottom(), edges.bottom());
    let left = meets(shown.left(), edges.left());
    let right = meets(shown.right(), edges.right());
    let corners = inner_corners(
        inner,
        [top && left, top && right, bottom && left, bottom && right],
    );
    Some((shown, corners))
}

/// One list row across the list, `height` tall, its text `inset` in, one `line` tall and
/// centred vertically, in its [`RowLook`]: first the row's own fill where the theme states one,
/// across the row as the view shows it ([`in_view`]); then its highlight, the row inset by the
/// highlight's margin ([`RowLook::highlight_box`]); where the highlight's corners are stated,
/// the whole box is filled and outlined, rounded by them, and the scroll area's clip, the view,
/// cuts it, as Breeze clips a row to the view; elsewhere what the view shows of the box is
/// ([`in_view`]); over it, where the row is the current item of the list holding the focus in
/// an active window (`current`), `list.item_focus` asked with the highlight's flags and
/// `FOCUSED`, `FOCUS_VISIBLE` too where a key gave the focus ([`paint_item_focus`]; kde-more.md
/// K267: under kde-breeze dark a 1 px #23262a line on an unselected row alone), round the row
/// less the part's margin: no row of the list carries a leading icon, so the box is the whole
/// row. `focused`: whether the rows are a focused list's ([`demo::rows_focused`]). Its
/// response, its text's rectangle, and its *Not themeable* line where egui's own row gives it a
/// property.
fn list_row(
    ui: &mut egui::Ui,
    r: Option<&ResolvedTheme>,
    (edges, inner): (egui::Rect, f32),
    text: &str,
    (selected, focused, current): (bool, bool, bool),
    (height, inset, line): (f32, f32, f32),
    font: &egui::FontId,
) -> (egui::Response, egui::Rect, Option<String>) {
    let size = egui::vec2(ui.available_width(), height);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, selected, text));
    let look = RowLook::of(
        ui,
        r,
        ListVariant::Plain,
        (selected, focused),
        Some(&response),
    );
    // The row first, square across its whole rectangle as Breeze paints it, then its highlight.
    if let Some(fill) = look.row
        && let Some((shown, corners)) = in_view(ui, rect, (edges, inner))
    {
        ui.painter().rect_filled(shown, corners, fill);
    }
    let lit = look.highlight_box(rect);
    let drawn = look.fill.is_some() || look.stroke.width > 0.0;
    if drawn && let Some(radius) = look.corners {
        let corners = to_corner_radius(egui::CornerRadius::ZERO, radius);
        if let Some(fill) = look.fill {
            ui.painter().rect_filled(lit, corners, fill);
        }
        if look.stroke.width > 0.0 {
            ui.painter()
                .rect_stroke(lit, corners, look.stroke, egui::StrokeKind::Inside);
        }
    } else if drawn && let Some((shown, corners)) = in_view(ui, lit, (edges, inner)) {
        if let Some(fill) = look.fill {
            ui.painter().rect_filled(shown, corners, fill);
        }
        // The row's outline on the fill's shape, inside it, as Breeze's line is
        // (`egui-0.37.0/src/painter.rs:406-414`, `epaint-0.37.0/src/stroke.rs:102-111`), clipped
        // to the view as the fill is: a row partly scrolled out draws no line along the view's
        // edge. The line is on the fill's shape, its arcs on the fill's; on a side the view cuts
        // the clip stops one line width short of the fill, so the line along that edge is not
        // drawn.
        let stroke = look.stroke;
        if stroke.width > 0.0 {
            let short = |cut: bool| if cut { stroke.width } else { 0.0 };
            let clip = egui::Rect::from_x_y_ranges(
                shown.x_range(),
                shown.top() + short(lit.top() < shown.top())
                    ..=shown.bottom() - short(lit.bottom() > shown.bottom()),
            );
            ui.painter().with_clip_rect(clip).rect_stroke(
                shown,
                corners,
                stroke,
                egui::StrokeKind::Inside,
            );
        }
    }
    // The current item of the focused list over the highlight, whatever gave the focus, with
    // `FOCUS_VISIBLE` where a key gave it (kde-more.md K267).
    if let Some(r) = r
        && current
    {
        let held = ui.memory(egui::Memory::focused);
        let mut flags = NtState::FOCUSED;
        if held.is_some_and(|held| native_theme_egui::focus_by_key(ui.ctx(), held)) {
            flags = flags.union(NtState::FOCUS_VISIBLE);
        }
        let part = r
            .list
            .item_focus(list_query(ListVariant::Plain, look.state.union(flags)));
        paint_item_focus(ui, &part, rect);
    }
    let label = paint_cell_text(ui, text, font, look.text, (rect, inset, line), None);
    (response, label, look.own_note())
}

/// `list.item_focus`'s fill and line, `part` asked for the current item, in the row `row` less
/// its margin on each side the theme states it, rounded by its corners; nothing where it states
/// neither.
fn paint_item_focus(ui: &egui::Ui, part: &native_theme::PartStyle, row: egui::Rect) {
    let fill = demo::drawn_fill(part);
    let pen = demo::stated_pen(part).filter(|pen| pen.width > 0.0);
    if fill.is_none() && pen.is_none() {
        return;
    }
    let side = |bit: PartStated, v: f32| part.stated.contains(bit).then_some(v);
    let m = &part.margin;
    let mut ring = row;
    if let Some(top) = side(PartStated::MARGIN_TOP, m.top) {
        ring.min.y += top;
    }
    if let Some(right) = side(PartStated::MARGIN_RIGHT, m.right) {
        ring.max.x -= right;
    }
    if let Some(bottom) = side(PartStated::MARGIN_BOTTOM, m.bottom) {
        ring.max.y -= bottom;
    }
    if let Some(left) = side(PartStated::MARGIN_LEFT, m.left) {
        ring.min.x += left;
    }
    ring.max = ring.max.max(ring.min);
    let corners = native_theme_egui::radius_of(part).map_or(egui::CornerRadius::ZERO, |radius| {
        to_corner_radius(egui::CornerRadius::ZERO, radius)
    });
    if let Some(fill) = fill {
        ui.painter().rect_filled(ring, corners, fill);
    }
    if let Some(pen) = pen {
        ui.painter()
            .rect_stroke(ring, corners, pen, egui::StrokeKind::Inside);
    }
}

/// `text` painted in `font` and `colour`, one `line` tall, `inset` in from `rect`'s left and
/// centred on its height; where `room` is given, a text wider than it cut short with egui's
/// ellipsis, as egui lays a label under `TextWrapMode::Truncate` (egui-0.37.0
/// `src/widget_text.rs`, `WidgetText::into_galley`; epaint-0.37.0
/// `src/text/text_layout_types.rs`, `TextWrapping::truncate_at_width`); its rectangle.
fn paint_cell_text(
    ui: &egui::Ui,
    text: &str,
    font: &egui::FontId,
    colour: egui::Color32,
    (rect, inset, line): (egui::Rect, f32, f32),
    room: Option<f32>,
) -> egui::Rect {
    let mut job = egui::text::LayoutJob::simple_singleline(text.to_string(), font.clone(), colour);
    if let Some(section) = job.sections.first_mut() {
        section.format.line_height = Some(line);
    }
    if let Some(room) = room {
        job.wrap = egui::text::TextWrapping::truncate_at_width(room.max(0.0));
    }
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    let at = egui::pos2(rect.left() + inset, rect.center().y - 0.5 * line);
    let cell = egui::Rect::from_min_size(at, egui::vec2(galley.size().x, line));
    ui.painter().galley(at, galley, colour);
    cell
}

/// The table: a header and two rows, the second selected, `BASIC_WIDE` across, the two columns
/// half the width inside its frame each, in the widget crate's `table::Table` (the 0.8.3 spec,
/// E7), as the theme states a table (`ListVariant::Table`): `list.container`'s frame, the header
/// `Look::header_height` tall with its titles (`Look::title`: `list.header_label`'s font and
/// colour, the section's fill in its state, the line between two titles), the rows
/// `Look::row_height` tall in their `list.row` and `list.highlight` (`Rows::row`), the grid's
/// lines egui_extras' from the list cell's `visuals.table`. The cells sense clicks, so a hovered
/// or pressed row and section take their fills; the selection stays the second row.
/// Without an installed 0.8.0 theme, egui_extras' own table.
fn table(reg: &mut Registry, ui: &mut egui::Ui) {
    let mut places: Vec<(String, egui::Rect)> = Vec::new();
    let overrun = std::cell::Cell::new(0.0_f32);
    let frame_response = demo::scoped_container(
        reg,
        ui,
        Role::List,
        RoleVariant::Normal,
        "Table",
        |ui, list, reg| {
            ui.set_max_width(BASIC_WIDE);
            let lines = ui.visuals().table;
            let spacing = 2.0 * lines.cell_margin.sum().x + lines.column_stroke.width;
            // A box with the line under it, in the gap below it, as Qt counts a cell's grid line
            // in its height (kde-more.md K152: 30, the cell 29 and the line 1; K818): the
            // header's line, the line between a row and the next, and the last row's.
            let with_line = |rect: egui::Rect, line: egui::Stroke| {
                let below = if line.is_empty() { 0.0 } else { line.width };
                rect.with_max_y(rect.max.y + below)
            };
            ui.scope(|ui| {
                Table::new(ui).show(|builder, look| {
                    overrun.set(look.header_overrun());
                    // each column half the width, the line between them on the first one's last
                    // column, as Qt counts a section's grid line in its width (the row's below
                    // it, K152): the first one the line narrower, the second one as much wider
                    let half = (0.5 * (look.width() - spacing)).max(0.0);
                    let line = 0.5 * lines.column_stroke.width;
                    builder
                        .id_salt("basic/table")
                        .vscroll(false)
                        .sense(egui::Sense::click())
                        .cell_layout(super::data::cells_of(look))
                        .column(Column::exact((half - line).max(0.0)))
                        .column(Column::exact(half + line))
                        .header(look.header_height(), |mut header| {
                            let mut whole: Option<egui::Rect> = None;
                            let titles: Vec<_> = TABLE_HEADER
                                .into_iter()
                                .zip(["basic.table.header.name", "basic.table.header.size"])
                                .collect();
                            look.each_col(&mut header, titles.len(), |header, i| {
                                let Some(&(text, id)) = titles.get(i) else {
                                    return;
                                };
                                let title = look.title(header, text, None);
                                list.record(reg, &title, "table header");
                                let mut cell = with_line(title.rect, lines.header_stroke);
                                // a section but the last with the line after it
                                if i.saturating_add(1) < titles.len() {
                                    cell.max.x += lines.column_stroke.width;
                                }
                                whole = Some(whole.map_or(cell, |w| w.union(cell)));
                                places.push((id.to_string(), cell));
                            });
                            if let Some(whole) = whole {
                                places.push(("basic.table.header".to_string(), whole));
                            }
                        })
                        .body(|mut body| {
                            let rows = look.body(&mut body);
                            for (i, cells) in TABLE_ROWS.iter().enumerate() {
                                body.row(look.row_height(), |row| {
                                    let row = rows.row(row, i == TABLE_SELECTED, |row| {
                                        look.each_col(row, cells.len(), |row, i| {
                                            let Some(text) = cells.get(i) else {
                                                return;
                                            };
                                            row.col(|ui| {
                                                list.add(reg, ui, "table cell", |ui| {
                                                    ui.label(*text)
                                                });
                                            });
                                        });
                                    });
                                    let id = format!("basic.table.row_{}", i.saturating_add(1));
                                    places.push((id, with_line(row.rect, lines.row_stroke)));
                                });
                            }
                            // the line under the last row, inside the table's frame: egui_extras
                            // draws one only between two rows (`TableBody::row`), so a row of no
                            // height and no cells ends the table, where the theme states the
                            // grid: QTableView counts the line in every row, the last included
                            // (K152: the cell 29 and the line 1)
                            if !lines.row_stroke.is_empty() {
                                body.row(0.0, |_| {});
                            }
                        });
                });
            })
            .response
        },
    );
    for (what, note) in super::data::TABLE_NOTES {
        reg.note_last(what, note);
    }
    if overrun.get() > 0.0 {
        let (what, note) = super::data::HEADER_SHORT_NOTE;
        reg.note_last(what, note);
    }
    reg.tag("basic.table.frame", &frame_response);
    for (id, rect) in places {
        reg.place(ui, &id, rect);
    }
}
