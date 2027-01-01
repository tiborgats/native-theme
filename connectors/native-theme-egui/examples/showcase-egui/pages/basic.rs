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
use native_theme::{ListKind, ListQuery, ListVariant, PartStated, ResolvedTheme};
use native_theme_egui::convert::{to_corner_radius, to_margin};
use native_theme_egui::{Role, RoleVariant, Surface, TextRole};
use native_theme_egui_widgets::button::{Button as ThemedButton, ButtonKind, in_tool_margin};
use native_theme_egui_widgets::check_box::CheckBox;
use native_theme_egui_widgets::combo_box::{self, ComboBox};
use native_theme_egui_widgets::expander::Expander;
use native_theme_egui_widgets::links;
use native_theme_egui_widgets::list::List;
use native_theme_egui_widgets::parts::Parts;
use native_theme_egui_widgets::progress_bar::ProgressBar;
use native_theme_egui_widgets::radio_button::RadioButton;
use native_theme_egui_widgets::segmented_control::SegmentedControl;
use native_theme_egui_widgets::slider::Slider;
use native_theme_egui_widgets::spin_box::SpinBox;
use native_theme_egui_widgets::spinner::Spinner;
use native_theme_egui_widgets::switch::Switch;
use native_theme_egui_widgets::table::egui_extras::Column;
use native_theme_egui_widgets::table::{Selection, Table};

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
/// least `toolbar.button(NONE).min_size` where stated, and with its icon
/// `toolbar.image_button_width` wide where that is, [`demo::tool_least_size`]), and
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
                                        let button = demo::tool_least_size(ui, button, r, drawn);
                                        let r = ui.add(button);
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
                    reg.tool_rest_last(demo::tool_rest_fill(r).is_some());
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
                            let button = demo::tool_least_size(ui, button, r, drawn);
                            let r = ui.add_enabled(false, button);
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

/// The list: `LIST_ROWS` rows, `LIST_VISIBLE` of them in view, `BASIC_WIDE` across, in the widget
/// crate's `list::List`, as the theme states a plain list (`ListVariant::Plain`): its frame, its
/// rows' height, padding, highlight and text, its scroll bar, its disabled row
/// ([`LIST_DISABLED`]) and, where the theme states `list.interaction` `QtItemView` (kde-breeze),
/// its current item, its keys and the selection it keeps, one row at a time. The row
/// `DemoState::basic_list` holds is told the list where it is not the one the list kept in the
/// pass before, and read back; where the list keeps no selection, the row a left press goes down
/// on is the one selected, or one clicked with no press (an assistive technology's click). The list takes a height in points, so it is read from the first rows laid,
/// and a pass it changed in is laid again.
fn list(reg: &mut Registry, state: &mut DemoState, atlas: &OldAtlas, ui: &mut egui::Ui) {
    let r = atlas.shown(ui.ctx());
    let mut rows: Vec<(usize, egui::Rect)> = Vec::new();
    let mut labels: Vec<(usize, egui::Rect)> = Vec::new();
    let mut scroll = egui::style::ScrollStyle::default();
    let frame_response = demo::scoped_container(
        reg,
        ui,
        Role::List,
        RoleVariant::Normal,
        "List",
        |ui, list, reg| {
            ui.set_max_width(BASIC_WIDE);
            scroll = ui.spacing().scroll;
            // by the scope the list keeps its selection in: one laid in another has kept none yet
            let kept_id = ui.scope_id().with("basic/list/kept");
            let height_id = ui.scope_id().with("basic/list/height");
            let (kept, height) = ui.data(|d| {
                (
                    d.get_temp::<Option<usize>>(kept_id),
                    d.get_temp::<f32>(height_id),
                )
            });
            let font = egui::FontSelection::Default.resolve(ui.style());
            let line = r.map(|r| {
                let label = r
                    .list
                    .item_label(list_query(ListVariant::Plain, NtState::NONE));
                demo::line_box(r, &label, font.size)
            });
            let chosen = state.basic_list;
            // the list's body a scroll area nested in the page's (`demo::nested_scroll_in`)
            let show = |ui: &mut egui::Ui| {
                ui.scope(|ui| {
                    let mut shown = List::new(ui)
                        .id_salt("basic/list")
                        .selection(Selection::Row)
                        .selected(chosen.as_slice())
                        .disabled(&[LIST_DISABLED]);
                    if let Some(height) = height {
                        shown = shown.height(height);
                    }
                    if kept != Some(chosen) {
                        shown = shown.select(chosen.as_slice());
                    }
                    let out = shown.show(LIST_ROWS, |ui, row| {
                        let text = egui::RichText::new(format!("Item {}", row.saturating_add(1)))
                            .line_height(line);
                        let label = list.add(reg, ui, "list item", |ui| {
                            ui.add(egui::Label::new(text).selectable(false))
                        });
                        labels.push((row, label.rect));
                    });
                    for (row, response) in &out.rows {
                        list.record(reg, response, "List row");
                        rows.push((*row, response.rect));
                    }
                    if out.keeps_selection {
                        state.basic_list = out.selected.first().copied();
                        ui.data_mut(|d| d.insert_temp(kept_id, state.basic_list));
                    } else {
                        let clicked = out.clicked.map(|(row, _)| row);
                        if let Some(row) = out.chosen_by_press.or(clicked) {
                            state.basic_list = Some(row);
                        }
                        ui.data_mut(|d| d.remove_temp::<Option<usize>>(kept_id));
                    }
                    // from the first row's top to the last one's foot, as a row whose text is laid
                    // higher than its line (a line on whole pixels) puts the next one lower
                    // where this pass laid a row: its response, taken before its cell was done, has
                    // the last pass's place, and none in the first (egui 0.38.1 `Ui::response`)
                    let laid = |at: usize| {
                        let (_, row) = out.rows.get(at)?;
                        let rect = ui.ctx().read_response(row.id)?.rect;
                        rect.is_finite().then_some(rect)
                    };
                    if let Some(first) = laid(0) {
                        let (want, off) = match laid(LIST_VISIBLE.saturating_sub(1)) {
                            // egui lays each row's edges out on its grid
                            Some(last) => (
                                last.bottom() - first.top(),
                                egui::emath::GUI_ROUNDING * LIST_VISIBLE as f32,
                            ),
                            // fewer rows laid, where the page's view cuts the list or the rows
                            // have grown: their height is near enough, but for a whole row
                            None => (first.height() * LIST_VISIBLE as f32, first.height()),
                        };
                        if height.is_none_or(|height| (height - want).abs() > off) {
                            ui.data_mut(|d| d.insert_temp(height_id, want));
                            ui.ctx().request_discard("the Basic list's rows' height");
                        }
                    }
                })
            };
            demo::nested_scroll_in(ui, show, |inner| inner.response.rect).response
        },
    );
    if let Some((groove, thumb)) = scroll_bar(ui, r, &scroll, frame_response.rect, &rows) {
        reg.place(ui, "basic.list.scrollbar", groove);
        reg.place(ui, "basic.list.scrollbar.thumb", thumb);
    }
    reg.tag("basic.list.frame", &frame_response);
    for (places, suffix) in [(rows, ""), (labels, ".text")] {
        for (row, rect) in places.into_iter().filter(|(row, _)| *row < LIST_VISIBLE) {
            let id = format!("basic.list.row_{}{suffix}", row.saturating_add(1));
            reg.place(ui, &id, rect);
        }
    }
}

/// `scrollbar.track` of a vertical bar in `state`.
fn vertical_track(r: &ResolvedTheme, state: NtState) -> native_theme::PartStyle {
    let vertical = native_theme::Orientation::Vertical;
    r.scrollbar
        .track(native_theme::StyleQuery::new(state).orientation(vertical))
}

/// Whether the theme states how far a vertical bar's handle stands from the view's edge, which
/// egui's outer margin then is.
fn handle_margin(r: &ResolvedTheme) -> bool {
    use native_theme::PartStated;
    let vertical = native_theme::Orientation::Vertical;
    let query = native_theme::StyleQuery::new(NtState::NONE).orientation(vertical);
    let side = if r.context.direction == native_theme::Direction::Rtl {
        PartStated::MARGIN_LEFT
    } else {
        PartStated::MARGIN_RIGHT
    };
    r.scrollbar.thumb(query).stated.contains(side)
}

/// Where the list whose frame is `frame`, its rows `rows` laid in view (each its number and its
/// rectangle), paints its solid bar, `style`'s, at rest (egui-0.38.0
/// `src/containers/scroll_area.rs`, `Prepared::end`, `calculate_handle_rect`): the groove at the
/// right of the frame's inside ([`list_frame`]), as tall as it less what the theme states at its
/// ends, and the thumb across the groove less the bar's inner and outer margins, as long as the
/// view's share of the rows, measured on its way, and at least `handle_min_length`, at the top of
/// its way while nothing is scrolled.
/// The crate's list moves the thumb across to the middle of what the line of the theme `r`'s
/// track leaves of the groove where its margin is unstated, on whole physical pixels. `None` for a floating bar, which is not
/// shown at rest, and with no row laid.
fn scroll_bar(
    ui: &egui::Ui,
    r: Option<&ResolvedTheme>,
    style: &egui::style::ScrollStyle,
    frame: egui::Rect,
    rows: &[(usize, egui::Rect)],
) -> Option<(egui::Rect, egui::Rect)> {
    if style.floating {
        return None;
    }
    let (first, top) = rows.first()?;
    let (last, bottom) = rows.last()?;
    let (edges, _) = list_frame(r, ListVariant::Plain, view_state(ui));
    let view = frame - edges.total_margin();
    let left = view.right() - style.allocated_width();
    // along the bar: the groove the track's margins inside the view, the thumb's way its padding
    // inside the groove, and the thumb drawn its own margins shorter
    let (ends, room, own) = r
        .map(|r| {
            let track = vertical_track(r, NtState::NONE);
            let vertical = native_theme::Orientation::Vertical;
            let thumb = r
                .scrollbar
                .thumb(native_theme::StyleQuery::new(NtState::NONE).orientation(vertical));
            let ends = |edges: &native_theme::Edges| (edges.top, edges.bottom);
            (
                ends(&track.margin),
                ends(&track.padding),
                ends(&thumb.margin),
            )
        })
        .unwrap_or_default();
    let groove = egui::Rect::from_x_y_ranges(
        left..=view.right(),
        view.top() + ends.0..=view.bottom() - ends.1,
    );
    let track = egui::Rangef::new(groove.top() + room.0, groove.bottom() - room.1);
    let cross = (left + style.bar_inner_margin)..=(view.right() - style.bar_outer_margin);
    let laid = last.saturating_sub(*first).saturating_add(1) as f32;
    let row = (bottom.bottom() - top.top()) / laid;
    let content = row * LIST_ROWS as f32;
    let offset = view.top() + row * *first as f32 - top.top();
    let from_content = |at: f32| egui::remap_clamp(at, 0.0..=content, track.min..=track.max);
    let length =
        (from_content(offset + view.height()) - from_content(offset)).max(style.handle_min_length);
    let start = egui::remap_clamp(
        offset,
        0.0..=content - view.height(),
        track.min..=track.max - length,
    );
    let thumb = egui::Rect::from_x_y_ranges(cross, start + own.0..=start + length - own.1);
    let [_, right, _, left] = r
        .filter(|r| !handle_margin(r))
        .map(|r| native_theme_egui::edge_strokes_of(&vertical_track(r, view_state(ui))))
        .unwrap_or_default()
        .map(|line| line.map(|line| line.width).unwrap_or_default());
    let mut thumb = thumb;
    thumb.min.x += left.midpoint(-right);
    thumb.max.x += left.midpoint(-right);
    let thumb = egui::emath::GuiRounding::round_to_pixels(thumb, ui.pixels_per_point());
    Some((groove, thumb))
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
    for (text, id) in TABLE_HEADER
        .into_iter()
        .zip(["basic.table.header.name", "basic.table.header.size"])
    {
        let cell = places.iter().find(|(place, _)| place == id);
        if let Some(title) = cell.and_then(|(_, cell)| painted_text(ui, text, *cell)) {
            places.push((format!("{id}.text"), title));
        }
    }
    for (id, rect) in places {
        reg.place(ui, &id, rect);
    }
}

/// Where the text `text` whose middle lies in `cell` was painted on `ui`'s layer this pass: its
/// galley's rectangle. `None` where none was. A table's title is painted once the table is laid
/// (`table::Look::title`), so the response of its cell has no place of its text.
fn painted_text(ui: &egui::Ui, text: &str, cell: egui::Rect) -> Option<egui::Rect> {
    let layer = ui.layer_id();
    ui.ctx().graphics(|layers| {
        layers.get(layer)?.all_entries().find_map(|entry| {
            let egui::Shape::Text(shape) = &entry.shape else {
                return None;
            };
            let rect = shape.galley.rect.translate(shape.pos.to_vec2());
            (shape.galley.job.text == text && cell.contains(rect.center())).then_some(rect)
        })
    })
}
