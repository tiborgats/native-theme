//! The elements the three showcases share, read from
//! `docs/showcase-elements.toml` through the crate they share
//! (`native_theme_showcase_support::elements`, the list's one reader), and
//! where this showcase drew each of them, which the layout dump reports
//! (`--dump-layout`, `layout_dump` in main.rs).
//!
//! The list is the one place those elements are named: Widget Info shows an
//! element's name, state and leaves from it, and
//! `scripts/check_showcase_parity.py` compares the gpui, iced and egui dumps
//! and captures element by element against it.

use gpui::{App, Div, Entity, IntoElement, ParentElement as _, Styled as _, Window, canvas, div};

#[cfg(feature = "widgets")]
use native_theme_gpui::widgets::{Part, PartBounds};

#[cfg(test)]
pub use native_theme_showcase_support::elements::elements;
pub use native_theme_showcase_support::elements::{ShowcaseElement, element};

use crate::info::{InfoRegistry, begin_record, painted};

/// The elements of the list that a widget reporting itself under an info id
/// (`InfoExt::info`) is, as (info id, element id): the widget's info is then
/// shown in the list's form and its bounds are dumped under the element's id.
/// `every_listed_id_is_in_the_list` holds the second column to the list.
const LISTED: &[(&str, &str)] = &[
    ("chrome-menu-bar", "chrome.menu_bar"),
    ("chrome-toolbar", "chrome.toolbar"),
    (
        "chrome-button-toolbar-command-palette",
        "chrome.toolbar.command_palette",
    ),
    (
        "chrome-button-toolbar-reload-theme",
        "chrome.toolbar.reload_theme",
    ),
    (
        "chrome-button-toolbar-preferences",
        "chrome.toolbar.preferences",
    ),
    ("chrome-side-panel", "chrome.side_panel"),
    ("chrome-theme-settings", "chrome.side_panel.settings"),
    (
        "chrome-label-theme",
        "chrome.side_panel.settings.theme_label",
    ),
    ("chrome-settings-preset", "chrome.side_panel.settings.theme"),
    (
        "chrome-label-palette",
        "chrome.side_panel.settings.palette_label",
    ),
    (
        "chrome-settings-palette",
        "chrome.side_panel.settings.palette",
    ),
    ("chrome-label-mode", "chrome.side_panel.settings.mode_label"),
    (
        "chrome-settings-color-mode",
        "chrome.side_panel.settings.mode",
    ),
    (
        "chrome-label-icon-theme",
        "chrome.side_panel.settings.icon_theme_label",
    ),
    (
        "chrome-settings-icon-theme",
        "chrome.side_panel.settings.icon_theme",
    ),
    ("chrome-side-panel-separator", "chrome.side_panel.separator"),
    ("chrome-inspector-tabs", "chrome.side_panel.inspector_tabs"),
    ("chrome-page-tabs", "chrome.page_tabs"),
    ("chrome-status-bar", "chrome.status_bar"),
    (
        "chrome-button-status-toggle-side-panel",
        "chrome.status_bar.toggle",
    ),
    ("basic-heading-buttons", "basic.buttons.heading"),
    ("basic-button", "basic.buttons.default"),
    ("basic-button-primary", "basic.buttons.primary"),
    ("basic-button-disabled", "basic.buttons.disabled"),
    ("basic-button-tooltip", "basic.buttons.tooltip"),
    ("basic-heading-checkboxes", "basic.checkboxes.heading"),
    ("basic-checkbox-unchecked", "basic.checkboxes.unchecked"),
    ("basic-checkbox-checked", "basic.checkboxes.checked"),
    ("basic-checkbox-disabled", "basic.checkboxes.disabled"),
    ("basic-heading-radio", "basic.radios.heading"),
    ("basic-radio-0", "basic.radios.option_a"),
    ("basic-radio-1", "basic.radios.option_b"),
    ("basic-heading-switches", "basic.switches.heading"),
    ("basic-switch-off", "basic.switches.off"),
    ("basic-switch-on", "basic.switches.on"),
    ("basic-switch-disabled", "basic.switches.disabled"),
    ("basic-toggle-off", "basic.buttons.toggle_off"),
    ("basic-toggle-on", "basic.buttons.toggle_on"),
    (
        "basic-button-dialog-default",
        "basic.buttons.dialog_default",
    ),
    ("basic-heading-inputs", "basic.text_inputs.heading"),
    ("basic-input-placeholder", "basic.text_inputs.placeholder"),
    ("basic-input-filled", "basic.text_inputs.filled"),
    ("basic-input-disabled", "basic.text_inputs.disabled"),
    ("basic-input-focused", "basic.text_inputs.focused"),
    ("basic-heading-textarea", "basic.text_area.heading"),
    ("basic-textarea", "basic.text_area.field"),
    ("basic-heading-select", "basic.drop_down.heading"),
    ("basic-select", "basic.drop_down.trigger"),
    ("basic-heading-number", "basic.number_input.heading"),
    ("basic-number", "basic.number_input.field"),
    ("basic-heading-slider", "basic.slider.heading"),
    ("basic-slider", "basic.slider.control"),
    ("basic-heading-progress", "basic.progress_bar.heading"),
    ("basic-progress", "basic.progress_bar.bar"),
    ("basic-heading-spinner", "basic.spinner.heading"),
    ("basic-spinner", "basic.spinner.indicator"),
    ("basic-heading-tabs", "basic.tabs.heading"),
    ("basic-tabs", "basic.tabs.bar"),
    ("basic-heading-segmented", "basic.segmented.heading"),
    ("basic-segmented", "basic.segmented.control"),
    ("basic-heading-typography", "basic.typography.heading"),
    ("basic-type-caption", "basic.typography.caption"),
    ("basic-type-body", "basic.typography.body"),
    ("basic-link", "basic.typography.link"),
    (
        "basic-type-section-heading",
        "basic.typography.section_heading",
    ),
    ("basic-type-dialog-title", "basic.typography.dialog_title"),
    ("basic-type-monospace", "basic.typography.monospace"),
    ("basic-heading-icons", "basic.icons.heading"),
    ("basic-icon-copy", "basic.icons.copy"),
    ("basic-icon-paste", "basic.icons.paste"),
    ("basic-icon-delete", "basic.icons.delete"),
    ("basic-icon-edit", "basic.icons.edit"),
    ("basic-icon-save", "basic.icons.save"),
    ("basic-icon-small", "basic.icons.small"),
    ("basic-icon-toolbar", "basic.icons.toolbar"),
    ("basic-icon-large", "basic.icons.large"),
    ("basic-heading-list", "basic.list.heading"),
    ("basic-list", "basic.list.frame"),
    ("basic-list-row-0", "basic.list.row_1"),
    ("basic-list-row-1", "basic.list.row_2"),
    ("basic-list-row-2", "basic.list.row_3"),
    ("basic-heading-expander", "basic.expander.heading"),
    ("basic-expander-body", "basic.expander.details.body"),
    ("basic-heading-card", "basic.card.heading"),
    ("basic-card", "basic.card.frame"),
    ("basic-card-text", "basic.card.text"),
    ("basic-heading-separator", "basic.separator.heading"),
    ("basic-separator", "basic.separator.line"),
    ("basic-heading-table", "basic.table.heading"),
    ("basic-table", "basic.table.frame"),
    ("basic-table-header", "basic.table.header"),
    ("basic-table-row-0", "basic.table.row_1"),
    ("basic-table-row-1", "basic.table.row_2"),
];

/// The parts of a theme-drawn control (`native_theme_gpui::widgets`) that
/// are elements of the list, by the control's info id, as (part, element
/// id).
#[cfg(feature = "widgets")]
type ControlParts = (&'static str, &'static [(Part, &'static str)]);

#[cfg(feature = "widgets")]
const PARTS: &[ControlParts] = &[
    (
        "basic-checkbox-unchecked",
        &[
            (Part::Indicator, "basic.checkboxes.unchecked.indicator"),
            (Part::Label, "basic.checkboxes.unchecked.label"),
        ],
    ),
    (
        "basic-checkbox-checked",
        &[
            (Part::Indicator, "basic.checkboxes.checked.indicator"),
            (Part::Mark, "basic.checkboxes.checked.mark"),
            (Part::Label, "basic.checkboxes.checked.label"),
        ],
    ),
    (
        "basic-checkbox-disabled",
        &[
            (Part::Indicator, "basic.checkboxes.disabled.indicator"),
            (Part::Mark, "basic.checkboxes.disabled.mark"),
            (Part::Label, "basic.checkboxes.disabled.label"),
        ],
    ),
    (
        "basic-radio-0",
        &[
            (Part::Indicator, "basic.radios.option_a.indicator"),
            (Part::Mark, "basic.radios.option_a.dot"),
            (Part::Label, "basic.radios.option_a.label"),
        ],
    ),
    (
        "basic-radio-1",
        &[
            (Part::Indicator, "basic.radios.option_b.indicator"),
            (Part::Label, "basic.radios.option_b.label"),
        ],
    ),
    (
        "basic-switch-off",
        &[
            (Part::Track, "basic.switches.off.track"),
            (Part::Thumb, "basic.switches.off.thumb"),
            (Part::Label, "basic.switches.off.label"),
        ],
    ),
    (
        "basic-switch-on",
        &[
            (Part::Track, "basic.switches.on.track"),
            (Part::Thumb, "basic.switches.on.thumb"),
            (Part::Label, "basic.switches.on.label"),
        ],
    ),
    (
        "basic-switch-disabled",
        &[
            (Part::Track, "basic.switches.disabled.track"),
            (Part::Thumb, "basic.switches.disabled.thumb"),
            (Part::Label, "basic.switches.disabled.label"),
        ],
    ),
    (
        "basic-slider",
        &[
            (Part::Track, "basic.slider.control.track"),
            (Part::Fill, "basic.slider.control.fill"),
            (Part::Thumb, "basic.slider.control.thumb"),
        ],
    ),
    (
        "basic-select",
        &[
            (Part::Label, "basic.drop_down.trigger.text"),
            (Part::Mark, "basic.drop_down.trigger.arrow"),
        ],
    ),
    (
        "basic-list",
        &[
            (Part::Track, "basic.list.scrollbar"),
            (Part::Thumb, "basic.list.scrollbar.thumb"),
        ],
    ),
    (
        "basic-progress",
        &[(Part::Fill, "basic.progress_bar.bar.fill")],
    ),
    (
        "basic-tabs",
        &[
            (Part::Tab(0), "basic.tabs.one"),
            (Part::Tab(1), "basic.tabs.two"),
        ],
    ),
    (
        "basic-segmented",
        &[
            (Part::Segment(0), "basic.segmented.day"),
            (Part::SegmentLine(1), "basic.segmented.divider_1"),
            (Part::Segment(1), "basic.segmented.week"),
            (Part::SegmentLine(2), "basic.segmented.divider_2"),
            (Part::Segment(2), "basic.segmented.month"),
        ],
    ),
    (
        "basic-expander",
        &[
            (Part::ExpanderItem(0), "basic.expander.details"),
            (Part::ExpanderHeader(0), "basic.expander.details.header"),
            (Part::ExpanderArrow(0), "basic.expander.details.arrow"),
            (Part::ExpanderTitle(0), "basic.expander.details.title"),
            (Part::ExpanderItem(1), "basic.expander.more"),
            (Part::ExpanderHeader(1), "basic.expander.more.header"),
            (Part::ExpanderArrow(1), "basic.expander.more.arrow"),
            (Part::ExpanderTitle(1), "basic.expander.more.title"),
        ],
    ),
    (
        "chrome-page-tabs",
        &[
            (Part::Tab(0), "chrome.page_tabs.basic"),
            (Part::Tab(1), "chrome.page_tabs.buttons"),
            (Part::TabBarLine, "chrome.page_tabs.rule"),
        ],
    ),
    // The pages menu's frame, not its box, which holds its margin, as the
    // Buttons recorded through `frame_observer` are.
    (
        "chrome-page-tabs-menu",
        &[(Part::Frame, "chrome.page_tabs.menu")],
    ),
    (
        "chrome-inspector-tabs",
        &[
            (Part::Tab(0), "chrome.side_panel.inspector_tabs.widget"),
            (Part::Tab(1), "chrome.side_panel.inspector_tabs.theme"),
        ],
    ),
];

/// What records the parts of the control reporting itself as `info_id` as
/// elements of the list ([`PARTS`]), or `None` where none of its parts is
/// one.
#[cfg(feature = "widgets")]
pub fn part_observer(ui: &Entity<InfoRegistry>, info_id: &str) -> Option<PartBounds> {
    let &(_, parts) = PARTS.iter().find(|(id, _)| *id == info_id)?;
    let ui = ui.clone();
    Some(std::rc::Rc::new(
        move |part, bounds, window: &mut Window, cx: &mut App| {
            if let Some(&(_, id)) = parts.iter().find(|(p, _)| *p == part) {
                let presence = begin_record(&ui, id.into(), window, cx);
                ui.update(cx, |r, _| r.record_layout(id, bounds, presence));
            }
        },
    ))
}

/// The Buttons whose labels are elements of the list, as (Button id,
/// label's element id).
const LABELS: &[(&str, &str)] = &[
    ("basic-button", "basic.buttons.default.label"),
    ("basic-button-primary", "basic.buttons.primary.label"),
    ("basic-button-disabled", "basic.buttons.disabled.label"),
    ("basic-button-tooltip", "basic.buttons.tooltip.label"),
    ("basic-toggle-off", "basic.buttons.toggle_off.label"),
    ("basic-toggle-on", "basic.buttons.toggle_on.label"),
    (
        "basic-button-dialog-default",
        "basic.buttons.dialog_default.label",
    ),
];

/// The element of the list the label of the Button `button_id` is.
pub fn label_of(button_id: &str) -> Option<&'static str> {
    LABELS
        .iter()
        .find(|(id, _)| *id == button_id)
        .map(|(_, element)| *element)
}

/// The Buttons whose tooltips the showcase builds are elements of the list,
/// as (Button id, the bubble's element id, its text's).
const BUBBLES: &[(&str, &str, &str)] = &[(
    "basic-button-tooltip",
    "basic.buttons.tooltip.bubble",
    "basic.buttons.tooltip.bubble.text",
)];

/// The elements of the list the tooltip of the Button `button_id` is: its
/// bubble and the bubble's text.
pub fn bubble_of(button_id: &str) -> Option<[&'static str; 2]> {
    BUBBLES
        .iter()
        .find(|(id, ..)| *id == button_id)
        .map(|(_, bubble, text)| [*bubble, *text])
}

/// The bubble of the tooltip ([`bubble_of`]) of the Button that is `button`
/// of the list, where it has one.
pub fn bubble_under(button: &ShowcaseElement) -> Option<&'static ShowcaseElement> {
    BUBBLES
        .iter()
        .find(|(id, ..)| listed_for(id) == Some(button.id.as_str()))
        .and_then(|(_, bubble, _)| element(bubble))
}

/// What records the parts of the theme-drawn Button `button_id`, reporting
/// itself as `info_id`, that are elements of the list: its label as its
/// element ([`LABELS`]), and its frame as the element the Button is
/// ([`frame_observer`]); `None` where neither is one.
#[cfg(feature = "widgets")]
pub fn button_observer(
    ui: &Entity<InfoRegistry>,
    button_id: &str,
    info_id: &str,
) -> Option<PartBounds> {
    let label = label_of(button_id);
    let frame = listed_for(info_id);
    if label.is_none() && frame.is_none() {
        return None;
    }
    let ui = ui.clone();
    Some(std::rc::Rc::new(
        move |part, bounds, window: &mut Window, cx: &mut App| match (part, label, frame) {
            (Part::Label, Some(id), _) => {
                let presence = begin_record(&ui, id.into(), window, cx);
                ui.update(cx, |r, _| r.record_layout(id, bounds, presence));
            }
            (Part::Frame, _, Some(id)) => ui.update(cx, |r, _| r.record_frame(id, bounds)),
            _ => {}
        },
    ))
}

/// What hands the frame of the theme-drawn control reporting itself as
/// `info_id` to the registry, for its `InfoExt::info` wrapper to record as
/// its element of the list in place of its box, which holds the control's
/// margin round the frame; `None` where it is no element of the list.
#[cfg(feature = "widgets")]
pub fn frame_observer(ui: &Entity<InfoRegistry>, info_id: &str) -> Option<PartBounds> {
    let id = listed_for(info_id)?;
    let ui = ui.clone();
    Some(std::rc::Rc::new(
        move |part, bounds, _: &mut Window, cx: &mut App| {
            if part == Part::Frame {
                ui.update(cx, |r, _| r.record_frame(id, bounds));
            }
        },
    ))
}

/// What records the theme-drawn control reporting itself as `info_id` by its
/// frame ([`frame_observer`]) and its parts that are elements of the list
/// ([`part_observer`]); `None` where neither is one.
#[cfg(feature = "widgets")]
pub fn framed_part_observer(ui: &Entity<InfoRegistry>, info_id: &str) -> Option<PartBounds> {
    match (frame_observer(ui, info_id), part_observer(ui, info_id)) {
        (Some(frame), Some(parts)) => Some(std::rc::Rc::new(
            move |part, bounds, window: &mut Window, cx: &mut App| {
                frame(part, bounds, window, cx);
                parts(part, bounds, window, cx);
            },
        )),
        (frame, parts) => frame.or(parts),
    }
}

/// The icon-only Buttons whose icons are elements of the list, as (Button
/// id, icon's element id).
const ICONS: &[(&str, &str)] = &[
    (
        "toolbar-command-palette",
        "chrome.toolbar.command_palette.icon",
    ),
    ("toolbar-reload-theme", "chrome.toolbar.reload_theme.icon"),
    ("toolbar-preferences", "chrome.toolbar.preferences.icon"),
    ("status-toggle-side-panel", "chrome.status_bar.toggle.icon"),
];

/// The element of the list the icon of the Button `button_id` is.
pub fn icon_of(button_id: &str) -> Option<&'static str> {
    ICONS
        .iter()
        .find(|(id, _)| *id == button_id)
        .map(|(_, element)| *element)
}

/// Every element id this module's tables name, for the test that holds them
/// to the list.
#[cfg(test)]
pub fn named_ids() -> Vec<&'static str> {
    let mut ids: Vec<&'static str> = LISTED.iter().map(|(_, id)| *id).collect();
    ids.extend(LABELS.iter().map(|(_, id)| *id));
    ids.extend(ICONS.iter().map(|(_, id)| *id));
    ids.extend(
        BUBBLES
            .iter()
            .flat_map(|(_, bubble, text)| [*bubble, *text]),
    );
    #[cfg(feature = "widgets")]
    ids.extend(
        PARTS
            .iter()
            .flat_map(|(_, parts)| parts.iter().map(|(_, id)| *id)),
    );
    ids
}

/// The element of the list the widget reporting itself as `info_id` is.
pub fn listed_for(info_id: &str) -> Option<&'static str> {
    LISTED
        .iter()
        .find(|(id, _)| *id == info_id)
        .map(|(_, element)| *element)
}

/// Records the bounds of the box it is laid out over as the element `id` of
/// the list: an absolute child pinned over its parent, so its bounds are the
/// parent's padding box. For a part inside a box the showcase builds itself,
/// with no border of its own.
pub fn record(ui: &Entity<InfoRegistry>, id: &'static str) -> impl IntoElement {
    let (ui, on_paint) = (ui.clone(), ui.clone());
    canvas(
        move |bounds, window: &mut Window, cx: &mut App| {
            #[cfg(test)]
            let colour = window.text_style().color;
            let presence = begin_record(&ui, id.into(), window, cx);
            ui.update(cx, |r, _| {
                r.record_layout(id, bounds, presence);
                #[cfg(test)]
                r.text_colours.insert(id, colour);
            });
        },
        move |_, _, _, cx: &mut App| painted(&on_paint, cx),
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// Records, as the element `id` of the list, the box of `text` wrapped in the
/// box it is laid out over (an absolute child pinned over its parent, as
/// [`record`]), in the text style in force there: as tall as that box and
/// as wide as its widest line, its trailing spaces left out, as a label's
/// rectangle is its text's box. gpui lays the text out alike: one run in the
/// text style, wrapped at the box's width.
pub fn record_text(
    ui: &Entity<InfoRegistry>,
    id: &'static str,
    text: &'static str,
) -> impl IntoElement {
    let (ui, on_paint) = (ui.clone(), ui.clone());
    canvas(
        move |bounds, window: &mut Window, cx: &mut App| {
            let widest = widest_line(text, bounds.size.width, window);
            let presence = begin_record(&ui, id.into(), window, cx);
            let bounds = gpui::Bounds {
                size: gpui::size(widest.unwrap_or(bounds.size.width), bounds.size.height),
                ..bounds
            };
            ui.update(cx, |r, _| r.record_layout(id, bounds, presence));
        },
        move |_, _, _, cx: &mut App| painted(&on_paint, cx),
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// The width of `text`'s widest line wrapped at `width` in `window`'s text
/// style, each line's trailing spaces left out; `None` where gpui shapes no
/// line.
fn widest_line(text: &str, width: gpui::Pixels, window: &Window) -> Option<gpui::Pixels> {
    let style = window.text_style();
    let font_size = style.font_size.to_pixels(window.rem_size());
    let line_height = window.line_height();
    let run = style.to_run(text.len());
    #[allow(
        clippy::disallowed_methods,
        reason = "its one run is the text's whole length, so it neither splits a character \
                  nor runs past the text, the cases the ban names"
    )]
    let lines = window
        .text_system()
        .shape_text(text.to_owned().into(), font_size, &[run], Some(width), None)
        .ok()?;
    let line = lines.first()?;
    // Each line ends where its last character other than a space does.
    let mut rows: Vec<(gpui::Pixels, gpui::Pixels)> = Vec::new();
    for (at, ch) in text.char_indices().filter(|(_, ch)| !ch.is_whitespace()) {
        let Some(end) = at
            .checked_add(ch.len_utf8())
            .and_then(|after| line.position_for_index(after, line_height))
        else {
            continue;
        };
        match rows.iter_mut().find(|(y, _)| *y == end.y) {
            Some((_, x)) => *x = (*x).max(end.x),
            None => rows.push((end.y, end.x)),
        }
    }
    rows.into_iter().map(|(_, x)| x).reduce(gpui::Pixels::max)
}

/// Records, as the row `id`'s, the text colour in force where it is
/// prepainted inside a label, for the tests: the colour the label's text was
/// laid out in. A text takes its colour from the text style it is laid out
/// under, which no quad of the scene carries, and the label computes that
/// style alike in layout and in prepaint, both before paint makes its row
/// group's hitbox.
#[cfg(test)]
pub fn label_probe(ui: &Entity<InfoRegistry>, id: String) -> impl IntoElement {
    let ui = ui.clone();
    canvas(
        move |_bounds, window: &mut Window, cx: &mut App| {
            let colour = window.text_style().color;
            ui.update(cx, |r, _| {
                r.label_colours.insert(id, colour);
            });
        },
        |_, _, _, _| {},
    )
    .absolute()
}

/// The labels of the Basic page's list rows, by row, as elements of the
/// list.
const LIST_ROW_TEXTS: [&str; 3] = [
    "basic.list.row_1.text",
    "basic.list.row_2.text",
    "basic.list.row_3.text",
];

/// The element of the list the label of the row `ix` of the list whose rows
/// are `prefix`ed is, where it is one.
pub fn list_row_text(prefix: &str, ix: usize) -> Option<&'static str> {
    (prefix == "basic-list-row")
        .then(|| LIST_ROW_TEXTS.get(ix).copied())
        .flatten()
}

/// The titles of the Basic page's table header, as (the cell's element, the
/// title's text box's).
const TABLE_TITLE_TEXTS: [(&str, &str); 2] = [
    ("basic.table.header.name", "basic.table.header.name.text"),
    ("basic.table.header.size", "basic.table.header.size.text"),
];

/// The element of the list the title in the header cell `cell`, itself an
/// element of the list, is, where it is one.
pub fn table_title_text(cell: &str) -> Option<&'static str> {
    TABLE_TITLE_TEXTS
        .iter()
        .find(|(id, _)| *id == cell)
        .map(|(_, title)| *title)
}

/// A wrapper that records the bounds of the element it holds -- its border
/// box, as gpui laid it out -- as the element `id` of the list. The wrapper
/// is a plain box: where its parent does not stretch it, it takes the
/// element's size and changes nothing of the layout.
pub trait ListedExt: IntoElement + Sized {
    fn listed(self, ui: &Entity<InfoRegistry>, id: &'static str) -> Div {
        let ui = ui.clone();
        div()
            .on_children_prepainted(move |bounds, window, cx| {
                if let Some(bounds) = bounds.first() {
                    let presence = begin_record(&ui, id.into(), window, cx);
                    ui.update(cx, |r, _| r.record_layout(id, *bounds, presence));
                }
            })
            .child(self)
    }
}

impl<E: IntoElement> ListedExt for E {}
