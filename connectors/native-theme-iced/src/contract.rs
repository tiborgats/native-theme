//! The theme contract on the 0.8.0 model: the colour-home walk (`homes`),
//! whose export is `contract-homes.toml` at the crate root, which the iced
//! showcase reads for its Widget Info and its test holds to the walk, and
//! the homes the presets state, which it walks (`places`). Here:
//! the status lists the walk reads each style function under, the name of
//! what a colour moves ([`Reached`]), and the export's renderers.
//!
//! Test-only, and only with `iced_aw` (which implies `widgets`): the walk
//! reads every `styles::*` output, `styles::aw`'s among them.

use iced_aw::style::Status as AwStatus;
use iced_widget::{
    button, checkbox, pick_list, radio, scrollable, slider, text_editor, text_input, toggler,
};
use std::collections::{BTreeMap, BTreeSet};

mod homes;
mod places;

/// Every value of `iced_aw`'s shared `Status`, which each of its widgets
/// requests only the values it has a meaning for (`style/status.rs:5-18`).
const AW_STATUSES: &[AwStatus] = &[
    AwStatus::Active,
    AwStatus::Hovered,
    AwStatus::Pressed,
    AwStatus::Disabled,
    AwStatus::Focused,
    AwStatus::Selected,
];

/// Every `button::Status`.
const BUTTON_STATUSES: &[button::Status] = &[
    button::Status::Active,
    button::Status::Hovered,
    button::Status::Pressed,
    button::Status::Disabled,
];

/// Every state of a toggle button: every button status, off and on.
const BUTTON_TOGGLE_STATUSES: &[(bool, button::Status)] = &[
    (false, button::Status::Active),
    (false, button::Status::Hovered),
    (false, button::Status::Pressed),
    (false, button::Status::Disabled),
    (true, button::Status::Active),
    (true, button::Status::Hovered),
    (true, button::Status::Pressed),
    (true, button::Status::Disabled),
];

/// Every value of `checkbox::Status`, not every variant: each of the three
/// carries whether the box is checked (`checkbox.rs:506-524`), so there are
/// six.
const CHECKBOX_STATUSES: &[checkbox::Status] = &[
    checkbox::Status::Active { is_checked: false },
    checkbox::Status::Active { is_checked: true },
    checkbox::Status::Hovered { is_checked: false },
    checkbox::Status::Hovered { is_checked: true },
    checkbox::Status::Disabled { is_checked: false },
    checkbox::Status::Disabled { is_checked: true },
];

/// Every role of the status classes, with its name in a row.
const STATUS_ROLES: [(crate::styles::StatusRole, &str); 5] = [
    (crate::styles::StatusRole::Accent, "Accent"),
    (crate::styles::StatusRole::Secondary, "Secondary"),
    (crate::styles::StatusRole::Success, "Success"),
    (crate::styles::StatusRole::Warning, "Warning"),
    (crate::styles::StatusRole::Danger, "Danger"),
];

/// Every value of `pick_list::Status`: `Opened` carries whether the pointer is
/// on the field (`pick_list.rs:838-849`), so there are four.
const PICK_LIST_STATUSES: &[pick_list::Status] = &[
    pick_list::Status::Active,
    pick_list::Status::Hovered,
    pick_list::Status::Opened { is_hovered: false },
    pick_list::Status::Opened { is_hovered: true },
];

/// Every value of `radio::Status`: two variants carrying whether the button is
/// selected (`radio.rs:474-487`), so four. There is no disabled variant.
const RADIO_STATUSES: &[radio::Status] = &[
    radio::Status::Active { is_selected: false },
    radio::Status::Active { is_selected: true },
    radio::Status::Hovered { is_selected: false },
    radio::Status::Hovered { is_selected: true },
];

/// Every value of `scrollable::Status`, thirty-six: `Active` carries whether
/// each scrollbar is disabled, `Hovered` and `Dragged` whether each is hovered
/// or dragged as well, in their declaration order (`scrollable.rs:2239-2266`).
fn scrollable_statuses() -> Vec<scrollable::Status> {
    const BOOLS: [bool; 2] = [false, true];
    let mut out = Vec::with_capacity(36);
    for horizontal_off in BOOLS {
        for vertical_off in BOOLS {
            out.push(scrollable::Status::Active {
                is_horizontal_scrollbar_disabled: horizontal_off,
                is_vertical_scrollbar_disabled: vertical_off,
            });
        }
    }
    for horizontal in BOOLS {
        for vertical in BOOLS {
            for horizontal_off in BOOLS {
                for vertical_off in BOOLS {
                    out.push(scrollable::Status::Hovered {
                        is_horizontal_scrollbar_hovered: horizontal,
                        is_vertical_scrollbar_hovered: vertical,
                        is_horizontal_scrollbar_disabled: horizontal_off,
                        is_vertical_scrollbar_disabled: vertical_off,
                    });
                }
            }
        }
    }
    for horizontal in BOOLS {
        for vertical in BOOLS {
            for horizontal_off in BOOLS {
                for vertical_off in BOOLS {
                    out.push(scrollable::Status::Dragged {
                        is_horizontal_scrollbar_dragged: horizontal,
                        is_vertical_scrollbar_dragged: vertical,
                        is_horizontal_scrollbar_disabled: horizontal_off,
                        is_vertical_scrollbar_disabled: vertical_off,
                    });
                }
            }
        }
    }
    out
}

/// A segmented control's frame has no `Status`: whether the control is
/// disabled, the flag its styles take, is its one state.
const SEGMENTED_CONTROL_STATUSES: &[bool] = &[false, true];

/// Every state of a segment: whether it is the selected one, and its
/// `button::Status`.
const SEGMENT_STATUSES: &[(bool, button::Status)] = &[
    (false, button::Status::Active),
    (false, button::Status::Hovered),
    (false, button::Status::Pressed),
    (false, button::Status::Disabled),
    (true, button::Status::Active),
    (true, button::Status::Hovered),
    (true, button::Status::Pressed),
    (true, button::Status::Disabled),
];

/// Every `slider::Status` (`slider.rs:576-586`).
const SLIDER_STATUSES: &[slider::Status] = &[
    slider::Status::Active,
    slider::Status::Hovered,
    slider::Status::Dragged,
];

/// Every value of `text_editor::Status`; `Focused` carries a `bool` there too
/// (`text_editor.rs:1409-1421`).
const TEXT_EDITOR_STATUSES: &[text_editor::Status] = &[
    text_editor::Status::Active,
    text_editor::Status::Hovered,
    text_editor::Status::Focused { is_hovered: false },
    text_editor::Status::Focused { is_hovered: true },
    text_editor::Status::Disabled,
];

/// Every value of `text_input::Status`, not every variant: `Focused` carries a
/// `bool`, so it stands for two statuses and both are listed
/// (`text_input.rs:1697-1709`).
const TEXT_INPUT_STATUSES: &[text_input::Status] = &[
    text_input::Status::Active,
    text_input::Status::Hovered,
    text_input::Status::Focused { is_hovered: false },
    text_input::Status::Focused { is_hovered: true },
    text_input::Status::Disabled,
];

/// Every value of `toggler::Status`: three variants carrying whether the
/// switch is on (`toggler.rs:486-504`), so six.
const TOGGLER_STATUSES: &[toggler::Status] = &[
    toggler::Status::Active { is_toggled: false },
    toggler::Status::Active { is_toggled: true },
    toggler::Status::Hovered { is_toggled: false },
    toggler::Status::Hovered { is_toggled: true },
    toggler::Status::Disabled { is_toggled: false },
    toggler::Status::Disabled { is_toggled: true },
];

/// Every state of a toolbar button: every button status, off and on.
const TOOLBAR_BUTTON_STATUSES: &[(bool, button::Status)] = &[
    (false, button::Status::Active),
    (false, button::Status::Hovered),
    (false, button::Status::Pressed),
    (false, button::Status::Disabled),
    (true, button::Status::Active),
    (true, button::Status::Hovered),
    (true, button::Status::Pressed),
    (true, button::Status::Disabled),
];

/// A row under one of its statuses, or a row that has none (a palette slot,
/// an accessor, a style function that takes no status): what a colour stated
/// at a home moves.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Reached {
    row: String,
    /// The status as `{:?}` writes it; `None` for a row with no status, a
    /// style row whose one status is `()` among them.
    status: Option<String>,
}

impl Reached {
    fn of<S: std::fmt::Debug>(row: &str, status: S) -> Self {
        let status = format!("{status:?}");
        Self {
            row: row.to_owned(),
            status: (status != "()").then_some(status),
        }
    }

    fn row(row: &str) -> Self {
        Self {
            row: row.to_owned(),
            status: None,
        }
    }
}

impl std::fmt::Display for Reached {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.status {
            Some(status) => write!(f, "{} ({status})", self.row),
            None => f.write_str(&self.row),
        }
    }
}

/// The feature a row exists under where a build can lack it: `styles::aw`
/// and `widgets::slide_bar` need `iced_aw`, the `Spinner` needs `spinner`,
/// the `RichText` needs `markdown`.
fn row_cfg(row: &str) -> Option<&'static str> {
    if row.starts_with("styles::aw::") || row.starts_with("crate::widgets::slide_bar") {
        Some("iced_aw")
    } else if row.starts_with("crate::Spinner") {
        Some("spinner")
    } else if row.starts_with("crate::widgets::RichText") {
        Some("markdown")
    } else {
        None
    }
}

/// `text` as a TOML basic string.
fn toml_string(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push_str(&format!("\\u{:04X}", u32::from(c))),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// A TOML array of strings, on one line.
fn toml_strings<'a>(items: impl IntoIterator<Item = &'a str>) -> String {
    let items: Vec<String> = items.into_iter().map(toml_string).collect();
    format!("[{}]", items.join(", "))
}

/// The `moves` array `contract-homes.toml` gives one key: per row, its
/// statuses grouped by the bases they move in, each group with the bases
/// among `labels` it does not move in.
fn render_moves(out: &mut String, rows: &BTreeMap<Reached, BTreeSet<usize>>, labels: &[String]) {
    use std::fmt::Write as _;

    let all: BTreeSet<usize> = (0..labels.len()).collect();
    type Groups<'a> = Vec<(BTreeSet<usize>, Vec<&'a str>)>;
    let mut grouped: BTreeMap<&str, Groups<'_>> = BTreeMap::new();
    for (key, bases) in rows {
        let groups = grouped.entry(key.row.as_str()).or_default();
        let status = key.status.as_deref();
        match groups.iter_mut().find(|(b, _)| b == bases) {
            Some((_, statuses)) => statuses.extend(status),
            None => groups.push((bases.clone(), status.into_iter().collect())),
        }
    }
    out.push_str("moves = [\n");
    for (row, groups) in &grouped {
        for (bases, statuses) in groups {
            let mut entry = format!("row = {}", toml_string(row));
            if !statuses.is_empty() {
                let _ = write!(
                    entry,
                    ", statuses = {}",
                    toml_strings(statuses.iter().copied())
                );
            }
            if bases != &all {
                let except = all
                    .difference(bases)
                    .filter_map(|&i| labels.get(i))
                    .map(String::as_str);
                let _ = write!(entry, ", except = {}", toml_strings(except));
            }
            let _ = writeln!(out, "  {{ {entry} }},");
        }
    }
    out.push_str("]\n");
}

/// The four lines an export gives a key that moves no row: the table that
/// names it, the entry's name, the kind of reason and the reason.
fn render_named(out: &mut String, named: &str, entry: &str, kind: &str, why: &str) {
    use std::fmt::Write as _;

    let _ = writeln!(out, "named = {}", toml_string(named));
    let _ = writeln!(out, "entry = {}", toml_string(entry));
    let _ = writeln!(out, "kind = {}", toml_string(kind));
    let _ = writeln!(out, "why = {}", toml_string(why));
}

/// The `[rows."<row>"]` tables of an export: per row the keys of `moves`
/// that move it, under `key`, and the feature the row exists under where a
/// build can lack it.
fn render_rows(
    out: &mut String,
    moves: &BTreeMap<String, BTreeMap<Reached, BTreeSet<usize>>>,
    key: &str,
) {
    use std::fmt::Write as _;

    let mut converse: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for (moved_by, rows) in moves {
        for reached in rows.keys() {
            converse
                .entry(reached.row.as_str())
                .or_default()
                .insert(moved_by.as_str());
        }
    }
    for (row, keys) in &converse {
        let _ = write!(out, "\n[rows.{}]\n", toml_string(row));
        if let Some(cfg) = row_cfg(row) {
            let _ = writeln!(out, "cfg = {}", toml_string(cfg));
        }
        let _ = writeln!(out, "{key} = {}", toml_strings(keys.iter().copied()));
    }
}

/// That `list` names every value of `all` and nothing more: each once.
fn assert_lists_each_once<S: PartialEq + std::fmt::Debug>(what: &str, list: &[S], all: &[S]) {
    for status in all {
        assert!(
            list.contains(status),
            "{what} does not list {status:?}, so the walk never asks for it"
        );
    }
    assert_eq!(
        list.len(),
        all.len(),
        "{what} must name each status exactly once"
    );
}

/// Every status list names each of its widget's statuses exactly once.
///
/// A status left out of a list makes the walk ask the style function less
/// without ever failing. So each list is checked against every value of its
/// own enum here, and each match is exhaustive with no catch-all, so a
/// variant added upstream fails to compile in this function first.
///
/// **The hand-written `all` list is the root of trust, and it is maintained by
/// hand.** The match proves that `all` names no variant the enum does not have
/// and that a new variant is noticed; it cannot prove the converse. A variant
/// deleted from `all` *and* from the widget's list leaves both sides agreeing
/// about a smaller enum, and nothing here fails. For a data-carrying status
/// (`text_input::Status::Focused { is_hovered }`) the list holds every *value*,
/// and no match can prove that either -- `Focused { is_hovered: _ }` is one arm
/// whether the list names one of its values or both.
#[test]
fn every_status_list_names_each_status_once() {
    let all = [
        button::Status::Active,
        button::Status::Hovered,
        button::Status::Pressed,
        button::Status::Disabled,
    ];
    for status in all {
        match status {
            button::Status::Active
            | button::Status::Hovered
            | button::Status::Pressed
            | button::Status::Disabled => {}
        }
    }
    assert_lists_each_once("BUTTON_STATUSES", BUTTON_STATUSES, &all);

    // A toggle button and a toolbar button are buttons that are checked or
    // not, and a segment one that is selected or not: every button status,
    // once for each.
    let all: Vec<(bool, button::Status)> = [false, true]
        .into_iter()
        .flat_map(|on| all.map(|status| (on, status)))
        .collect();
    for (what, statuses) in [
        ("BUTTON_TOGGLE_STATUSES", BUTTON_TOGGLE_STATUSES),
        ("TOOLBAR_BUTTON_STATUSES", TOOLBAR_BUTTON_STATUSES),
        ("SEGMENT_STATUSES", SEGMENT_STATUSES),
    ] {
        assert_lists_each_once(what, statuses, &all);
    }

    // The segmented control's frame takes no status, but a `disabled` flag:
    // the walk asks for both values, once each.
    assert_lists_each_once(
        "SEGMENTED_CONTROL_STATUSES",
        SEGMENTED_CONTROL_STATUSES,
        &[false, true],
    );

    let all = [
        text_input::Status::Active,
        text_input::Status::Hovered,
        text_input::Status::Focused { is_hovered: false },
        text_input::Status::Focused { is_hovered: true },
        text_input::Status::Disabled,
    ];
    for status in all {
        match status {
            text_input::Status::Active
            | text_input::Status::Hovered
            | text_input::Status::Focused { is_hovered: _ }
            | text_input::Status::Disabled => {}
        }
    }
    assert_lists_each_once("TEXT_INPUT_STATUSES", TEXT_INPUT_STATUSES, &all);

    let all = [
        text_editor::Status::Active,
        text_editor::Status::Hovered,
        text_editor::Status::Focused { is_hovered: false },
        text_editor::Status::Focused { is_hovered: true },
        text_editor::Status::Disabled,
    ];
    for status in all {
        match status {
            text_editor::Status::Active
            | text_editor::Status::Hovered
            | text_editor::Status::Focused { is_hovered: _ }
            | text_editor::Status::Disabled => {}
        }
    }
    assert_lists_each_once("TEXT_EDITOR_STATUSES", TEXT_EDITOR_STATUSES, &all);

    let all = [
        checkbox::Status::Active { is_checked: false },
        checkbox::Status::Active { is_checked: true },
        checkbox::Status::Hovered { is_checked: false },
        checkbox::Status::Hovered { is_checked: true },
        checkbox::Status::Disabled { is_checked: false },
        checkbox::Status::Disabled { is_checked: true },
    ];
    for status in all {
        match status {
            checkbox::Status::Active { is_checked: _ }
            | checkbox::Status::Hovered { is_checked: _ }
            | checkbox::Status::Disabled { is_checked: _ } => {}
        }
    }
    assert_lists_each_once("CHECKBOX_STATUSES", CHECKBOX_STATUSES, &all);

    let all = [
        radio::Status::Active { is_selected: false },
        radio::Status::Active { is_selected: true },
        radio::Status::Hovered { is_selected: false },
        radio::Status::Hovered { is_selected: true },
    ];
    for status in all {
        match status {
            radio::Status::Active { is_selected: _ }
            | radio::Status::Hovered { is_selected: _ } => {}
        }
    }
    assert_lists_each_once("RADIO_STATUSES", RADIO_STATUSES, &all);

    let all = [
        toggler::Status::Active { is_toggled: false },
        toggler::Status::Active { is_toggled: true },
        toggler::Status::Hovered { is_toggled: false },
        toggler::Status::Hovered { is_toggled: true },
        toggler::Status::Disabled { is_toggled: false },
        toggler::Status::Disabled { is_toggled: true },
    ];
    for status in all {
        match status {
            toggler::Status::Active { is_toggled: _ }
            | toggler::Status::Hovered { is_toggled: _ }
            | toggler::Status::Disabled { is_toggled: _ } => {}
        }
    }
    assert_lists_each_once("TOGGLER_STATUSES", TOGGLER_STATUSES, &all);

    let all = [
        pick_list::Status::Active,
        pick_list::Status::Hovered,
        pick_list::Status::Opened { is_hovered: false },
        pick_list::Status::Opened { is_hovered: true },
    ];
    for status in all {
        match status {
            pick_list::Status::Active
            | pick_list::Status::Hovered
            | pick_list::Status::Opened { is_hovered: _ } => {}
        }
    }
    assert_lists_each_once("PICK_LIST_STATUSES", PICK_LIST_STATUSES, &all);

    let all = [
        slider::Status::Active,
        slider::Status::Hovered,
        slider::Status::Dragged,
    ];
    for status in all {
        match status {
            slider::Status::Active | slider::Status::Hovered | slider::Status::Dragged => {}
        }
    }
    assert_lists_each_once("SLIDER_STATUSES", SLIDER_STATUSES, &all);

    // `scrollable::Status` is the one enum whose values are a product: two
    // booleans on `Active` and four on each of the other two variants, 4 + 16
    // + 16 values. The match names every field of every variant, so a fifth
    // boolean upstream fails to compile here; with that count fixed, 36
    // values that differ from each other are every value.
    let statuses = scrollable_statuses();
    for status in &statuses {
        match status {
            scrollable::Status::Active {
                is_horizontal_scrollbar_disabled: _,
                is_vertical_scrollbar_disabled: _,
            }
            | scrollable::Status::Hovered {
                is_horizontal_scrollbar_hovered: _,
                is_vertical_scrollbar_hovered: _,
                is_horizontal_scrollbar_disabled: _,
                is_vertical_scrollbar_disabled: _,
            }
            | scrollable::Status::Dragged {
                is_horizontal_scrollbar_dragged: _,
                is_vertical_scrollbar_dragged: _,
                is_horizontal_scrollbar_disabled: _,
                is_vertical_scrollbar_disabled: _,
            } => {}
        }
    }
    for (i, status) in statuses.iter().enumerate() {
        assert!(
            !statuses[..i].contains(status),
            "scrollable_statuses() names {status:?} twice"
        );
    }
    assert_eq!(
        statuses.len(),
        4 + 16 + 16,
        "scrollable_statuses() must name every value of scrollable::Status"
    );

    // `iced_aw` states one `Status` for all of its widgets, each of which
    // requests a subset of it; the walk asks each for every value.
    let all = [
        AwStatus::Active,
        AwStatus::Hovered,
        AwStatus::Pressed,
        AwStatus::Disabled,
        AwStatus::Focused,
        AwStatus::Selected,
    ];
    for status in all {
        match status {
            AwStatus::Active
            | AwStatus::Hovered
            | AwStatus::Pressed
            | AwStatus::Disabled
            | AwStatus::Focused
            | AwStatus::Selected => {}
        }
    }
    assert_lists_each_once("AW_STATUSES", AW_STATUSES, &all);
}
