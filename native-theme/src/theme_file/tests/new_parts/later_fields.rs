//! The fields 0.8.4 adds last, each patched, written to a theme file and read back as
//! `new_parts` has it.

use super::*;

use crate::layout::TitlePlacement;
use crate::patch::{
    ButtonPatch, CheckboxPatch, GroupBoxPatch, MessageRule, SliderPatch, SwitchRule, TreePatch,
    TreeRule,
};
use crate::style::IconStyle;
use crate::{ButtonInteraction, DayStrike, PanelSlide, PanelUnroll, SliderInteraction};

/// WinUI's, AppKit's and GTK's variant of a button's and a slider's interaction, by its name in a
/// theme file.
#[test]
fn a_platform_s_button_and_slider_are_read_back() -> TestResult {
    use ButtonInteraction::{NsButton, WinUiButton};
    for (interaction, name) in [(WinUiButton, "win_ui_button"), (NsButton, "ns_button")] {
        let patch = ThemePatch::new().widget_rules(
            WidgetPatchMap::new().button(ButtonPatch::new().interaction(interaction)),
        );
        let file = format!("[widgets.button]\ninteraction = \"{name}\"\n");
        let theme = read_back(&patch, &file)?;
        assert_eq!(theme.button.interaction, Some(interaction));
    }
    for (interaction, name) in [
        (SliderInteraction::WinUiSlider, "win_ui_slider"),
        (SliderInteraction::NsSlider, "ns_slider"),
        (SliderInteraction::GtkScale, "gtk_scale"),
    ] {
        let patch = ThemePatch::new().widget_rules(
            WidgetPatchMap::new().slider(SliderPatch::new().interaction(interaction)),
        );
        let file = format!("[widgets.slider]\ninteraction = \"{name}\"\n");
        let theme = read_back(&patch, &file)?;
        assert_eq!(theme.slider.interaction, Some(interaction));
    }
    Ok(())
}

parts_are_read_back! {
    /// `switch.container`.
    a_switch_s_container_is_read_back: switch.container, SwitchRule;
    /// `switch.on_mark`.
    a_switch_s_mark_for_on_is_read_back: switch.on_mark, SwitchRule;
    /// `switch.off_mark`.
    a_switch_s_mark_for_off_is_read_back: switch.off_mark, SwitchRule;
    /// `expander.content`.
    an_expander_s_content_is_read_back: expander.content, ExpanderRule;
    /// `tree.row`.
    a_tree_s_row_is_read_back: tree.row, TreeRule;
    /// `tree.highlight`.
    a_tree_s_highlight_is_read_back: tree.highlight, TreeRule;
    /// `tree.selection_indicator`.
    a_tree_s_selection_indicator_is_read_back: tree.selection_indicator, TreeRule;
    /// `tree.arrow_button`.
    a_tree_s_arrow_button_is_read_back: tree.arrow_button, TreeRule;
}

/// `tree`'s text and arrow by their states, and each of its fields, which read alone give that
/// field and no other.
#[test]
fn a_tree_is_read_back() -> TestResult {
    let base = Theme::preset(Preset::Ios13).resolve_current();
    let shape = MarkShape::Lines {
        lines: Arc::from([Arc::from([[0.3, 0.4], [0.5, 0.6], [0.7, 0.4]])]),
        round: false,
    };
    let fields = TreePatch::new()
        .indent(20.0)
        .arrow_gap(6.0)
        .arrow_icon_gap(5.0)
        .arrow_shape(shape.clone())
        .arrow_mirrored(false)
        .toggles_at_press(false)
        .highlight_after_arrow(true)
        .branch_line(Stroke::uniform(1.0, RED))
        .branch_line_disabled(Stroke::uniform(1.0, BLUE))
        .branch_line_arrow_room(12.0)
        .rows_transition(SLOW);
    let patch = ThemePatch::new()
        .widget_rules(WidgetPatchMap::new().tree(fields))
        .tree(
            TreeRule::new()
                .states(WidgetState::HOVER)
                .arrow(IconPatch::new().color(RED).size(10.0))
                .item_label(TextPatch::new().color(BLUE)),
        );
    let lines = [
        "indent = 20.0",
        "arrow_gap = 6.0",
        "arrow_icon_gap = 5.0",
        "arrow_shape = { lines = [[[0.3, 0.4], [0.5, 0.6], [0.7, 0.4]]], round = false }",
        "arrow_mirrored = false",
        "toggles_at_press = false",
        "highlight_after_arrow = true",
        "branch_line = { width = 1.0, color = \"#ff0000\" }",
        "branch_line_disabled = { width = 1.0, color = \"#0000ff\" }",
        "branch_line_arrow_room = 12.0",
        "rows_transition = { duration_ms = 1000, delay_ms = 0, timing = \"linear\" }",
    ];
    let file = format!(
        "[widgets.tree]\n{}\n\n[[widgets.tree.rules]]\nstates = [\"hover\"]\n\
         arrow = {{ color = \"#ff0000\", size = 10.0 }}\nitem_label = {{ color = \"#0000ff\" }}\n",
        lines.join("\n")
    );
    let theme = read_back(&patch, &file)?;
    let tree = &theme.tree;
    assert_eq!(tree.indent, Some(20.0));
    assert_eq!(
        (tree.arrow_gap, tree.arrow_icon_gap),
        (Some(6.0), Some(5.0))
    );
    assert_eq!(tree.arrow_shape, Some(shape));
    assert_eq!(theme.marks.arrow, base.marks.arrow);
    assert_eq!(tree.arrow_mirrored, Some(false));
    assert_eq!(tree.toggles_at_press, Some(false));
    assert_eq!(tree.highlight_after_arrow, Some(true));
    assert_eq!(tree.branch_line, Some(Stroke::uniform(1.0, RED)));
    assert_eq!(tree.branch_line_disabled, Some(Stroke::uniform(1.0, BLUE)));
    assert_eq!(tree.branch_line_arrow_room, Some(12.0));
    assert_eq!(tree.rows_transition, Some(SLOW));
    let hovered = tree.parts(WidgetState::HOVER);
    assert_eq!((hovered.arrow.color, hovered.arrow.size), (RED, 10.0));
    assert_eq!(hovered.item_label.color, BLUE);
    assert_eq!(
        tree.parts(WidgetState::NONE),
        base.tree.parts(WidgetState::NONE)
    );
    assert_eq!(theme.list, base.list);
    for line in lines {
        let alone = ThemePatch::from_toml(&format!("[widgets.tree]\n{line}\n"))?;
        let tree = Theme::preset(Preset::Ios13)
            .with_patch(alone)
            .resolve_current()
            .tree;
        let stated = [
            tree.indent.is_some(),
            tree.arrow_gap.is_some(),
            tree.arrow_icon_gap.is_some(),
            tree.arrow_shape.is_some(),
            tree.arrow_mirrored.is_some(),
            tree.toggles_at_press.is_some(),
            tree.highlight_after_arrow.is_some(),
            tree.branch_line.is_some(),
            tree.branch_line_disabled.is_some(),
            tree.branch_line_arrow_room.is_some(),
            tree.rows_transition.is_some(),
        ];
        assert_eq!(stated, lines.map(|other| other == line), "{line}");
    }
    Ok(())
}

/// The plate behind a text and behind an icon: stated by the hovered rule, stated as none by the
/// pressed one, and unstated at rest; a colour that is no colour is refused.
#[test]
fn a_plate_is_read_back() -> TestResult {
    let rule = |states, plate| {
        TreeRule::new()
            .states(states)
            .arrow(IconPatch::new().plate(plate))
            .item_label(TextPatch::new().plate(plate))
    };
    let patch = ThemePatch::new()
        .tree(rule(WidgetState::HOVER, Some(RED)))
        .tree(rule(WidgetState::PRESSED, None));
    let file = "[[widgets.tree.rules]]\nstates = [\"hover\"]\n\
                arrow = { plate = \"#ff0000\" }\nitem_label = { plate = \"#ff0000\" }\n\n\
                [[widgets.tree.rules]]\nstates = [\"pressed\"]\n\
                arrow = { plate = \"none\" }\nitem_label = { plate = \"none\" }\n";
    let tree = read_back(&patch, file)?.tree;
    for (state, plate, stated) in [
        (WidgetState::NONE, None, false),
        (WidgetState::HOVER, Some(RED), true),
        (WidgetState::HOVER | WidgetState::PRESSED, None, true),
    ] {
        let (text, icon) = (tree.item_label(state), tree.arrow(state));
        assert_eq!((text.plate, icon.plate), (plate, plate), "{state:?}");
        assert_eq!(text.stated.contains(TextStated::PLATE), stated, "{state:?}");
        assert_eq!(icon.stated.contains(IconStated::PLATE), stated, "{state:?}");
    }
    let broken = Some(Color { r: f32::NAN, ..RED });
    for (patch, path) in [
        (
            TreeRule::new().arrow(IconPatch::new().plate(broken)),
            "widgets.tree.rules[0].arrow.plate",
        ),
        (
            TreeRule::new().item_label(TextPatch::new().plate(broken)),
            "widgets.tree.rules[0].item_label.plate",
        ),
    ] {
        let refused = ThemePatch::new().tree(patch).validate();
        assert!(
            refused.is_err_and(|e| e.to_string().contains(path)),
            "{path}"
        );
    }
    Ok(())
}

a_field_is_read_back! {
    /// `menu.scroll_step_ms`; the page's part alone states none.
    a_menu_scroller_s_time_is_read_back:
    menu.scroll_step_ms = 50;
    ThemePatch::new().widget_rules(WidgetPatchMap::new().menu(MenuPatch::new().scroll_step_ms(50)));
    "[widgets.menu]\nscroll_step_ms = 50\n";
    "[widgets.menu]\npage_scroll = 0.9\n"
}

a_field_is_read_back! {
    /// `menu.page_scroll`; the scroller's time alone states none.
    a_page_key_s_part_of_a_menu_is_read_back:
    menu.page_scroll = 0.9;
    ThemePatch::new().widget_rules(WidgetPatchMap::new().menu(MenuPatch::new().page_scroll(0.9)));
    "[widgets.menu]\npage_scroll = 0.9\n";
    "[widgets.menu]\nscroll_step_ms = 50\n"
}

a_field_is_read_back! {
    /// `timings.menu_linger_ms`; a tooltip's stay alone states none.
    a_menu_s_stay_is_read_back:
    timings.menu_linger_ms = 118;
    ThemePatch::new().timings(TimingsPatch::new().menu_linger_ms(118));
    "[timings]\nmenu_linger_ms = 118\n";
    "[timings]\ntooltip_linger_ms = 118\n"
}

a_field_is_read_back! {
    /// `dialog.scrim_transition`; the fade of the panel alone states none.
    a_dialog_s_dimming_is_read_back:
    dialog.scrim_transition = Transition {
        duration_ms: 241,
        delay_ms: 0,
        timing: Timing::Linear,
    };
    ThemePatch::new().widget_rules(WidgetPatchMap::new().dialog(
        DialogPatch::new().scrim_transition(Transition {
            duration_ms: 241,
            delay_ms: 0,
            timing: Timing::Linear,
        }),
    ));
    "[widgets.dialog]\nscrim_transition = { duration_ms = 241, delay_ms = 0, timing = \"linear\" }\n";
    "[widgets.dialog]\nentrance_fade_transition = { duration_ms = 241, delay_ms = 0, timing = \"linear\" }\n"
}

a_field_is_read_back! {
    /// `checkbox.check_reveal_transition`; the way the mark comes alone states none.
    a_check_mark_s_time_is_read_back:
    checkbox.check_reveal_transition = Transition {
        duration_ms: 317,
        delay_ms: 0,
        timing: Timing::CubicBezier(0.55, 0.0, 0.0, 1.0),
    };
    ThemePatch::new().widget_rules(WidgetPatchMap::new().checkbox(
        CheckboxPatch::new().check_reveal_transition(Transition {
            duration_ms: 317,
            delay_ms: 0,
            timing: Timing::CubicBezier(0.55, 0.0, 0.0, 1.0),
        }),
    ));
    "[widgets.checkbox]\ncheck_reveal_transition = \
     { duration_ms = 317, delay_ms = 0, timing = { cubic_bezier = [0.55, 0.0, 0.0, 1.0] } }\n";
    "[widgets.checkbox]\ncheck_reveal = \"drawn_along\"\n"
}

/// An unrolling of half the height, as the fields below state it.
const UNROLL: PanelUnroll = PanelUnroll {
    hidden: 0.5,
    content_moves: true,
    transition: Transition {
        duration_ms: 250,
        delay_ms: 0,
        timing: Timing::Linear,
    },
};

/// [`UNROLL`] in a theme file, `hidden` in its place.
macro_rules! unroll_file {
    ($section:literal, $field:literal, $hidden:literal) => {
        concat!(
            "[widgets.",
            $section,
            "]\n",
            $field,
            " = { hidden = ",
            $hidden,
            ", content_moves = true, \
             transition = { duration_ms = 250, delay_ms = 0, timing = \"linear\" } }\n"
        )
    };
}

a_field_is_read_back! {
    /// `menu.unroll`; a submenu's alone states none.
    a_menu_s_unrolling_is_read_back:
    menu.unroll = UNROLL;
    ThemePatch::new().widget_rules(WidgetPatchMap::new().menu(MenuPatch::new().unroll(UNROLL)));
    unroll_file!("menu", "unroll", "0.5");
    unroll_file!("menu", "submenu_unroll", "0.5")
}

a_field_is_read_back! {
    /// `menu.submenu_unroll`; the menu's own alone states none.
    a_submenu_s_unrolling_is_read_back:
    menu.submenu_unroll = UNROLL;
    ThemePatch::new()
        .widget_rules(WidgetPatchMap::new().menu(MenuPatch::new().submenu_unroll(UNROLL)));
    unroll_file!("menu", "submenu_unroll", "0.5");
    unroll_file!("menu", "unroll", "0.5")
}

a_field_is_read_back! {
    /// `combo_box.list_unroll`; the closing one alone states none.
    a_list_s_unrolling_is_read_back:
    combo_box.list_unroll = UNROLL;
    ThemePatch::new()
        .widget_rules(WidgetPatchMap::new().combo_box(ComboBoxPatch::new().list_unroll(UNROLL)));
    unroll_file!("combo_box", "list_unroll", "0.5");
    unroll_file!("combo_box", "list_exit_unroll", "0.5")
}

a_field_is_read_back! {
    /// `combo_box.list_exit_unroll`; the opening one alone states none.
    a_list_s_rolling_up_is_read_back:
    combo_box.list_exit_unroll = UNROLL;
    ThemePatch::new().widget_rules(
        WidgetPatchMap::new().combo_box(ComboBoxPatch::new().list_exit_unroll(UNROLL)),
    );
    unroll_file!("combo_box", "list_exit_unroll", "0.5");
    unroll_file!("combo_box", "list_unroll", "0.5")
}

/// `message.symbol` for one kind; the message's icon, its text and its box are as they were, and
/// the other kinds have no second picture.
#[test]
fn a_message_s_symbol_is_read_back() -> TestResult {
    let patch = ThemePatch::new().message(
        MessageRule::new()
            .variant(StatusKind::Error)
            .symbol(IconPatch::new().color(RED).size(16.0)),
    );
    let file = "[[widgets.message.rules]]\nvariant = \"error\"\n\
                symbol = { color = \"#ff0000\", size = 16.0 }\n";
    let base = Theme::preset(Preset::Ios13).resolve_current();
    let theme = read_back(&patch, file)?;
    for kind in [StatusKind::Error, StatusKind::Warning] {
        let before = base.message.parts(kind);
        assert_eq!(before.symbol, IconStyle::default());
        let mut parts = theme.message.parts(kind);
        let drawn = kind == StatusKind::Error;
        assert_eq!(parts.symbol.stated.is_empty(), !drawn, "{kind:?}");
        if drawn {
            assert_eq!((parts.symbol.color, parts.symbol.size), (RED, 16.0));
        }
        parts.symbol = before.symbol.clone();
        assert_eq!(parts, before, "{kind:?}");
    }
    Ok(())
}

a_field_is_read_back! {
    /// `calendar.refused_day_strike`; the fill of such a day alone states none.
    a_refused_day_s_line_is_read_back:
    calendar.refused_day_strike = DayStrike::new(RED, 1.0, 1.25);
    ThemePatch::new().widget_rules(
        WidgetPatchMap::new()
            .calendar(CalendarPatch::new().refused_day_strike(DayStrike::new(RED, 1.0, 1.25))),
    );
    "[widgets.calendar]\nrefused_day_strike = { color = \"#ff0000\", width = 1.0, side_em = 1.25 }\n";
    "[widgets.calendar]\nrefused_day_fill = \"#ff0000\"\n"
}

const SLOW: Transition = Transition {
    duration_ms: 1000,
    delay_ms: 0,
    timing: Timing::Linear,
};

a_field_is_read_back! {
    /// `scrollbar.reveal_transition`; what shows the bar states none.
    a_scroll_bar_s_coming_is_read_back:
    scrollbar.reveal_transition = SLOW;
    ThemePatch::new().widget_rules(
        WidgetPatchMap::new().scrollbar(ScrollbarPatch::new().reveal_transition(SLOW)),
    );
    "[widgets.scrollbar]\nreveal_transition = { duration_ms = 1000, delay_ms = 0, timing = \"linear\" }\n";
    "[widgets.scrollbar]\nreveal = \"scroll\"\n"
}

a_field_is_read_back! {
    /// `scrollbar.hide_transition`; how it comes states none.
    a_scroll_bar_s_going_is_read_back:
    scrollbar.hide_transition = SLOW;
    ThemePatch::new().widget_rules(
        WidgetPatchMap::new().scrollbar(ScrollbarPatch::new().hide_transition(SLOW)),
    );
    "[widgets.scrollbar]\nhide_transition = { duration_ms = 1000, delay_ms = 0, timing = \"linear\" }\n";
    "[widgets.scrollbar]\nreveal_transition = { duration_ms = 1000, delay_ms = 0, timing = \"linear\" }\n"
}

a_field_is_read_back! {
    /// `toolbar.text_button_stroke`; the button's own line states none.
    a_titled_tool_button_s_line_is_read_back:
    toolbar.text_button_stroke = Stroke::uniform(1.0, RED);
    ThemePatch::new().widget_rules(
        WidgetPatchMap::new()
            .toolbar(ToolbarPatch::new().text_button_stroke(Stroke::uniform(1.0, RED))),
    );
    "[widgets.toolbar]\ntext_button_stroke = { width = 1.0, color = \"#ff0000\" }\n";
    "[[widgets.toolbar.rules]]\nbutton.stroke = { width = 1.0, color = \"#ff0000\" }\n"
}

a_field_is_read_back! {
    /// `list.striped_highlight_fills_row`; the stripes alone state none.
    a_highlight_among_stripes_is_read_back:
    list.striped_highlight_fills_row = true;
    ThemePatch::new().widget_rules(
        WidgetPatchMap::new().list(ListPatch::new().striped_highlight_fills_row(true)),
    );
    "[widgets.list]\nstriped_highlight_fills_row = true\n";
    "[widgets.list]\nalternate_rows = true\n"
}

a_field_is_read_back! {
    /// `group_box.title_placement`; where the title stands along the edge states none.
    a_group_box_title_s_placement_is_read_back:
    group_box.title_placement = TitlePlacement::Above;
    ThemePatch::new().widget_rules(
        WidgetPatchMap::new().group_box(GroupBoxPatch::new().title_placement(TitlePlacement::Above)),
    );
    "[widgets.group_box]\ntitle_placement = \"above\"\n";
    "[widgets.group_box]\ntitle_align = \"center\"\n"
}

a_field_is_read_back! {
    /// `dialog.area_line_shade`; the line itself states none.
    a_dialog_s_shade_is_read_back:
    dialog.area_line_shade = 4.0;
    ThemePatch::new()
        .widget_rules(WidgetPatchMap::new().dialog(DialogPatch::new().area_line_shade(4.0)));
    "[widgets.dialog]\narea_line_shade = 4.0\n";
    "[widgets.dialog]\narea_line = { width = 1.0, color = \"#00ff00\" }\n"
}

a_field_is_read_back! {
    /// `dialog.button_stack_cancel_gap`; the gap of the other buttons states none.
    a_column_s_gap_before_cancel_is_read_back:
    dialog.button_stack_cancel_gap = 16.0;
    ThemePatch::new().widget_rules(
        WidgetPatchMap::new().dialog(DialogPatch::new().button_stack_cancel_gap(16.0)),
    );
    "[widgets.dialog]\nbutton_stack_cancel_gap = 16.0\n";
    "[widgets.dialog]\nbutton_stack_gap = 6.0\n"
}

a_field_is_read_back! {
    /// `dialog.text_align` by the dialog's content; the buttons' gap states none.
    a_dialog_s_text_align_by_its_content_is_read_back:
    dialog.text_align = DialogTextAlign::StartWithContent { body_lines: 12 };
    ThemePatch::new().widget_rules(WidgetPatchMap::new().dialog(
        DialogPatch::new().text_align(DialogTextAlign::StartWithContent { body_lines: 12 }),
    ));
    "[widgets.dialog]\ntext_align = { start_with_content = { body_lines = 12 } }\n";
    "[widgets.dialog]\nbutton_stack_gap = 6.0\n"
}

a_field_is_read_back! {
    /// `progress_bar.indeterminate_rest_ms`; the motion alone states none.
    a_busy_bar_s_rest_is_read_back:
    progress_bar.indeterminate_rest_ms = 122;
    ThemePatch::new().widget_rules(
        WidgetPatchMap::new().progress_bar(ProgressBarPatch::new().indeterminate_rest_ms(122)),
    );
    "[widgets.progress_bar]\nindeterminate_rest_ms = 122\n";
    "[widgets.progress_bar]\nindeterminate_motion = \"grow_shrink\"\nindeterminate_period_ms = 2000\n"
}

/// `calendar.weekday_label`: the title and the days keep their own.
#[test]
fn the_weekdays_names_are_read_back() -> TestResult {
    let base = Theme::preset(Preset::Ios13).resolve_current();
    assert!(base.calendar.weekday_label.stated.is_empty());
    let patch = ThemePatch::new().widget_rules(
        WidgetPatchMap::new()
            .calendar(CalendarPatch::new().weekday_label(TextPatch::new().color(RED).weight(600))),
    );
    let file = "[widgets.calendar]\nweekday_label = { color = \"#ff0000\", weight = 600 }\n";
    let theme = read_back(&patch, file)?;
    let names = &theme.calendar.weekday_label;
    assert_eq!((names.color, names.weight), (RED, 600));
    assert_eq!(theme.calendar.title, base.calendar.title);
    Ok(())
}

const SLIDE: PanelSlide = PanelSlide::new(50.0, SLOW);

/// [`SLIDE`] in a theme file, `distance` in its place.
macro_rules! slide_file {
    ($section:literal, $field:literal, $distance:literal) => {
        concat!(
            "[widgets.",
            $section,
            "]\n",
            $field,
            " = { distance = ",
            $distance,
            ", transition = { duration_ms = 1000, delay_ms = 0, timing = \"linear\" } }\n"
        )
    };
}

a_field_is_read_back! {
    /// `popover.entrance_slide`; the size it grows from states none.
    a_popover_s_slide_is_read_back:
    popover.entrance_slide = SLIDE;
    ThemePatch::new()
        .widget_rules(WidgetPatchMap::new().popover(PopoverPatch::new().entrance_slide(SLIDE)));
    slide_file!("popover", "entrance_slide", "50.0");
    "[widgets.popover]\nentrance_scale = 1.0\n"
}

a_field_is_read_back! {
    /// `calendar.popup_entrance_slide`; how the popup goes states none.
    a_calendar_popup_s_slide_is_read_back:
    calendar.popup_entrance_slide = SLIDE;
    ThemePatch::new().widget_rules(
        WidgetPatchMap::new().calendar(CalendarPatch::new().popup_entrance_slide(SLIDE)),
    );
    slide_file!("calendar", "popup_entrance_slide", "50.0");
    "[widgets.calendar]\npopup_exit_transition = { duration_ms = 0, delay_ms = 0, timing = \"linear\" }\n"
}

a_field_is_read_back! {
    /// `calendar.popup_exit_transition`; a menu's own states none.
    a_calendar_popup_s_going_is_read_back:
    calendar.popup_exit_transition = SLOW;
    ThemePatch::new().widget_rules(
        WidgetPatchMap::new().calendar(CalendarPatch::new().popup_exit_transition(SLOW)),
    );
    "[widgets.calendar]\npopup_exit_transition = { duration_ms = 1000, delay_ms = 0, timing = \"linear\" }\n";
    "[widgets.menu]\nexit_transition = { duration_ms = 1000, delay_ms = 0, timing = \"linear\" }\n"
}

/// The numbers a theme file is refused for, each by its path.
#[test]
fn numbers_out_of_their_range_are_refused() -> TestResult {
    for (file, path) in [
        (
            "[widgets.menu]\nscroll_step_ms = 0\n",
            "menu.scroll_step_ms",
        ),
        ("[widgets.menu]\npage_scroll = 1.5\n", "menu.page_scroll"),
        ("[widgets.tree]\nindent = -1.0\n", "tree.indent"),
        (
            "[widgets.calendar]\n\
             refused_day_strike = { color = \"#ff0000\", width = 0.0, side_em = 1.25 }\n",
            "calendar.refused_day_strike.width",
        ),
        (
            "[widgets.dialog]\ntext_align = { start_with_content = { body_lines = 0 } }\n",
            "dialog.text_align.start_with_content.body_lines",
        ),
        (unroll_file!("menu", "unroll", "1.5"), "menu.unroll.hidden"),
        (
            unroll_file!("combo_box", "list_exit_unroll", "-0.1"),
            "combo_box.list_exit_unroll.hidden",
        ),
        (
            slide_file!("popover", "entrance_slide", "-1.0"),
            "popover.entrance_slide.distance",
        ),
        (
            slide_file!("calendar", "popup_entrance_slide", "inf"),
            "calendar.popup_entrance_slide.distance",
        ),
    ] {
        let refused = invalid(ThemePatch::from_toml(file))?;
        assert_eq!(refused, format!("widgets.{path}"), "{file}");
    }
    Ok(())
}

a_field_is_read_back! {
    /// `button.takes_tab`, a stated `false` included; the interaction alone states none.
    whether_tab_reaches_the_buttons_is_read_back:
    button.takes_tab = false;
    ThemePatch::new().widget_rules(WidgetPatchMap::new().button(ButtonPatch::new().takes_tab(false)));
    "[widgets.button]\ntakes_tab = false\n";
    "[widgets.button]\ninteraction = \"ns_button\"\n"
}
