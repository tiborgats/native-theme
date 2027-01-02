//! The parts and fields 0.8.4 adds: each patched, written to a theme file and
//! read back, over ios-13, which states none of them.

use super::*;

use crate::geometry::StrokeAlign;
use crate::layout::{DialogButtonShares, DialogTextAlign, TitleAlign};
use crate::motion::DragRule;
use crate::patch::{
    CalendarPatch, CalendarRule, CaretPatch, CheckboxRule, ComboBoxPatch, ComboBoxRule,
    DialogPatch, ExpanderPatch, ExpanderRule, InputPatch, InputRule, ListPatch, ListRule,
    MenuPatch, MenuRule, MessagePatch, PopoverPatch, ProgressBarPatch, RadioRule, ScrollbarPatch,
    SegmentedControlRule, SidebarPatch, SidebarRule, SliderRule, SpinnerPatch, SplitterPatch,
    SplitterRule, TabRule, TimingsPatch, ToolbarPatch, TooltipPatch, WindowPatch,
};
use crate::query::{CalendarDay, ControlSize};
use crate::style::{FocusTravel, PartStyle, TextStated};
use crate::typography::MnemonicUnderline;
use crate::widgets::{
    ArcMotion, ArcTurns, CaretTyping, IndeterminateMotion, IndeterminateSegment,
    ProgressLabelLayout, ResolvedTheme, RowCheckPlacement, ScrollbarReveal, SidebarWidth,
    SpinnerDiameters, SpinnerSpokes, SpinnerWidget, StepButtons, ToolbarButtonFocus,
};

/// `patch` over ios-13, after a check that `file` reads as `patch` and that `patch`, written as a
/// theme file's sections, reads back as it was.
fn read_back(patch: &ThemePatch, file: &str) -> Result<ResolvedTheme, Box<dyn std::error::Error>> {
    assert_eq!(&ThemePatch::from_toml(file)?, patch, "{file}");
    let written = toml::to_string(patch)?;
    assert_eq!(&ThemePatch::from_toml(&written)?, patch, "{written}");
    Ok(Theme::preset(Preset::Ios13)
        .with_patch(patch.clone())
        .resolve_current())
}

/// A test of one optional field: ios-13 states none, `$patch` and `$file` state the same and give
/// `$value`, and `$other`, the sections of a neighbouring field alone, gives none.
macro_rules! a_field_is_read_back {
    ($(#[$doc:meta])* $name:ident: $($field:ident).+ = $value:expr; $patch:expr; $file:expr; $other:expr) => {
        $(#[$doc])*
        #[test]
        fn $name() -> TestResult {
            let base = Theme::preset(Preset::Ios13).resolve_current();
            assert_eq!(base.$($field).+, None);
            assert_eq!(read_back(&$patch, $file)?.$($field).+, Some($value));
            let other = ThemePatch::from_toml($other)?;
            let other = Theme::preset(Preset::Ios13).with_patch(other).resolve_current();
            assert_eq!(other.$($field).+, None);
            Ok(())
        }
    };
}

/// Two rules for one part, as a theme file states them: the selected state's fill and size, and the
/// fill alone while the pointer is there too.
fn two_rules(widget: &str, part: &str) -> String {
    format!(
        "[[widgets.{widget}.rules]]\nstates = [\"selected\"]\n{part}.fill = \"#ff0000\"\n\
         {part}.min_size = [3.0, 16.0]\n\n\
         [[widgets.{widget}.rules]]\nstates = [\"selected\", \"hover\"]\n{part}.fill = \"#0000ff\"\n"
    )
}

/// A test of each ruled part: ios-13 states nothing of it in any state; the rules of [`two_rules`]
/// reach their own states and that part alone, the second over the first.
macro_rules! parts_are_read_back {
    ($($(#[$doc:meta])* $name:ident: $widget:ident.$part:ident, $rule:ident;)*) => {$(
        $(#[$doc])*
        #[test]
        fn $name() -> TestResult {
            let rule = |states, part| ThemePatch::new().$widget($rule::new().states(states).$part(part));
            let selected = WidgetState::SELECTED;
            let hovered = selected | WidgetState::HOVER;
            let mut patch = rule(
                selected,
                PartPatch::new()
                    .fill(Paint::Solid(RED))
                    .min_size([Some(3.0), Some(16.0)]),
            );
            patch = patch.$widget(
                $rule::new()
                    .states(hovered)
                    .$part(PartPatch::new().fill(Paint::Solid(BLUE))),
            );
            let base = Theme::preset(Preset::Ios13).resolve_current();
            let theme = read_back(&patch, &two_rules(stringify!($widget), stringify!($part)))?;
            for (state, fill) in [
                (WidgetState::NONE, None),
                (WidgetState::HOVER, None),
                (selected, Some(Paint::Solid(RED))),
                (selected | WidgetState::DISABLED, Some(Paint::Solid(RED))),
                (hovered, Some(Paint::Solid(BLUE))),
            ] {
                let before = base.$widget.$part(state);
                assert_eq!(before, PartStyle::default(), "{state:?}");
                let after = theme.$widget.$part(state);
                assert_eq!(after.stated.contains(PartStated::FILL), fill.is_some(), "{state:?}");
                assert_eq!(after.fill, fill.clone().unwrap_or(before.fill.clone()), "{state:?}");
                let size = if fill.is_some() { [Some(3.0), Some(16.0)] } else { [None; 2] };
                assert_eq!(after.min_size, size, "{state:?}");
                let mut parts = theme.$widget.parts(state);
                assert_eq!(parts.$part, after, "{state:?}");
                parts.$part = before;
                assert_eq!(parts, base.$widget.parts(state), "{state:?}");
            }
            Ok(())
        }
    )*};
}

mod later_fields;

parts_are_read_back! {
    /// `slider.thumb_dot`.
    a_slider_s_thumb_dot_is_read_back: slider.thumb_dot, SliderRule;
    /// `slider.container`.
    a_slider_s_container_is_read_back: slider.container, SliderRule;
    /// `combo_box.edit_field`.
    an_editable_combo_box_s_field_is_read_back: combo_box.edit_field, ComboBoxRule;
    /// `combo_box.arrow_button`.
    a_combo_box_s_arrow_button_is_read_back: combo_box.arrow_button, ComboBoxRule;
    /// `combo_box.edit_arrow_button`.
    an_editable_combo_box_s_arrow_button_is_read_back: combo_box.edit_arrow_button, ComboBoxRule;
    /// `combo_box.selection_indicator`.
    a_combo_box_s_selection_indicator_is_read_back: combo_box.selection_indicator, ComboBoxRule;
    /// `splitter.grip`.
    a_splitter_s_grip_is_read_back: splitter.grip, SplitterRule;
    /// `tab.separator`.
    a_tab_s_separator_is_read_back: tab.separator, TabRule;
    /// `segmented_control.indicator`.
    a_segment_s_indicator_is_read_back: segmented_control.indicator, SegmentedControlRule;
    /// `list.selection_indicator`.
    a_list_s_selection_indicator_is_read_back: list.selection_indicator, ListRule;
    /// `sidebar.selection_indicator`.
    a_sidebar_s_selection_indicator_is_read_back: sidebar.selection_indicator, SidebarRule;
    /// `expander.arrow_button`.
    an_expander_s_arrow_button_is_read_back: expander.arrow_button, ExpanderRule;
    /// `input.step_button`.
    an_input_s_step_button_is_read_back: input.step_button, InputRule;
    /// `calendar.day`.
    a_calendar_s_day_is_read_back: calendar.day, CalendarRule;
}

/// A tab bar's line between two tabs, asked with the union of both neighbours' flags: one rule for
/// each of selected and hovered hides it on both sides of such a tab, over the base's line.
#[test]
fn a_tab_s_separator_hides_beside_a_selected_and_a_hovered_tab() -> TestResult {
    let theme = Theme::preset(Preset::Ios13)
        .with_patch(ThemePatch::from_toml(
            "[[widgets.tab.rules]]\nseparator.fill = \"#0000000f\"\n\
             separator.min_size = [1.0, \"none\"]\n\n\
             [[widgets.tab.rules]]\nstates = [\"selected\"]\nseparator.fill = \"none\"\n\n\
             [[widgets.tab.rules]]\nstates = [\"hover\"]\nseparator.fill = \"none\"\n",
        )?)
        .resolve_current();
    let (rest, selected, hovered) = (WidgetState::NONE, WidgetState::SELECTED, WidgetState::HOVER);
    let drawn: Vec<bool> = [
        rest | rest,
        rest | selected,
        selected | rest,
        rest | hovered,
        selected | hovered,
    ]
    .into_iter()
    .map(|both| theme.tab.separator(both).fill != Paint::None)
    .collect();
    assert_eq!(drawn, [true, false, false, false, false]);
    Ok(())
}

/// A row's icon in a combo box's list: stated by a state's rule, it is that part's alone, the
/// list's icon untouched.
#[test]
fn a_combo_box_s_row_icon_is_read_back() -> TestResult {
    let patch = ThemePatch::new().combo_box(
        ComboBoxRule::new()
            .states(WidgetState::SELECTED)
            .item_icon(IconPatch::new().color(RED).size(16.0)),
    );
    let theme = read_back(
        &patch,
        "[[widgets.combo_box.rules]]\nstates = [\"selected\"]\n\
         item_icon = { color = \"#ff0000\", size = 16.0 }\n",
    )?;
    let base = Theme::preset(Preset::Ios13).resolve_current();
    for state in [WidgetState::NONE, WidgetState::SELECTED] {
        assert_eq!(
            base.combo_box.item_icon(state).stated,
            IconStated::default()
        );
        assert_eq!(theme.list.item_icon(state), base.list.item_icon(state));
    }
    assert_eq!(
        theme.combo_box.item_icon(WidgetState::NONE).stated,
        IconStated::default()
    );
    let icon = theme.combo_box.item_icon(WidgetState::SELECTED);
    assert_eq!((icon.color, icon.size), (RED, 16.0));
    assert!(icon.stated.contains(IconStated::COLOR | IconStated::SIZE));
    Ok(())
}

/// A menu's mark and a combo box's row's mark, each stated by a state's rule: that part's alone,
/// neither the other's nor the check box's; without the two parts both would be refused as
/// unknown.
#[test]
fn the_marks_of_a_menu_and_of_a_drop_down_s_row_are_read_back() -> TestResult {
    let base = Theme::preset(Preset::Ios13).resolve_current();
    let mark = IconPatch::new().color(RED).stroke_width(Some(0.85));
    let menu = ThemePatch::new().menu(
        MenuRule::new()
            .states(WidgetState::CHECKED)
            .check(mark.clone()),
    );
    let row = ThemePatch::new().combo_box(
        ComboBoxRule::new()
            .states(WidgetState::CHECKED)
            .item_check(mark),
    );
    for (patch, widget, part, stated) in [
        (menu, "menu", "check", [true, false]),
        (row, "combo_box", "item_check", [false, true]),
    ] {
        let theme = read_back(
            &patch,
            &format!(
                "[[widgets.{widget}.rules]]\nstates = [\"checked\"]\n\
                 {part} = {{ color = \"#ff0000\", stroke_width = 0.85 }}\n"
            ),
        )?;
        let marks = |theme: &ResolvedTheme, state: WidgetState| {
            [theme.menu.check(state), theme.combo_box.item_check(state)]
        };
        for state in [WidgetState::NONE, WidgetState::CHECKED] {
            for mark in marks(&base, state) {
                assert_eq!(mark.stated, IconStated::default());
            }
            for (mark, stated) in marks(&theme, state).iter().zip(stated) {
                let stated = stated && state == WidgetState::CHECKED;
                assert_eq!(mark.stated.contains(IconStated::COLOR), stated, "{part}");
                assert_eq!(mark.stroke_width, stated.then_some(0.85), "{part}");
            }
            assert_eq!(theme.checkbox.parts(state), base.checkbox.parts(state));
        }
    }
    Ok(())
}

/// A calendar's days: today and a day of another month each by its own rule, the day's box and its
/// number; without the variant axis all three days would look alike.
#[test]
fn a_calendar_s_today_and_other_months_are_read_back() -> TestResult {
    let patch = ThemePatch::new()
        .calendar(
            CalendarRule::new()
                .variant(CalendarDay::Today)
                .day(PartPatch::new().fill(Paint::Solid(RED))),
        )
        .calendar(
            CalendarRule::new()
                .variant(CalendarDay::OtherMonth)
                .day_label(TextPatch::new().color(BLUE)),
        );
    let theme = read_back(
        &patch,
        "[[widgets.calendar.rules]]\nvariant = \"today\"\nday.fill = \"#ff0000\"\n\n\
         [[widgets.calendar.rules]]\nvariant = \"other_month\"\nday_label.color = \"#0000ff\"\n",
    )?;
    for (day, filled, lettered) in [
        (CalendarDay::InMonth, false, false),
        (CalendarDay::Today, true, false),
        (CalendarDay::OtherMonth, false, true),
    ] {
        let parts = theme.calendar.parts(day);
        assert_eq!(parts.day.stated.contains(PartStated::FILL), filled);
        assert_eq!(
            parts.day_label.stated.contains(TextStated::COLOR),
            lettered,
            "{day:?}"
        );
    }
    Ok(())
}

/// A calendar's own box on a page: the popup's stays its own, and the other way round.
#[test]
fn a_calendar_s_container_is_read_back() -> TestResult {
    let base = Theme::preset(Preset::Ios13).resolve_current();
    assert_eq!(base.calendar.container, PartStyle::default());
    let patch =
        ThemePatch::new()
            .widget_rules(WidgetPatchMap::new().calendar(
                CalendarPatch::new().container(PartPatch::new().fill(Paint::Solid(RED))),
            ));
    let theme = read_back(&patch, "[widgets.calendar]\ncontainer.fill = \"#ff0000\"\n")?;
    assert_eq!(theme.calendar.container.fill, Paint::Solid(RED));
    assert_eq!(theme.calendar.popup, base.calendar.popup);
    Ok(())
}

/// A dialog's own button: what it states is that part's alone, the button elsewhere as it was.
#[test]
fn a_dialog_s_button_is_read_back() -> TestResult {
    let base = Theme::preset(Preset::Ios13).resolve_current();
    assert_eq!(base.dialog.button, PartStyle::default());
    let patch = ThemePatch::new().widget_rules(
        WidgetPatchMap::new()
            .dialog(DialogPatch::new().button(PartPatch::new().min_size([None, Some(44.0)]))),
    );
    let theme = read_back(
        &patch,
        "[widgets.dialog]\nbutton.min_size = [\"none\", 44.0]\n",
    )?;
    assert_eq!(theme.dialog.button.min_size, [None, Some(44.0)]);
    assert_eq!(
        theme.button.body(WidgetState::NONE),
        base.button.body(WidgetState::NONE)
    );
    Ok(())
}

/// A row divided into no share, a check's negative inset, a row of no button and an opacity above
/// 1 are refused, each at its path.
#[test]
fn the_new_numbers_out_of_range_are_refused() -> TestResult {
    for (file, path) in [
        (
            "[widgets.dialog]\nbutton_row_shares = { equal = { min_shares =0 } }\n",
            "widgets.dialog.button_row_shares.equal.min_shares",
        ),
        (
            "[widgets.dialog]\nbutton_row_max = 0\n",
            "widgets.dialog.button_row_max",
        ),
        (
            "[widgets.combo_box]\nitem_check_placement = { leading = { inset = -1.0, room = 2.0 } }\n",
            "widgets.combo_box.item_check_placement.leading.inset",
        ),
        (
            "[window]\ninactive_content_opacity = 1.5\n",
            "window.inactive_content_opacity",
        ),
    ] {
        assert!(
            invalid(ThemePatch::from_toml(file))?.starts_with(path),
            "{path}"
        );
    }
    Ok(())
}

/// The fill of a dialog's button row: the panel's stays its own.
#[test]
fn a_dialog_s_button_row_is_read_back() -> TestResult {
    let base = Theme::preset(Preset::Ios13).resolve_current();
    assert_eq!(base.dialog.button_row, PartStyle::default());
    let patch = ThemePatch::new().widget_rules(
        WidgetPatchMap::new()
            .dialog(DialogPatch::new().button_row(PartPatch::new().fill(Paint::Solid(RED)))),
    );
    let theme = read_back(&patch, "[widgets.dialog]\nbutton_row.fill = \"#ff0000\"\n")?;
    assert_eq!(theme.dialog.button_row.fill, Paint::Solid(RED));
    assert!(theme.dialog.button_row.stated.contains(PartStated::FILL));
    assert_eq!(theme.dialog.panel, base.dialog.panel);
    Ok(())
}

/// A combo box's own arrow beats `marks.arrow` for that part alone; it is checked as a mark is.
#[test]
fn a_combo_box_s_chevron_shape_is_read_back() -> TestResult {
    let base = Theme::preset(Preset::Ios13).resolve_current();
    assert_eq!(base.combo_box.chevron_shape, None);
    let shape = MarkShape::Lines {
        lines: Arc::from([
            Arc::from([[0.2, 0.4], [0.5, 0.1], [0.8, 0.4]]),
            Arc::from([[0.2, 0.6], [0.5, 0.9], [0.8, 0.6]]),
        ]),
        round: true,
    };
    let patch = ThemePatch::new().widget_rules(
        WidgetPatchMap::new().combo_box(ComboBoxPatch::new().chevron_shape(shape.clone())),
    );
    let theme = read_back(
        &patch,
        "[widgets.combo_box]\nchevron_shape = { lines = [[[0.2, 0.4], [0.5, 0.1], [0.8, 0.4]], \
         [[0.2, 0.6], [0.5, 0.9], [0.8, 0.6]]], round = true }\n",
    )?;
    assert_eq!(theme.combo_box.chevron_shape, Some(shape));
    assert_eq!(theme.marks.arrow, base.marks.arrow);
    assert!(
        invalid(ThemePatch::from_toml(
            "[widgets.combo_box]\nchevron_shape = { lines = [[[0.2, inf]]], round = true }\n",
        ))?
        .starts_with("widgets.combo_box.chevron_shape")
    );
    Ok(())
}

/// An expander's own arrow beats `marks.arrow` for that part alone; it is checked as a mark is.
#[test]
fn an_expander_s_arrow_shape_is_read_back() -> TestResult {
    let base = Theme::preset(Preset::Ios13).resolve_current();
    assert_eq!(base.expander.arrow_shape, None);
    let shape = MarkShape::Lines {
        lines: Arc::from([Arc::from([[0.3, 0.4], [0.5, 0.6], [0.7, 0.4]])]),
        round: true,
    };
    let patch = ThemePatch::new().widget_rules(
        WidgetPatchMap::new().expander(ExpanderPatch::new().arrow_shape(shape.clone())),
    );
    let theme = read_back(
        &patch,
        "[widgets.expander]\narrow_shape = { lines = [[[0.3, 0.4], [0.5, 0.6], [0.7, 0.4]]], \
         round = true }\n",
    )?;
    assert_eq!(theme.expander.arrow_shape, Some(shape));
    assert_eq!(theme.marks.arrow, base.marks.arrow);
    assert_eq!(theme.combo_box.chevron_shape, None);
    assert!(
        invalid(ThemePatch::from_toml(
            "[widgets.expander]\narrow_shape = { lines = [[[0.3, inf]]], round = true }\n",
        ))?
        .starts_with("widgets.expander.arrow_shape")
    );
    Ok(())
}

/// A menu's own check mark and submenu arrow beat `marks.check` and `marks.arrow` for the menu
/// alone, each without the other; they are checked as marks are.
#[test]
fn a_menu_s_own_marks_are_read_back() -> TestResult {
    let base = Theme::preset(Preset::Ios13).resolve_current();
    assert_eq!(base.menu.check_shape, None);
    assert_eq!(base.menu.submenu_arrow_shape, None);
    let shape = MarkShape::Lines {
        lines: Arc::from([Arc::from([[0.2, 0.5], [0.4, 0.7], [0.8, 0.3]])]),
        round: true,
    };
    let lines = "{ lines = [[[0.2, 0.5], [0.4, 0.7], [0.8, 0.3]]], round = true }";
    let check = MenuPatch::new().check_shape(shape.clone());
    let arrow = MenuPatch::new().submenu_arrow_shape(shape.clone());
    for (patch, field, [check, arrow]) in [
        (check, "check_shape", [Some(shape.clone()), None]),
        (arrow, "submenu_arrow_shape", [None, Some(shape)]),
    ] {
        let patch = ThemePatch::new().widget_rules(WidgetPatchMap::new().menu(patch));
        let theme = read_back(&patch, &format!("[widgets.menu]\n{field} = {lines}\n"))?;
        assert_eq!(theme.menu.check_shape, check, "{field}");
        assert_eq!(theme.menu.submenu_arrow_shape, arrow, "{field}");
        assert_eq!(theme.marks, base.marks, "{field}");
        let wrong =
            format!("[widgets.menu]\n{field} = {{ lines = [[[0.3, inf]]], round = true }}\n");
        assert!(
            invalid(ThemePatch::from_toml(&wrong))?.starts_with(&format!("widgets.menu.{field}"))
        );
    }
    Ok(())
}

/// A ring of WinUI's shape round a whole control, with GTK's time-out and its 200 ms: test
/// inputs.
fn container_ring() -> FocusIndicator {
    let mut ring = FocusIndicator::new(
        FocusKind::Ring,
        Stroke::uniform(2.0, RED),
        Stroke::uniform(1.0, GREEN),
        1.0,
        Some(Corners::uniform(4.0)),
        None,
    );
    ring.offset_sides = Some(5.0);
    ring.returns_with_window = Some(false);
    ring.kept_at_press = Some(true);
    ring.timeout_ms = Some(3000);
    ring.transition = Some(Transition {
        duration_ms: 200,
        delay_ms: 0,
        timing: Timing::CubicBezier(0.25, 0.5, 0.5, 1.0),
    });
    ring.exit_transition = Some(Transition {
        duration_ms: 0,
        delay_ms: 0,
        timing: Timing::Linear,
    });
    ring.travel = Some(FocusTravel::new(4.0, 6.0));
    ring
}

const CONTAINER_RING: &str = "states = [\"focus_visible\"]\n\
     container.focus = { kind = \"ring\", stroke = { width = 2.0, color = \"#ff0000\" }, \
     inner_stroke = { width = 1.0, color = \"#00ff00\" }, offset = 1.0, offset_sides = 5.0, \
     corners = 4.0, returns_with_window = false, kept_at_press = true, timeout_ms = 3000, \
     transition = { duration_ms = 200, delay_ms = 0, \
     timing = { cubic_bezier = [0.25, 0.5, 0.5, 1.0] } }, \
     exit_transition = { duration_ms = 0, delay_ms = 0, timing = \"linear\" }, \
     travel = { outer = 4.0, inner = 6.0 } }\n";

/// A ring on a check box's and a radio button's container, its offset at the sides and its
/// time-out: stated by the state rule alone, and only on the container.
#[test]
fn a_container_ring_is_read_back() -> TestResult {
    let part = || PartPatch::new().focus(Some(Arc::new(container_ring())));
    let patch = ThemePatch::new()
        .checkbox(
            CheckboxRule::new()
                .states(WidgetState::FOCUS_VISIBLE)
                .container(part()),
        )
        .radio(
            RadioRule::new()
                .states(WidgetState::FOCUS_VISIBLE)
                .container(part()),
        );
    let theme = read_back(
        &patch,
        &format!(
            "[[widgets.checkbox.rules]]\n{CONTAINER_RING}\n[[widgets.radio.rules]]\n{CONTAINER_RING}"
        ),
    )?;
    let base = Theme::preset(Preset::Ios13).resolve_current();
    for (theme, ring) in [(&base, None), (&theme, Some(container_ring()))] {
        for part in [
            theme.checkbox.container(WidgetState::FOCUS_VISIBLE),
            theme.radio.container(WidgetState::FOCUS_VISIBLE),
        ] {
            assert_eq!(part.focus.as_deref(), ring.as_ref());
        }
    }
    for part in [
        theme.checkbox.container(WidgetState::FOCUSED),
        theme.checkbox.container(WidgetState::NONE),
        theme.radio.container(WidgetState::FOCUSED),
        theme.radio.container(WidgetState::NONE),
    ] {
        assert_eq!(part.focus, None);
    }
    assert_eq!(
        theme.checkbox.indicator(WidgetState::FOCUS_VISIBLE),
        base.checkbox.indicator(WidgetState::FOCUS_VISIBLE)
    );
    Ok(())
}

/// An indicator that states no offset at the sides, no time-out and no transition is written
/// without them, and a file without them reads as unstated.
#[test]
fn an_indicator_without_a_time_out_is_written_without_one() -> TestResult {
    let ring = FocusIndicator::new(
        FocusKind::Ring,
        Stroke::uniform(2.0, RED),
        Stroke::None,
        1.0,
        None,
        None,
    );
    assert_eq!(
        (ring.offset_sides, ring.timeout_ms, ring.transition),
        (None, None, None)
    );
    let patch = ThemePatch::new()
        .checkbox(CheckboxRule::new().container(PartPatch::new().focus(Some(Arc::new(ring)))));
    let written = toml::to_string(&patch)?;
    assert!(!written.contains("timeout_ms"), "{written}");
    assert!(!written.contains("offset_sides"), "{written}");
    assert!(!written.contains("transition"), "{written}");
    assert!(!written.contains("travel"), "{written}");
    assert!(!written.contains("returns_with_window"), "{written}");
    assert!(!written.contains("kept_at_press"), "{written}");
    assert_eq!(ThemePatch::from_toml(&written)?, patch);
    Ok(())
}

/// The ring's offset at the sides is a number, its time-out a whole one that is not negative; the
/// stroke's alignment changes nothing of what is read.
#[test]
fn an_indicator_s_new_fields_are_checked() -> TestResult {
    let focus = |rest: &str| {
        format!(
            "[[widgets.radio.rules]]\ncontainer.focus = {{ kind = \"ring\", stroke = {{ width = \
             2.0, color = \"#ff0000\", align = \"center\" }}, inner_stroke = \"none\", offset = \
             1.0{rest} }}"
        )
    };
    assert_eq!(
        invalid(ThemePatch::from_toml(&focus(", offset_sides = inf")))?,
        "widgets.radio.rules[0].container.focus.offset_sides"
    );
    assert_eq!(
        invalid(ThemePatch::from_toml(&focus(
            ", transition = { duration_ms = 200, delay_ms = 0, timing = { cubic_bezier = [0.2, \
             inf, 0.5, 1.0] } }"
        )))?,
        "widgets.radio.rules[0].container.focus.transition.timing"
    );
    assert_eq!(
        invalid(ThemePatch::from_toml(&focus(
            ", exit_transition = { duration_ms = 200, delay_ms = 0, timing = { cubic_bezier = \
             [0.2, inf, 0.5, 1.0] } }"
        )))?,
        "widgets.radio.rules[0].container.focus.exit_transition.timing"
    );
    for (travel, edge) in [
        ("{ outer = inf, inner = 0.0 }", "outer"),
        ("{ outer = 4.0, inner = -1.0 }", "inner"),
    ] {
        assert_eq!(
            invalid(ThemePatch::from_toml(&focus(&format!(
                ", travel = {travel}"
            ))))?,
            format!("widgets.radio.rules[0].container.focus.travel.{edge}")
        );
    }
    for refused in [
        ", timeout_ms = -1",
        ", timeout_ms = 2.5",
        ", timeout = 3",
        ", travel = { outer = 4.0 }",
    ] {
        assert!(ThemePatch::from_toml(&focus(refused)).is_err(), "{refused}");
    }
    let theme = Theme::preset(Preset::Ios13)
        .with_patch(ThemePatch::from_toml(&focus(""))?)
        .resolve_current();
    let ring = theme
        .radio
        .container(WidgetState::NONE)
        .focus
        .ok_or("no ring")?;
    assert_eq!(
        ring.stroke,
        Stroke::Uniform {
            width: 2.0,
            color: RED,
            align: StrokeAlign::Center
        }
    );
    Ok(())
}

/// A patched ring whose offset at the sides is no number is dropped, the base's kept.
#[test]
fn an_indicator_of_no_finite_side_offset_is_dropped() {
    let mut ring = container_ring();
    ring.offset_sides = Some(f32::NAN);
    let patch = ThemePatch::new()
        .radio(RadioRule::new().container(PartPatch::new().focus(Some(Arc::new(ring)))));
    assert!(patch.validate().is_err());
    let theme = Theme::preset(Preset::Ios13)
        .with_patch(patch)
        .resolve_current();
    assert_eq!(theme.radio.container(WidgetState::NONE).focus, None);
}

a_field_is_read_back! {
    /// `caret.fade_ms`; another section's time alone states none.
    the_caret_s_fade_is_read_back:
    caret.fade_ms = 300;
    ThemePatch::new().caret(CaretPatch::new().fade_ms(300));
    "[caret]\nfade_ms = 300\n";
    "[timings]\ntooltip_linger_ms = 300\n"
}

a_field_is_read_back! {
    /// `splitter.grab_width`; the handle's own width states none.
    a_splitter_s_grab_width_is_read_back:
    splitter.grab_width = 13.0;
    ThemePatch::new()
        .widget_rules(WidgetPatchMap::new().splitter(SplitterPatch::new().grab_width(13.0)));
    "[widgets.splitter]\ngrab_width = 13.0\n";
    "[widgets.splitter]\ndivider_width = 13.0\n"
}

a_field_is_read_back! {
    /// `scrollbar.track_painted_width`; the weight of the handle's line states none.
    a_groove_s_painted_width_is_read_back:
    scrollbar.track_painted_width = 8.0;
    ThemePatch::new()
        .widget_rules(WidgetPatchMap::new().scrollbar(ScrollbarPatch::new().track_painted_width(8.0)));
    "[widgets.scrollbar]\ntrack_painted_width = 8.0\n";
    "[widgets.scrollbar]\nidle_line_weight = 0.5\n"
}

a_field_is_read_back! {
    /// `dialog.entrance_scale`; the entrance's distance states none.
    a_dialog_s_entrance_scale_is_read_back:
    dialog.entrance_scale = 0.9;
    ThemePatch::new()
        .widget_rules(WidgetPatchMap::new().dialog(DialogPatch::new().entrance_scale(0.9)));
    "[widgets.dialog]\nentrance_scale = 0.9\n";
    "[widgets.dialog]\nentrance_distance = 9.0\n"
}

a_field_is_read_back! {
    /// `dialog.entrance_fade_transition`; the entrance's own transition states none.
    a_dialog_s_fade_is_read_back:
    dialog.entrance_fade_transition = Transition {
        duration_ms: 133,
        delay_ms: 0,
        timing: Timing::Linear,
    };
    ThemePatch::new().widget_rules(WidgetPatchMap::new().dialog(
        DialogPatch::new().entrance_fade_transition(Transition {
            duration_ms: 133,
            delay_ms: 0,
            timing: Timing::Linear,
        }),
    ));
    "[widgets.dialog]\nentrance_fade_transition = { duration_ms = 133, delay_ms = 0, timing = \"linear\" }\n";
    "[widgets.dialog]\nentrance_transition = { duration_ms = 133, delay_ms = 0, timing = \"linear\" }\n"
}

a_field_is_read_back! {
    /// `popover.entrance_scale`, which may be 0; the exit's transition states none.
    a_popover_s_entrance_scale_is_read_back:
    popover.entrance_scale = 0.0;
    ThemePatch::new()
        .widget_rules(WidgetPatchMap::new().popover(PopoverPatch::new().entrance_scale(0.0)));
    "[widgets.popover]\nentrance_scale = 0.0\n";
    "[widgets.popover]\nexit_transition = { duration_ms = 133, delay_ms = 0, timing = \"linear\" }\n"
}

a_field_is_read_back! {
    /// `dialog.area_line_placement`; the line itself states none.
    a_dialog_s_line_s_place_is_read_back:
    dialog.area_line_placement = crate::DialogAreaLinePlacement::FooterOverMore;
    ThemePatch::new().widget_rules(WidgetPatchMap::new().dialog(
        DialogPatch::new().area_line_placement(crate::DialogAreaLinePlacement::FooterOverMore),
    ));
    "[widgets.dialog]\narea_line_placement = \"footer_over_more\"\n";
    "[widgets.dialog]\narea_line = { width = 1.0, color = \"#00ff00\" }\n"
}

a_field_is_read_back! {
    /// `dialog.area_line_placement`, above the footer always; the line itself states none.
    a_dialog_s_standing_line_s_place_is_read_back:
    dialog.area_line_placement = crate::DialogAreaLinePlacement::FooterAlways;
    ThemePatch::new().widget_rules(WidgetPatchMap::new().dialog(
        DialogPatch::new().area_line_placement(crate::DialogAreaLinePlacement::FooterAlways),
    ));
    "[widgets.dialog]\narea_line_placement = \"footer_always\"\n";
    "[widgets.dialog]\narea_line = { width = 1.0, color = \"#00ff00\" }\n"
}

a_field_is_read_back! {
    /// `timings.tooltip_reshow_from`; the next tooltip's delay states none.
    a_reshow_window_s_start_is_read_back:
    timings.tooltip_reshow_from = crate::TooltipReshowFrom::Closed;
    ThemePatch::new()
        .timings(TimingsPatch::new().tooltip_reshow_from(crate::TooltipReshowFrom::Closed));
    "[timings]\ntooltip_reshow_from = \"closed\"\n";
    "[timings]\ntooltip_reshow_delay_ms = 30\n"
}

a_field_is_read_back! {
    /// `tooltip.dismissal`, GTK's; a tooltip that does not glide states none.
    gtk_s_rule_for_a_tooltip_is_read_back:
    tooltip.dismissal = crate::TooltipDismissal::GtkTooltip;
    ThemePatch::new().widget_rules(
        WidgetPatchMap::new()
            .tooltip(TooltipPatch::new().dismissal(crate::TooltipDismissal::GtkTooltip)),
    );
    "[widgets.tooltip]\ndismissal = \"gtk_tooltip\"\n";
    "[widgets.tooltip]\nglides = false\n"
}

a_field_is_read_back! {
    /// `tooltip.dismissal`, WinUI's; a tooltip that does not glide states none.
    win_ui_s_rule_for_a_tooltip_is_read_back:
    tooltip.dismissal = crate::TooltipDismissal::WinUiToolTip;
    ThemePatch::new().widget_rules(
        WidgetPatchMap::new()
            .tooltip(TooltipPatch::new().dismissal(crate::TooltipDismissal::WinUiToolTip)),
    );
    "[widgets.tooltip]\ndismissal = \"win_ui_tool_tip\"\n";
    "[widgets.tooltip]\nglides = false\n"
}

a_field_is_read_back! {
    /// `list.takes_focus_at_press`, a stated `false` included.
    a_list_s_focus_at_a_press_is_read_back:
    list.takes_focus_at_press = false;
    ThemePatch::new()
        .widget_rules(WidgetPatchMap::new().list(ListPatch::new().takes_focus_at_press(false)));
    "[widgets.list]\ntakes_focus_at_press = false\n";
    "[widgets.list]\nalternate_rows = false\n"
}

a_field_is_read_back! {
    /// `list.selects_at_press`, a stated `false` included; the focus at a
    /// press states none.
    a_list_s_selection_at_a_press_is_read_back:
    list.selects_at_press = false;
    ThemePatch::new()
        .widget_rules(WidgetPatchMap::new().list(ListPatch::new().selects_at_press(false)));
    "[widgets.list]\nselects_at_press = false\n";
    "[widgets.list]\ntakes_focus_at_press = false\n"
}

a_field_is_read_back! {
    /// `sidebar.selects_at_press`, a stated `false` included; a list's states
    /// none for the sidebar.
    a_sidebar_s_selection_at_a_press_is_read_back:
    sidebar.selects_at_press = false;
    ThemePatch::new()
        .widget_rules(WidgetPatchMap::new().sidebar(SidebarPatch::new().selects_at_press(false)));
    "[widgets.sidebar]\nselects_at_press = false\n";
    "[widgets.list]\nselects_at_press = false\n"
}

a_field_is_read_back! {
    /// `combo_box.item_icon_text_gap`; the list's gap states none.
    a_combo_box_s_icon_gap_is_read_back:
    combo_box.item_icon_text_gap = 6.0;
    ThemePatch::new().widget_rules(
        WidgetPatchMap::new().combo_box(ComboBoxPatch::new().item_icon_text_gap(6.0)),
    );
    "[widgets.combo_box]\nitem_icon_text_gap = 6.0\n";
    "[widgets.list]\nicon_text_gap = 6.0\n"
}

a_field_is_read_back! {
    /// `combo_box.item_icon_room`; the list's room states none.
    a_combo_box_s_icon_room_is_read_back:
    combo_box.item_icon_room = 2.0;
    ThemePatch::new()
        .widget_rules(WidgetPatchMap::new().combo_box(ComboBoxPatch::new().item_icon_room(2.0)));
    "[widgets.combo_box]\nitem_icon_room = 2.0\n";
    "[widgets.list]\nicon_room = 2.0\n"
}

a_field_is_read_back! {
    /// `typography.mnemonic_delay_ms`; the mode alone states none.
    the_mnemonics_delay_is_read_back:
    typography.mnemonic_delay_ms = 300;
    ThemePatch::new().mnemonic_delay_ms(300);
    "[typography]\nmnemonic_delay_ms = 300\n";
    "[typography]\nmnemonic_underline = \"while_alt_held\"\n"
}

a_field_is_read_back! {
    /// `MnemonicUnderline::NoMnemonics`; the delay alone states no mode.
    a_theme_without_mnemonics_is_read_back:
    typography.mnemonic_underline = MnemonicUnderline::NoMnemonics;
    ThemePatch::new().mnemonic_underline(MnemonicUnderline::NoMnemonics);
    "[typography]\nmnemonic_underline = \"no_mnemonics\"\n";
    "[typography]\nmnemonic_delay_ms = 300\n"
}

a_field_is_read_back! {
    /// `timings.drag_rule`; a long press alone states none.
    the_drag_rule_is_read_back:
    timings.drag_rule = DragRule::PerAxis;
    ThemePatch::new().timings(TimingsPatch::new().drag_rule(DragRule::PerAxis));
    "[timings]\ndrag_rule = \"per_axis\"\n";
    "[timings]\nlong_press_clicks = true\n"
}

a_field_is_read_back! {
    /// `window.title_align`; a group box's title states none.
    the_window_title_s_place_is_read_back:
    window.title_align = TitleAlign::Center;
    ThemePatch::new().window(WindowPatch::new().title_align(TitleAlign::Center));
    "[window]\ntitle_align = \"center\"\n";
    "[widgets.group_box]\ntitle_align = \"start\"\n"
}

a_field_is_read_back! {
    /// `toolbar.button_focus`; the room beside a label states none.
    a_toolbar_button_s_focus_is_read_back:
    toolbar.button_focus = ToolbarButtonFocus::TabAndClick;
    ThemePatch::new().widget_rules(
        WidgetPatchMap::new().toolbar(ToolbarPatch::new().button_focus(ToolbarButtonFocus::TabAndClick)),
    );
    "[widgets.toolbar]\nbutton_focus = \"tab_and_click\"\n";
    "[widgets.toolbar]\nbutton_label_spaces = 3.0\n"
}

a_field_is_read_back! {
    /// `input.step_buttons` in a row; the text's box alone states none.
    a_number_field_s_step_buttons_are_read_back:
    input.step_buttons = StepButtons::Row { inset: 0.0, button_width: 33.0, button_height: 34.0 };
    ThemePatch::new().widget_rules(WidgetPatchMap::new().input(
        InputPatch::new().step_buttons(StepButtons::Row {
            inset: 0.0,
            button_width: 33.0,
            button_height: 34.0,
        }),
    ));
    "[widgets.input]\nstep_buttons = { row = { inset = 0.0, button_width = 33.0, \
     button_height = 34.0 } }\n";
    "[widgets.input]\ntext_box_height = 21.0\n"
}

a_field_is_read_back! {
    /// `dialog.button_row_shares` in equal shares; the stacking alone states none.
    a_dialog_s_equal_shares_are_read_back:
    dialog.button_row_shares = DialogButtonShares::Equal { min_shares: 2 };
    ThemePatch::new().widget_rules(WidgetPatchMap::new().dialog(
        DialogPatch::new().button_row_shares(DialogButtonShares::Equal { min_shares: 2 }),
    ));
    "[widgets.dialog]\nbutton_row_shares = { equal = { min_shares =2 } }\n";
    "[widgets.dialog]\nbutton_row_stacks = true\n"
}

a_field_is_read_back! {
    /// `dialog.button_row_max`; the stacking alone states none.
    a_dialog_s_most_buttons_in_a_row_are_read_back:
    dialog.button_row_max = 2;
    ThemePatch::new()
        .widget_rules(WidgetPatchMap::new().dialog(DialogPatch::new().button_row_max(2)));
    "[widgets.dialog]\nbutton_row_max = 2\n";
    "[widgets.dialog]\nbutton_row_stacks = true\n"
}

a_field_is_read_back! {
    /// `dialog.button_stack_gap`; the row's gap states none.
    a_dialog_s_stack_gap_is_read_back:
    dialog.button_stack_gap = 6.0;
    ThemePatch::new()
        .widget_rules(WidgetPatchMap::new().dialog(DialogPatch::new().button_stack_gap(6.0)));
    "[widgets.dialog]\nbutton_stack_gap = 6.0\n";
    "[widgets.dialog]\nbutton_gap = 6.0\n"
}

a_field_is_read_back! {
    /// `dialog.text_align`; the buttons' place states none.
    a_dialog_s_text_align_is_read_back:
    dialog.text_align = DialogTextAlign::StartWithBody;
    ThemePatch::new().widget_rules(
        WidgetPatchMap::new()
            .dialog(DialogPatch::new().text_align(DialogTextAlign::StartWithBody)),
    );
    "[widgets.dialog]\ntext_align = \"start_with_body\"\n";
    "[widgets.dialog]\nbutton_align = \"center\"\n"
}

a_field_is_read_back! {
    /// `combo_box.item_check_placement` in a column; the menu's column states none.
    a_row_s_check_column_is_read_back:
    combo_box.item_check_placement = RowCheckPlacement::Leading { inset: 10.0, room: 14.0 };
    ThemePatch::new().widget_rules(WidgetPatchMap::new().combo_box(
        ComboBoxPatch::new()
            .item_check_placement(RowCheckPlacement::Leading { inset: 10.0, room: 14.0 }),
    ));
    "[widgets.combo_box]\nitem_check_placement = { leading = { inset = 10.0, room = 14.0 } }\n";
    "[widgets.menu]\ncheck_column = [10.0, 14.0]\n"
}

a_field_is_read_back! {
    /// `combo_box.item_check_placement` at the row's end; the row limit states none.
    a_row_s_trailing_check_is_read_back:
    combo_box.item_check_placement = RowCheckPlacement::Trailing;
    ThemePatch::new().widget_rules(
        WidgetPatchMap::new()
            .combo_box(ComboBoxPatch::new().item_check_placement(RowCheckPlacement::Trailing)),
    );
    "[widgets.combo_box]\nitem_check_placement = \"trailing\"\n";
    "[widgets.combo_box]\nmax_rows = 5\n"
}

a_field_is_read_back! {
    /// `message.label_align`; a group box's title states none.
    a_message_s_label_align_is_read_back:
    message.label_align = TitleAlign::Center;
    ThemePatch::new()
        .widget_rules(WidgetPatchMap::new().message(MessagePatch::new().label_align(TitleAlign::Center)));
    "[widgets.message]\nlabel_align = \"center\"\n";
    "[widgets.group_box]\ntitle_align = \"center\"\n"
}

a_field_is_read_back! {
    /// `window.inactive_content_opacity`; the title's place states none.
    the_opacity_of_an_inactive_window_s_content_is_read_back:
    window.inactive_content_opacity = 0.5;
    ThemePatch::new().window(WindowPatch::new().inactive_content_opacity(0.5));
    "[window]\ninactive_content_opacity = 0.5\n";
    "[window]\ntitle_align = \"center\"\n"
}

a_field_is_read_back! {
    /// `scrollbar.reveal`; the overlay mode alone states none.
    what_shows_a_hidden_scroll_bar_is_read_back:
    scrollbar.reveal = ScrollbarReveal::ScrollOrPointer;
    ThemePatch::new().widget_rules(
        WidgetPatchMap::new()
            .scrollbar(ScrollbarPatch::new().reveal(ScrollbarReveal::ScrollOrPointer)),
    );
    "[widgets.scrollbar]\nreveal = \"scroll_or_pointer\"\n";
    "[widgets.scrollbar]\noverlay_mode = true\n"
}

a_field_is_read_back! {
    /// `spinner.max_diameter`; the least diameter states none.
    a_spinner_s_greatest_diameter_is_read_back:
    spinner.max_diameter = 64.0;
    ThemePatch::new()
        .widget_rules(WidgetPatchMap::new().spinner(SpinnerPatch::new().max_diameter(64.0)));
    "[widgets.spinner]\nmax_diameter = 64.0\n";
    "[widgets.spinner]\nmin_diameter = 16.0\n"
}

a_field_is_read_back! {
    /// `spinner.diameters`; the greatest diameter states none.
    a_spinner_s_diameters_at_the_control_sizes_are_read_back:
    spinner.diameters = SpinnerDiameters::new(10.0, 16.0, 40.0);
    ThemePatch::new().widget_rules(
        WidgetPatchMap::new()
            .spinner(SpinnerPatch::new().diameters(SpinnerDiameters::new(10.0, 16.0, 40.0))),
    );
    "[widgets.spinner]\ndiameters = { mini = 10.0, small = 16.0, large = 40.0 }\n";
    "[widgets.spinner]\nmax_diameter = 64.0\n"
}

/// A spinner's diameter at a control size: the regular one's its own, another's only where stated,
/// the extra large one the regular one's where the theme states the others alone.
#[test]
fn a_spinner_s_diameter_at_a_control_size_is_the_stated_one() {
    let mut spinner = Theme::preset(Preset::Ios13).resolve_current().spinner;
    spinner.diameter = 24.0;
    let drawn = |spinner: &SpinnerWidget| {
        [
            ControlSize::Mini,
            ControlSize::Small,
            ControlSize::Regular,
            ControlSize::Large,
            ControlSize::ExtraLarge,
        ]
        .map(|size| spinner.diameter_at(size))
    };
    assert_eq!(drawn(&spinner), [None, None, Some(24.0), None, None]);
    let mut sizes = SpinnerDiameters::new(10.0, 16.0, 40.0);
    spinner.diameters = Some(sizes);
    assert_eq!(drawn(&spinner), [10.0, 16.0, 24.0, 40.0, 24.0].map(Some));
    sizes.extra_large = Some(48.0);
    spinner.diameters = Some(sizes);
    assert_eq!(drawn(&spinner), [10.0, 16.0, 24.0, 40.0, 48.0].map(Some));
}

/// A diameter at a control size that is no size is refused at its own path.
#[test]
fn a_spinner_s_diameter_that_is_no_size_is_refused() -> TestResult {
    for (size, sizes) in [
        ("mini", "mini = -1.0, small = 1.0, large = 1.0"),
        ("small", "mini = 1.0, small = inf, large = 1.0"),
        ("large", "mini = 1.0, small = 1.0, large = -1.0"),
        (
            "extra_large",
            "mini = 1.0, small = 1.0, large = 1.0, extra_large = -1.0",
        ),
    ] {
        let file = format!("[widgets.spinner]\ndiameters = {{ {sizes} }}");
        assert_eq!(
            invalid(ThemePatch::from_toml(&file))?,
            format!("widgets.spinner.diameters.{size}")
        );
    }
    Ok(())
}

a_field_is_read_back! {
    /// `spinner.stroke_scales`; the greatest diameter states none.
    a_spinner_s_scaled_stroke_is_read_back:
    spinner.stroke_scales = true;
    ThemePatch::new()
        .widget_rules(WidgetPatchMap::new().spinner(SpinnerPatch::new().stroke_scales(true)));
    "[widgets.spinner]\nstroke_scales = true\n";
    "[widgets.spinner]\nmax_diameter = 64.0\n"
}

/// A spinner's stroke at another diameter: in proportion where the theme says so, its own width
/// elsewhere and where the diameter it is stated at is 0, which divides nothing.
#[test]
fn a_spinner_s_stroke_follows_its_diameter_where_stated() {
    let mut spinner = Theme::preset(Preset::Ios13).resolve_current().spinner;
    (spinner.diameter, spinner.stroke_width) = (16.0, 2.0);
    for (scales, want) in [(None, 2.0), (Some(false), 2.0), (Some(true), 8.0)] {
        spinner.stroke_scales = scales;
        assert_eq!(spinner.stroke_at(64.0), want, "{scales:?}");
    }
    spinner.diameter = 0.0;
    assert_eq!(spinner.stroke_at(64.0), 2.0);
}

a_field_is_read_back! {
    /// `text_area.caret_typing`; the line field's states none.
    a_text_area_s_caret_typing_is_read_back:
    text_area.caret_typing = CaretTyping::RestartsAtKey;
    ThemePatch::new().widget_rules(
        WidgetPatchMap::new()
            .text_area(InputPatch::new().caret_typing(CaretTyping::RestartsAtKey)),
    );
    "[widgets.text_area]\ncaret_typing = \"restarts_at_key\"\n";
    "[widgets.input]\ncaret_typing = \"unaffected\"\n"
}

a_field_is_read_back! {
    /// `CaretTyping::Unaffected`; a mask's character states no caret.
    a_caret_typing_leaves_alone_is_read_back:
    input.caret_typing = CaretTyping::Unaffected;
    ThemePatch::new().widget_rules(
        WidgetPatchMap::new().input(InputPatch::new().caret_typing(CaretTyping::Unaffected)),
    );
    "[widgets.input]\ncaret_typing = \"unaffected\"\n";
    "[widgets.input]\npassword_mask = \"*\"\n"
}

/// `sidebar.width` in its two forms, the part of the window with a greatest width and without.
#[test]
fn a_sidebar_s_width_is_read_back() -> TestResult {
    let base = Theme::preset(Preset::Ios13).resolve_current();
    assert_eq!(base.sidebar.width, None);
    let fraction = |max| SidebarWidth::Fraction {
        of_window: 0.25,
        min: 180.0,
        max,
    };
    for (width, file) in [
        (SidebarWidth::Fixed(320.0), "{ fixed = 320.0 }"),
        (
            fraction(Some(280.0)),
            "{ fraction = { of_window = 0.25, min = 180.0, max = 280.0 } }",
        ),
        (
            fraction(None),
            "{ fraction = { of_window = 0.25, min = 180.0 } }",
        ),
    ] {
        let sidebar = SidebarPatch::new().width(width);
        let patch = ThemePatch::new().widget_rules(WidgetPatchMap::new().sidebar(sidebar));
        let theme = read_back(&patch, &format!("[widgets.sidebar]\nwidth = {file}\n"))?;
        assert_eq!(theme.sidebar.width, Some(width));
    }
    Ok(())
}

a_field_is_read_back! {
    /// `spinner.ring_color`; the arc's own colour states none.
    a_spinner_s_ring_is_read_back:
    spinner.ring_color = GREEN;
    ThemePatch::new()
        .widget_rules(WidgetPatchMap::new().spinner(SpinnerPatch::new().ring_color(GREEN)));
    "[widgets.spinner]\nring_color = \"#00ff00\"\n";
    "[widgets.spinner]\ncolor = \"#00ff00\"\n"
}

a_field_is_read_back! {
    /// `spinner.ignores_motion`; the busy bar's own states none.
    a_spinner_that_ignores_motion_is_read_back:
    spinner.ignores_motion = true;
    ThemePatch::new()
        .widget_rules(WidgetPatchMap::new().spinner(SpinnerPatch::new().ignores_motion(true)));
    "[widgets.spinner]\nignores_motion = true\n";
    "[widgets.progress_bar]\nindeterminate_ignores_motion = true\n"
}

a_field_is_read_back! {
    /// `spinner.arc_motion`; the period alone states none.
    a_spinner_s_arc_motion_is_read_back:
    spinner.arc_motion = ArcMotion::new(0.0, 180.0, 1000, 1000, 0, ArcTurns::Middle);
    ThemePatch::new().widget_rules(WidgetPatchMap::new().spinner(
        SpinnerPatch::new()
            .arc_motion(ArcMotion::new(0.0, 180.0, 1000, 1000, 0, ArcTurns::Middle)),
    ));
    "[widgets.spinner]\narc_motion = { min_degrees = 0.0, max_degrees = 180.0, \
     grow_ms = 1000, shrink_ms = 1000, rest_ms = 0, turns = \"middle\" }\n";
    "[widgets.spinner]\nperiod_ms = 667\n"
}

a_field_is_read_back! {
    /// `spinner.period_ms` of a part of a millisecond (windows.md E71: 2000 / 3); the room alone
    /// states none.
    a_spinner_s_period_is_read_back:
    spinner.period_ms = 666.666_7;
    ThemePatch::new()
        .widget_rules(WidgetPatchMap::new().spinner(SpinnerPatch::new().period_ms(666.666_7)));
    "[widgets.spinner]\nperiod_ms = 666.6667\n";
    "[widgets.spinner]\nroom = 20.0\n"
}

a_field_is_read_back! {
    /// `progress_bar.label_layout` above the bar; the gap alone states none.
    a_progress_label_above_the_bar_is_read_back:
    progress_bar.label_layout = ProgressLabelLayout::GtkProgressBar;
    ThemePatch::new().widget_rules(WidgetPatchMap::new().progress_bar(
        ProgressBarPatch::new().label_layout(ProgressLabelLayout::GtkProgressBar),
    ));
    "[widgets.progress_bar]\nlabel_layout = \"gtk_progress_bar\"\n";
    "[widgets.progress_bar]\nlabel_gap = 6.0\n"
}

/// The wheel of spokes with its kind.
#[test]
fn a_spinner_s_spokes_are_read_back() -> TestResult {
    let base = Theme::preset(Preset::Ios13).resolve_current();
    assert_eq!((&base.spinner.spokes, base.spinner.kind), (&None, None));
    let spokes = SpinnerSpokes::new(0.3, 0.125, [0.5, 0.25, 0.0]);
    let patch = ThemePatch::new().widget_rules(
        WidgetPatchMap::new().spinner(
            SpinnerPatch::new()
                .kind(SpinnerKind::Spokes)
                .spokes(spokes.clone()),
        ),
    );
    let theme = read_back(
        &patch,
        "[widgets.spinner]\nkind = \"spokes\"\n\
         spokes = { length = 0.3, width = 0.125, opacities = [0.5, 0.25, 0.0] }\n",
    )?;
    assert_eq!(theme.spinner.kind, Some(SpinnerKind::Spokes));
    assert_eq!(theme.spinner.spokes, Some(spokes));
    Ok(())
}

/// A busy bar's motion in its three forms, over a base that states none.
#[test]
fn a_busy_bar_s_motion_is_read_back() -> TestResult {
    let base = Theme::preset(Preset::Ios13).resolve_current();
    assert_eq!(base.progress_bar.indeterminate_motion, None);
    let curve = Timing::CubicBezier(0.4, 0.0, 0.6, 1.0);
    for (motion, file) in [
        (
            IndeterminateMotion::Slide { length: 0.25 },
            "indeterminate_motion = { slide = { length = 0.25 } }",
        ),
        (
            IndeterminateMotion::GrowShrink,
            "indeterminate_motion = \"grow_shrink\"",
        ),
        (
            IndeterminateMotion::Segments(Arc::from([
                IndeterminateSegment::new(0.5, -0.5, 1.25, 0, 1500, curve),
                IndeterminateSegment::new(0.25, -1.0, 1.0, 750, 2000, Timing::Linear),
            ])),
            "indeterminate_motion = { segments = [\
             { length = 0.5, from = -0.5, to = 1.25, start_ms = 0, end_ms = 1500, \
             timing = { cubic_bezier = [0.4, 0.0, 0.6, 1.0] } }, \
             { length = 0.25, from = -1.0, to = 1.0, start_ms = 750, end_ms = 2000, \
             timing = \"linear\" }] }",
        ),
    ] {
        let bar = ProgressBarPatch::new().indeterminate_motion(motion.clone());
        let patch = ThemePatch::new().widget_rules(WidgetPatchMap::new().progress_bar(bar));
        let theme = read_back(&patch, &format!("[widgets.progress_bar]\n{file}\n"))?;
        assert_eq!(theme.progress_bar.indeterminate_motion, Some(motion));
    }
    Ok(())
}

/// What a spinner's and a busy bar's motion may not state, each refused at its path, and a
/// segment that ends with the cycle accepted.
#[test]
fn a_motion_that_cannot_be_drawn_is_refused() -> TestResult {
    let arc = |min: &str, max: &str, times: &str| {
        format!(
            "[widgets.spinner]\narc_motion = {{ min_degrees = {min}, max_degrees = {max}, \
             {times}, turns = \"trailing_end\" }}"
        )
    };
    let spokes = |length: &str, width: &str, opacities: &str| {
        format!(
            "[widgets.spinner]\nspokes = {{ length = {length}, width = {width}, \
             opacities = {opacities} }}"
        )
    };
    let bar = |motion: &str| format!("[widgets.progress_bar]\nindeterminate_motion = {motion}");
    let segment = |length: &str, from: &str, start: u32, end: u32, timing: &str| {
        bar(&format!(
            "{{ segments = [{{ length = {length}, from = {from}, to = 1.0, start_ms = {start}, \
             end_ms = {end}, timing = {timing} }}] }}"
        ))
    };
    let times = "grow_ms = 1, shrink_ms = 1, rest_ms = 1";
    let cycle = |file: String| format!("{file}\nindeterminate_period_ms = 2000");
    for (path, file) in [
        (
            "spinner.period_ms",
            "[widgets.spinner]\nperiod_ms = 0".to_owned(),
        ),
        (
            "spinner.period_ms",
            "[widgets.spinner]\nperiod_ms = -1.5".to_owned(),
        ),
        (
            "spinner.period_ms",
            "[widgets.spinner]\nperiod_ms = inf".to_owned(),
        ),
        ("spinner.arc_motion.min_degrees", arc("-1.0", "9.0", times)),
        ("spinner.arc_motion.max_degrees", arc("0.0", "361.0", times)),
        ("spinner.arc_motion.max_degrees", arc("9.0", "8.0", times)),
        (
            "spinner.arc_motion",
            arc("0.0", "9.0", "grow_ms = 0, shrink_ms = 0, rest_ms = 0"),
        ),
        ("spinner.spokes.length", spokes("0.0", "0.1", "[1.0]")),
        ("spinner.spokes.length", spokes("0.6", "0.1", "[1.0]")),
        ("spinner.spokes.width", spokes("0.5", "1.5", "[1.0]")),
        ("spinner.spokes.opacities", spokes("0.5", "0.1", "[]")),
        (
            "spinner.spokes.opacities[1]",
            spokes("0.5", "0.1", "[1.0, 1.1]"),
        ),
        (
            "progress_bar.indeterminate_motion.slide.length",
            bar("{ slide = { length = 0.0 } }"),
        ),
        (
            "progress_bar.indeterminate_motion.slide.length",
            bar("{ slide = { length = 1.5 } }"),
        ),
        (
            "progress_bar.indeterminate_motion.segments",
            bar("{ segments = [] }"),
        ),
        (
            "progress_bar.indeterminate_motion.segments[0].length",
            segment("0.0", "0.0", 0, 9, "\"linear\""),
        ),
        (
            "progress_bar.indeterminate_motion.segments[0].from",
            segment("0.5", "inf", 0, 9, "\"linear\""),
        ),
        (
            "progress_bar.indeterminate_motion.segments[0].end_ms",
            segment("0.5", "0.0", 9, 9, "\"linear\""),
        ),
        (
            "progress_bar.indeterminate_motion.segments[0].timing",
            segment("0.5", "0.0", 0, 9, "{ steps = 0 }"),
        ),
        (
            "progress_bar.indeterminate_motion.segments[0].end_ms",
            cycle(segment("0.5", "0.0", 0, 2001, "\"linear\"")),
        ),
    ] {
        assert_eq!(
            invalid(ThemePatch::from_toml(&file))?,
            format!("widgets.{path}"),
            "{file}"
        );
    }
    ThemePatch::from_toml(&cycle(segment("0.5", "0.0", 0, 2000, "\"linear\"")))?;
    Ok(())
}

/// The segments and the cycle they must end in may come from two patches, each valid alone: where
/// the last segment ends after the cycle the bar has in the end, whichever of the two came last,
/// the bar states no motion; at the cycle's end it keeps it, as it does under no period.
#[test]
fn segments_that_outlast_another_patch_s_cycle_are_taken_away() -> TestResult {
    let segments = "[widgets.progress_bar]\nindeterminate_motion = { segments = [{ length = 0.5, from = \
                    0.0, to = 1.0, start_ms = 0, end_ms = 1500, timing = \"linear\" }] }";
    let period = |ms: u32| format!("[widgets.progress_bar]\nindeterminate_period_ms = {ms}");
    let kept = |files: &[&str]| -> Result<bool, Box<dyn std::error::Error>> {
        let mut theme = Theme::preset(Preset::Ios13);
        for file in files {
            theme = theme.with_patch(ThemePatch::from_toml(file)?);
        }
        Ok(theme
            .resolve_current()
            .progress_bar
            .indeterminate_motion
            .is_some())
    };
    assert!(kept(&[segments])?);
    for (ms, stays) in [(1500, true), (2000, true), (1499, false), (0, false)] {
        assert_eq!(kept(&[segments, &period(ms)])?, stays, "{ms} after");
        assert_eq!(kept(&[&period(ms), segments])?, stays, "{ms} before");
    }
    let slide = "[widgets.progress_bar]\nindeterminate_motion = { slide = { length = 0.5 } }";
    assert!(kept(&[slide, &period(100)])?);
    Ok(())
}

/// A curve no point of which can be drawn is refused wherever a transition or a segment states it:
/// a Bézier whose `x1` or `x2` lies outside 0 to 1, a spring without mass or stiffness or with a
/// negative damping. Their edges, an overshooting Bézier and an undamped spring are read.
#[test]
fn a_curve_that_cannot_be_drawn_is_refused() -> TestResult {
    let fade = |timing: &str| {
        format!(
            "[widgets.spinner]\nfade = {{ duration_ms = 100, delay_ms = 0, timing = {timing} }}"
        )
    };
    let segment = |timing: &str| {
        format!(
            "[widgets.progress_bar]\nindeterminate_motion = {{ segments = [{{ length = 0.5, from = 0.0, \
             to = 1.0, start_ms = 0, end_ms = 9, timing = {timing} }}] }}"
        )
    };
    let bezier = |x1: &str, x2: &str| format!("{{ cubic_bezier = [{x1}, -0.5, {x2}, 1.5] }}");
    let spring = |mass: &str, stiffness: &str, damping: &str| {
        format!("{{ spring = {{ mass = {mass}, stiffness = {stiffness}, damping = {damping} }} }}")
    };
    for refused in [
        bezier("-0.1", "0.5"),
        bezier("0.5", "1.1"),
        bezier("nan", "0.5"),
        spring("0.0", "100.0", "10.0"),
        spring("1.0", "0.0", "10.0"),
        spring("1.0", "-1.0", "10.0"),
        spring("1.0", "100.0", "-1.0"),
        spring("1.0", "100.0", "inf"),
    ] {
        assert_eq!(
            invalid(ThemePatch::from_toml(&fade(&refused)))?,
            "widgets.spinner.fade.timing",
            "{refused}"
        );
        assert_eq!(
            invalid(ThemePatch::from_toml(&segment(&refused)))?,
            "widgets.progress_bar.indeterminate_motion.segments[0].timing",
            "{refused}"
        );
    }
    for read in [
        bezier("0.0", "1.0"),
        bezier("1.0", "0.0"),
        spring("1.0", "100.0", "0.0"),
    ] {
        ThemePatch::from_toml(&fade(&read))?;
        ThemePatch::from_toml(&segment(&read))?;
    }
    Ok(())
}

/// The new numbers are checked: a scale above zero, a width that is a size.
#[test]
fn the_new_numbers_are_checked() -> TestResult {
    for (path, value) in [
        ("dialog.entrance_scale", "0.0"),
        ("dialog.entrance_scale", "-0.5"),
        ("dialog.entrance_scale", "inf"),
        ("popover.entrance_scale", "-0.5"),
        ("popover.entrance_scale", "nan"),
        ("splitter.grab_width", "-1.0"),
        ("splitter.grab_width", "nan"),
        ("scrollbar.track_painted_width", "-1.0"),
        ("scrollbar.track_painted_width", "inf"),
    ] {
        let (widget, field) = path.split_once('.').ok_or("no field")?;
        let file = format!("[widgets.{widget}]\n{field} = {value}\n");
        assert_eq!(
            invalid(ThemePatch::from_toml(&file))?,
            format!("widgets.{path}"),
            "{file}"
        );
    }
    Ok(())
}

/// GNOME's, macOS's and Windows' variant of each `interaction` enum of a list, a side bar, a menu,
/// a combo box and a field, by its name in a theme file.
#[test]
fn a_platform_s_interaction_is_read_back() -> TestResult {
    use crate::patch::MenuPatch;
    use crate::{
        ComboBoxInteraction, InputInteraction, ListInteraction, MenuInteraction, SidebarInteraction,
    };
    let gnome = (
        ListInteraction::GtkListBox,
        SidebarInteraction::GtkListBox,
        MenuInteraction::GtkPopoverMenu,
        ComboBoxInteraction::GtkDropDown,
        InputInteraction::GtkEntry,
        [
            "gtk_list_box",
            "gtk_list_box",
            "gtk_popover_menu",
            "gtk_drop_down",
            "gtk_entry",
        ],
    );
    let macos = (
        ListInteraction::NsTableView,
        SidebarInteraction::NsOutlineView,
        MenuInteraction::NsMenu,
        ComboBoxInteraction::NsPopUpButton,
        InputInteraction::NsTextField,
        [
            "ns_table_view",
            "ns_outline_view",
            "ns_menu",
            "ns_pop_up_button",
            "ns_text_field",
        ],
    );
    let windows = (
        ListInteraction::WinUiListView,
        SidebarInteraction::WinUiNavigationView,
        MenuInteraction::WinUiMenuFlyout,
        ComboBoxInteraction::WinUiComboBox,
        InputInteraction::WinUiTextBox,
        [
            "win_ui_list_view",
            "win_ui_navigation_view",
            "win_ui_menu_flyout",
            "win_ui_combo_box",
            "win_ui_text_box",
        ],
    );
    for (list, sidebar, menu, combo_box, input, names) in [gnome, macos, windows] {
        let patch = ThemePatch::new().widget_rules(
            WidgetPatchMap::new()
                .list(ListPatch::new().interaction(list))
                .sidebar(SidebarPatch::new().interaction(sidebar))
                .menu(MenuPatch::new().interaction(menu))
                .combo_box(ComboBoxPatch::new().interaction(combo_box))
                .input(InputPatch::new().interaction(input)),
        );
        let file: String = ["list", "sidebar", "menu", "combo_box", "input"]
            .iter()
            .zip(names)
            .map(|(widget, name)| format!("[widgets.{widget}]\ninteraction = \"{name}\"\n"))
            .collect();
        let theme = read_back(&patch, &file)?;
        assert_eq!(theme.list.interaction, Some(list));
        assert_eq!(theme.sidebar.interaction, Some(sidebar));
        assert_eq!(theme.menu.interaction, Some(menu));
        assert_eq!(theme.combo_box.interaction, Some(combo_box));
        assert_eq!(theme.input.interaction, Some(input));
    }
    Ok(())
}

/// The caret's section states the fade alone: the blink's times stay the base's, and a key it does
/// not hold is refused.
#[test]
fn the_caret_s_section_holds_the_fade_alone() -> TestResult {
    let base = Theme::preset(Preset::Ios13).resolve_current();
    let theme = Theme::preset(Preset::Ios13)
        .with_patch(ThemePatch::new().caret(CaretPatch::new().fade_ms(120)))
        .resolve_current();
    assert_eq!(theme.caret.blink_on_ms, base.caret.blink_on_ms);
    assert_eq!(theme.caret.blink_off_ms, base.caret.blink_off_ms);
    assert!(ThemePatch::from_toml("[caret]\nblink_on_ms = 500").is_err());
    Ok(())
}
