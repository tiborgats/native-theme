//! Every theme maps (0.8.3 spec, the egui part, E1's first step; C10): every bundled preset and
//! every reader case (`native_theme::reader_cases`, the core's private feature `__reader-cases`),
//! each in every scheme, contrast and window state, goes through `to_theme` without an error and
//! with no note outside a written list ([`EXPECTED`], and the crate's own list of a preset's
//! notes, `src/known_notes.rs`, for KDE's). So does each preset patched with what no
//! preset states today: a line on one edge of every part, once per edge, and a shadow of two
//! layers on every panel and the tooltip ([`EXPECTED_PATCHED`]).
//!
//! Two cases of the rule have no public route, so the crate's own test
//! `mapping::tests::unstated_least_widths_and_a_two_layer_window_shadow_map` maps them from the
//! atlas's sources: a least width the theme does not state, since every preset and reader case
//! states the five the atlas reads and a patch only states a value, never takes one away; and a
//! shadow on the window's frame, which no patch reaches.

use native_theme::{
    ButtonPatch, ButtonRule, CardPatch, CardRule, CheckboxPatch, CheckboxRule, Color,
    ComboBoxPatch, ComboBoxRule, Contrast, DialogPatch, ExpanderPatch, ExpanderRule, InputPatch,
    InputRule, LinkPatch, LinkRule, ListPatch, ListRule, MenuBarPatch, MenuBarRule, MenuPatch,
    MenuRule, Paint, PartPatch, PopoverPatch, Preset, ProgressBarPatch, ProgressBarRule,
    RadioPatch, RadioRule, ScrollbarPatch, ScrollbarRule, SegmentedControlPatch,
    SegmentedControlRule, ShadowLayer, SidebarPatch, SidebarRule, SliderPatch, SliderRule,
    SplitterPatch, SplitterRule, StatusBarPatch, Stroke, StrokeAlign, StrokeSide, SwitchPatch,
    SwitchRule, TabPatch, TabRule, Theme, ThemeContext, ThemePatch, ToolbarPatch, ToolbarRule,
    TooltipPatch, WidgetPatchMap,
};
use native_theme_egui::Note;

type TestResult = Result<(), Box<dyn std::error::Error>>;

/// The notes a theme may give, `(kind, path)` as the note names them: a colour of alpha 0 written
/// to a `bg_fill` (`Note::TransparentFill`), as the bundled presets and the readers' data state it.
const EXPECTED: &[(&str, &str)] = &[
    ("TransparentFill", "checkbox.indicator(NONE).fill"),
    ("TransparentFill", "checkbox.indicator(HOVER).fill"),
    ("TransparentFill", "checkbox.indicator(DISABLED).fill"),
    ("TransparentFill", "list.highlight(HOVER).fill"),
    ("TransparentFill", "list.highlight(PRESSED).fill"),
    ("TransparentFill", "radio.indicator(NONE).fill"),
    ("TransparentFill", "radio.indicator(HOVER).fill"),
    ("TransparentFill", "radio.indicator(CHECKED).fill"),
    ("TransparentFill", "radio.indicator(HOVER|CHECKED).fill"),
    ("TransparentFill", "radio.indicator(PRESSED|CHECKED).fill"),
    ("TransparentFill", "radio.indicator(DISABLED).fill"),
    ("TransparentFill", "radio.indicator(DISABLED|CHECKED).fill"),
];

/// The notes a bundled preset gives from its own values, and so its reader's: the crate's own
/// list (`src/known_notes.rs`), which its unit tests read too, so that the two cannot part.
#[allow(dead_code)]
#[path = "../src/known_notes.rs"]
mod known_notes;

/// The notes a KDE reader case gives from its fixture's colours, by the case's name: a menu bar's
/// title's colour the core leaves unstated (`widgets::menu_bar_title_unmapped`). At rest where
/// the Header text in the window's state is another than the active one (breeze-dark.ini and
/// custom-accent.ini: an Inactive Header text of 239,240,241 to the active 252,252,252, so in an
/// inactive window; kde-more.md K809 measured the active one alone), and at rest and disabled
/// where the Header text is not read at all (malformed-values.ini: no Header group, and the
/// Window text it falls back on, "abc,def,ghi", is no colour).
const KDE_CASE_NOTES: &[(&str, &[(&str, &str)])] = &[
    (
        "KDE: breeze-dark",
        &[("Unread", "menu_bar.item_label(NONE).color")],
    ),
    (
        "KDE: custom-accent",
        &[("Unread", "menu_bar.item_label(NONE).color")],
    ),
    (
        "KDE: malformed-values",
        &[
            ("Unread", "menu_bar.item_label(NONE).color"),
            ("Unread", "menu_bar.item_label(DISABLED).color"),
        ],
    ),
];

/// The notes of the reader case `name` its fixture gives ([`KDE_CASE_NOTES`]); none for another.
fn case_notes(name: &str) -> &'static [(&'static str, &'static str)] {
    KDE_CASE_NOTES
        .iter()
        .find(|(case, _)| *case == name)
        .map_or(&[], |(_, notes)| notes)
}

/// The notes [`patch`] adds, each taken off by the unit that draws it (0.8.3 spec, the egui part,
/// E1): a line on one edge, which no single `egui::Stroke` holds, egui's own standing (E8, E10);
/// a shadow whose negative spread egui's `Shadow` cannot hold (E10).
const EXPECTED_PATCHED: &[(&str, &str)] = &[
    ("Unmapped", "button.body(NONE).stroke.width"),
    ("Unmapped", "card.container(NONE).stroke.width"),
    ("Unmapped", "checkbox.indicator(CHECKED).stroke.width"),
    ("Unmapped", "checkbox.indicator(NONE).stroke.width"),
    ("Unmapped", "combo_box.field(NONE).stroke.width"),
    ("Unmapped", "dialog.panel.stroke.width"),
    ("Unmapped", "expander.container(NONE).stroke.width"),
    ("Unmapped", "input.field(NONE).stroke.width"),
    ("Unmapped", "list.container(NONE).stroke.width"),
    ("Unmapped", "menu.item(NONE).stroke.width"),
    ("Unmapped", "menu.panel(NONE).stroke.width"),
    ("Unmapped", "popover.panel.stroke.width"),
    ("Unmapped", "radio.indicator(CHECKED).stroke.width"),
    ("Unmapped", "radio.indicator(NONE).stroke.width"),
    ("Unmapped", "segmented_control.track(NONE).stroke.width"),
    ("Unmapped", "tab.tab(SELECTED).stroke.width"),
    ("Unmapped", "toolbar.button(NONE).stroke.width"),
    ("Unmapped", "tooltip.panel.stroke.width"),
    ("ValueSaturated", "card.container(NONE).shadows"),
    ("ValueSaturated", "dialog.panel.shadows"),
    ("ValueSaturated", "menu.panel(NONE).shadows"),
    ("ValueSaturated", "popover.panel.shadows"),
    ("ValueSaturated", "tooltip.panel.shadows"),
];

/// The pairs of parts [`patch`] leaves with one line, one radius and one fill of egui's and boxes
/// of their own (`Note::FramePathShared`): a part patched with a line on one edge, whose egui
/// outline stays the base style's, and one no patch reaches that states no outline of its own (a
/// drop-down's row, and in ios-13 the group box) or is that base line (macos-monterey's group
/// box).
fn shared_patched(preset: Preset) -> &'static [(&'static str, &'static str)] {
    const ROW: (&str, &str) = ("button.body", "combo_box.item");
    const FIELD_ROW: (&str, &str) = ("combo_box.field", "combo_box.item");
    const GROUP: (&str, &str) = ("list.container", "group_box.container");
    match preset {
        Preset::Ios13 => &[ROW, FIELD_ROW, GROUP],
        Preset::Material3 => &[ROW],
        Preset::MacosMonterey => &[GROUP],
        _ => &[],
    }
}

/// The panels' separator lines, each with the sides egui paints it on (top, right, bottom,
/// left), the panel's edge that faces the content (E8): a line [`patch`] states on another
/// side is the panel's note.
const PANEL_LINES: &[(&str, &[usize])] = &[
    ("sidebar.container(NONE).stroke.width", &[1, 3]),
    ("status_bar.bar.stroke.width", &[0]),
    ("toolbar.bar(NONE).stroke.width", &[2]),
];

/// The notes [`patch`]`(edge)` adds for the panels' lines: one on each panel whose line egui
/// paints on another side.
fn panel_lines_off(edge: usize) -> Vec<(&'static str, &'static str)> {
    PANEL_LINES
        .iter()
        .filter(|(_, sides)| !sides.contains(&edge))
        .map(|&(path, _)| ("Unmapped", path))
        .collect()
}

/// Whether `note` is in one of `allowed`, a pair of parts (`Note::FramePathShared`) as the two, or
/// one of the host's faces (a font note depends on the faces installed, not on the theme's
/// mapping).
fn expected(note: &Note, allowed: &[&[(&str, &str)]]) -> bool {
    let (kind, path) = match note {
        Note::FontFamilyUnavailable { .. }
        | Note::FontWeightAxisUnsupported { .. }
        | Note::FontDataInvalid { .. } => return true,
        Note::Unmapped { path, .. } => ("Unmapped", *path),
        Note::ValueSanitised { path, .. } => ("ValueSanitised", *path),
        Note::ValueSaturated { path, .. } => ("ValueSaturated", *path),
        Note::TransparentFill { path, .. } => ("TransparentFill", *path),
        Note::Unread { path, .. } => ("Unread", *path),
        Note::FramePathShared {
            parts: [one, other],
            ..
        } => (*one, *other),
        _ => return false,
    };
    allowed.iter().any(|list| list.contains(&(kind, path)))
}

/// `theme` mapped in each contrast, both schemes and both window states: each error and each note
/// not in `allowed` is a fault named after `name`.
fn map_all(name: &str, theme: &Theme, allowed: &[&[(&str, &str)]], faults: &mut Vec<String>) {
    for contrast in [Contrast::Normal, Contrast::Increased, Contrast::High] {
        let [light, light_inactive, dark, dark_inactive] = [
            ThemeContext::light(),
            ThemeContext::light().with_window_active(false),
            ThemeContext::dark(),
            ThemeContext::dark().with_window_active(false),
        ]
        .map(|ctx| theme.resolve(&ctx.with_contrast(contrast)));
        match native_theme_egui::to_theme(&light, &light_inactive, &dark, &dark_inactive) {
            Ok(atlas) => {
                for note in atlas.notes().iter().filter(|note| !expected(note, allowed)) {
                    faults.push(format!("{name}, {contrast:?}: {note:?}"));
                }
            }
            Err(err) => faults.push(format!("{name}, {contrast:?}: {err}")),
        }
    }
}

/// The four sides of a stroke, one line on side `edge` (top, right, bottom, left) and none on
/// the others. Test data, no platform's value.
fn one_edge(edge: usize) -> Stroke {
    let line = StrokeSide {
        width: 1.0,
        paint: Paint::Solid(Color::rgb(0.5, 0.25, 0.75)),
    };
    let side = |i: usize| {
        if i == edge {
            line.clone()
        } else {
            StrokeSide::default()
        }
    };
    Stroke::sides(side(0), side(1), side(2), side(3), StrokeAlign::Inside)
}

/// Two outset layers, one of them with a negative spread and a fractional offset, the forms
/// KDE's shadows take (0.8.3 spec, the egui part, E10). Test data, no platform's value.
fn two_layers() -> Option<std::sync::Arc<[ShadowLayer]>> {
    let layer = |offset_y, blur, spread, alpha| ShadowLayer {
        offset_x: 0.0,
        offset_y,
        blur,
        spread,
        color: Color::new(0.0, 0.0, 0.0, alpha),
        inset: false,
    };
    Some(std::sync::Arc::from([
        layer(0.71, 3.0, -2.0, 0.3),
        layer(4.0, 12.0, 0.0, 0.15),
    ]))
}

/// The patch that states a line on side `edge` of every part a patch reaches, and two layers of
/// shadow on every panel (menu, popover, dialog, card) and the tooltip.
fn patch(edge: usize) -> ThemePatch {
    let line = || PartPatch::new().stroke(one_edge(edge));
    let panel = || line().shadows(two_layers());
    let widgets = WidgetPatchMap::new()
        .status_bar(StatusBarPatch::new().bar(line()).separator(line()))
        .popover(PopoverPatch::new().panel(panel()).arrow(line()))
        .dialog(DialogPatch::new().panel(panel()))
        .tooltip(TooltipPatch::new().panel(panel()))
        .button(ButtonPatch::new().rule(ButtonRule::new().body(line())))
        .input(InputPatch::new().rule(InputRule::new().field(line())))
        .text_area(InputPatch::new().rule(InputRule::new().field(line())))
        .checkbox(CheckboxPatch::new().rule(CheckboxRule::new().indicator(line())))
        .radio(RadioPatch::new().rule(RadioRule::new().indicator(line()).dot(line())))
        .switch(SwitchPatch::new().rule(SwitchRule::new().track(line()).thumb(line())))
        .slider(
            SliderPatch::new().rule(
                SliderRule::new()
                    .track(line())
                    .active_track(line())
                    .thumb(line())
                    .tick(line()),
            ),
        )
        .progress_bar(
            ProgressBarPatch::new().rule(ProgressBarRule::new().track(line()).fill(line())),
        )
        .scrollbar(ScrollbarPatch::new().rule(ScrollbarRule::new().track(line()).thumb(line())))
        .tab(
            TabPatch::new().rule(
                TabRule::new()
                    .bar(line())
                    .tab(line())
                    .indicator(line())
                    .close_button(line()),
            ),
        )
        .menu(
            MenuPatch::new().rule(
                MenuRule::new()
                    .panel(panel())
                    .item(line())
                    .separator(line()),
            ),
        )
        .menu_bar(MenuBarPatch::new().rule(MenuBarRule::new().bar(line()).item(line())))
        .list(
            ListPatch::new().rule(
                ListRule::new()
                    .container(line())
                    .row(line())
                    .highlight(line())
                    .header(line())
                    .header_separator(line()),
            ),
        )
        .sidebar(SidebarPatch::new().rule(SidebarRule::new().container(line()).item(line())))
        .toolbar(
            ToolbarPatch::new().rule(
                ToolbarRule::new()
                    .bar(line())
                    .button(line())
                    .separator(line()),
            ),
        )
        .combo_box(ComboBoxPatch::new().rule(ComboBoxRule::new().field(line())))
        .segmented_control(
            SegmentedControlPatch::new().rule(
                SegmentedControlRule::new()
                    .track(line())
                    .segment(line())
                    .separator(line()),
            ),
        )
        .expander(ExpanderPatch::new().rule(ExpanderRule::new().container(line()).header(line())))
        .card(CardPatch::new().rule(CardRule::new().container(panel())))
        .splitter(SplitterPatch::new().rule(SplitterRule::new().handle(line())))
        .link(LinkPatch::new().rule(LinkRule::new().container(line())));
    ThemePatch::new().widget_rules(widgets)
}

/// Every bundled preset and every reader case maps.
#[test]
fn every_preset_and_reader_case_maps() -> TestResult {
    let mut faults = Vec::new();
    for &preset in Preset::ALL {
        map_all(
            preset.as_str(),
            &Theme::preset(preset),
            &[EXPECTED, known_notes::of(preset)],
            &mut faults,
        );
    }
    let cases = native_theme::reader_cases()?;
    let linux = ["GNOME: ", "KDE: "];
    for reader in ["Windows: ", "macOS: "]
        .into_iter()
        .chain(linux.into_iter().filter(|_| cfg!(target_os = "linux")))
    {
        if !cases.iter().any(|(name, _)| name.starts_with(reader)) {
            faults.push(format!("no case of {reader}"));
        }
    }
    for (name, theme) in &cases {
        // a reader's case gives its preset's own notes
        let own = known_notes::of(theme.preset_id());
        map_all(name, theme, &[EXPECTED, own, case_notes(name)], &mut faults);
    }
    assert!(faults.is_empty(), "{faults:#?}");
    Ok(())
}

/// Every bundled preset maps with a line on one edge of every part, once per edge, and a shadow of
/// two layers on every panel and the tooltip.
#[test]
fn every_preset_maps_with_lines_on_one_edge_and_shadows_of_two_layers() {
    let mut faults = Vec::new();
    for &preset in Preset::ALL {
        for (edge, side) in ["top", "right", "bottom", "left"].into_iter().enumerate() {
            let theme = Theme::preset(preset).with_patch(patch(edge));
            map_all(
                &format!("{} with a line on the {side}", preset.as_str()),
                &theme,
                &[
                    EXPECTED,
                    EXPECTED_PATCHED,
                    known_notes::of(preset),
                    &panel_lines_off(edge),
                    shared_patched(preset),
                ],
                &mut faults,
            );
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
}
