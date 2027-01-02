//! C10 (spec I2, the plan's T0): every preset in every scheme, contrast and
//! window state, and every reader's test data, maps in every public function
//! that reads a resolved theme without an error; and so does each preset
//! patched with what no preset of today holds: a line on one edge of every
//! part, no least width, and a shadow of two layers on every panel and the
//! tooltip.

// Each call needs the feature of the function it calls.
#![cfg_attr(not(feature = "widgets"), allow(dead_code, unused_imports))]

use std::sync::Arc;

use native_theme::{
    ButtonRule, CardRule, CheckboxRule, Color, ComboBoxRule, Contrast, ExpanderRule,
    FocusIndicator, FocusKind, InputRule, LinkRule, ListRule, MenuBarRule, MenuRule, Paint,
    PartPatch, PartStyle, Preset, ProgressBarRule, RadioRule, ResolvedTheme, ScrollbarRule,
    SegmentedControlRule, ShadowLayer, SidebarRule, SliderRule, SplitterRule, Stroke, StrokeAlign,
    StrokeSide, SwitchRule, TabRule, Theme, ThemeContext, ThemePatch, ToolbarRule,
};

/// Every scheme, contrast and window state, each in the default context
/// otherwise.
fn every_context() -> Vec<ThemeContext> {
    let mut out = Vec::new();
    for base in [ThemeContext::light(), ThemeContext::dark()] {
        for contrast in [Contrast::Normal, Contrast::Increased, Contrast::High] {
            for window_active in [true, false] {
                let mut ctx = base.clone();
                ctx.contrast = contrast;
                ctx.window_active = window_active;
                out.push(ctx);
            }
        }
    }
    out
}

/// What each public function of the crate that reads a resolved theme
/// returns as an error on `r`, named `<function>: <error>`.
fn failures(r: &ResolvedTheme) -> Vec<String> {
    let mut out = Vec::new();
    let mut check = |name: &str, result: Result<(), crate::Unmapped>| {
        if let Err(unmapped) = result {
            out.push(format!("{name}: {unmapped}"));
        }
    };
    check("to_theme", crate::to_theme(r).map(drop));
    check("focus_ring_width", crate::focus_ring_width(r).map(drop));
    check("font_weight", crate::font_weight(r).map(drop));
    check("mono_font_weight", crate::mono_font_weight(r).map(drop));
    check(
        "dialog_button_order",
        crate::dialog_button_order(r).map(drop),
    );
    check(
        "scrollbar_groove_width",
        crate::scrollbar_groove_width(r).map(drop),
    );
    check(
        "list_header_hover_background",
        crate::list_header_hover_background(r).map(drop),
    );
    check(
        "list_header_active_background",
        crate::list_header_active_background(r).map(drop),
    );
    check("border_color", crate::border_color(r).map(drop));
    check(
        "dialog_title_font_color",
        crate::dialog_title_font_color(r).map(drop),
    );
    check(
        "expander_arrow_color",
        crate::expander_arrow_color(r).map(drop),
    );
    check(
        "toolbar_border_line_width",
        crate::toolbar_border_line_width(r).map(drop),
    );
    check(
        "dialog_padding",
        crate::dialog_padding(r, iced_core::Padding::ZERO).map(drop),
    );
    #[cfg(feature = "widgets")]
    widget_failures(r, &mut check);
    #[cfg(feature = "spinner")]
    check(
        "spinner",
        crate::spinner(r, crate::IconSet::Material, None).map(drop),
    );
    #[cfg(feature = "system-fonts")]
    {
        let scale = crate::text_scale(r);
        for (name, text) in [
            ("typography.body", &r.typography.body),
            ("typography.monospace", &r.typography.monospace),
            ("text_scale.caption", &scale.caption),
            ("text_scale.section_heading", &scale.section_heading),
            ("text_scale.dialog_title", &scale.dialog_title),
            ("text_scale.display", &scale.display),
        ] {
            check(&format!("font({name})"), crate::font(text).map(drop));
        }
        check("settings", crate::settings(r).map(drop));
    }
    out
}

/// [`failures`]' part for the functions of the feature `widgets`.
#[cfg(feature = "widgets")]
fn widget_failures(r: &ResolvedTheme, check: &mut impl FnMut(&str, Result<(), crate::Unmapped>)) {
    use crate::styles;
    use crate::toolkit::styles::SegmentPosition;
    use native_theme::WidgetState;

    type El<'a> = iced_core::Element<'a, (), iced_core::Theme, ()>;
    let backdrop = iced_core::Color::WHITE;

    check("button_padding", crate::button_padding(r).map(drop));
    check("input_padding", crate::input_padding(r).map(drop));
    check("text_area_padding", crate::text_area_padding(r).map(drop));
    check("combo_box_padding", crate::combo_box_padding(r).map(drop));
    check(
        "button_content_min_size",
        crate::button_content_min_size(r).map(drop),
    );
    for on in [false, true] {
        check("switch", crate::switch::<(), ()>(r, on, Some(())).map(drop));
        check(
            "switch_over",
            crate::switch_over::<(), ()>(r, on, None, backdrop).map(drop),
        );
        check(
            "switch_with_label",
            crate::switch_with_label::<(), ()>(r, on, Some(()), |switch| switch).map(drop),
        );
        let radio: iced_widget::Radio<'_, (), iced_core::Theme, ()> =
            iced_widget::Radio::new("", 1, on.then_some(1), |_| ());
        check("radio", crate::radio(r, radio, on).map(drop));
        let tab: El<'_> = iced_widget::Space::new().into();
        check("tab_indicator", crate::tab_indicator(r, tab, on).map(drop));
    }
    check(
        "tab_indicator_line",
        crate::tab_indicator_line::<(), ()>(r).map(drop),
    );
    let tabs: El<'_> = iced_widget::Space::new().into();
    check("tab_flares", crate::tab_flares(r, tabs, &[0]).map(drop));
    let tabs: El<'_> = iced_widget::Space::new().into();
    check(
        "tab_selected_line",
        crate::tab_selected_line(r, tabs, &[0]).map(drop),
    );
    check("ring_look", crate::ring_look(r, 4.0).map(drop));
    for (part, homes) in [
        (r.input.field(WidgetState::FOCUSED), crate::RingHomes::INPUT),
        (
            r.text_area.field(WidgetState::FOCUSED),
            crate::RingHomes::TEXT_AREA,
        ),
        (
            r.button.body(WidgetState::FOCUSED),
            crate::RingHomes::GLOBAL,
        ),
    ] {
        check(
            "part_ring_look",
            crate::part_ring_look(r, &part, homes, 4.0).map(drop),
        );
    }
    let field: El<'_> = iced_widget::Space::new().into();
    check("focus_ring", crate::focus_ring(r, 4.0, field).map(drop));
    let (panes, _) = iced_widget::pane_grid::State::new(());
    let grid: iced_widget::PaneGrid<'_, (), iced_core::Theme, ()> =
        iced_widget::PaneGrid::new(&panes, |_, _, _| {
            iced_widget::pane_grid::Content::new(iced_widget::Space::new())
        });
    check(
        "widgets::pane_grid_lines",
        crate::widgets::pane_grid_lines(r, grid).map(drop),
    );
    let grid: iced_widget::PaneGrid<'_, (), iced_core::Theme, ()> =
        iced_widget::PaneGrid::new(&panes, |_, _, _| {
            iced_widget::pane_grid::Content::new(iced_widget::Space::new())
        });
    check(
        "widgets::pane_grid_splits",
        crate::widgets::pane_grid_splits(r, &panes, Some(0.0), grid).map(drop),
    );
    check("styles::pane", styles::pane(r).map(drop));

    check("styles::button", styles::button(r).map(drop));
    check(
        "styles::button_primary",
        styles::button_primary(r).map(drop),
    );
    check(
        "styles::button_default",
        styles::button_default(r).map(drop),
    );
    check("styles::button_danger", styles::button_danger(r).map(drop));
    check(
        "styles::button_success",
        styles::button_success(r).map(drop),
    );
    check(
        "styles::button_warning",
        styles::button_warning(r).map(drop),
    );
    check("styles::button_link", styles::button_link(r).map(drop));
    check("styles::link(visited)", styles::link(r, true).map(drop));
    check(
        "styles::button_background",
        styles::button_background(r).map(drop),
    );
    for role in [
        styles::StatusRole::Accent,
        styles::StatusRole::Secondary,
        styles::StatusRole::Success,
        styles::StatusRole::Warning,
        styles::StatusRole::Danger,
    ] {
        let _ = styles::container_status(r, role);
        check(
            &format!("styles::checkbox_status({role:?})"),
            styles::checkbox_status(r, role).map(drop),
        );
        check(
            &format!("styles::progress_bar_status({role:?})"),
            styles::progress_bar_status(r, role).map(drop),
        );
    }
    let square = iced_core::svg::Handle::from_memory(
        br#"<svg xmlns="http://www.w3.org/2000/svg" width="8" height="8"/>"#.as_slice(),
    );
    for kind in crate::widgets::BUTTON_KINDS {
        let label: El<'_> = iced_widget::Space::new().into();
        check(
            &format!("widgets::Button::new({kind:?})"),
            crate::widgets::Button::<(), ()>::new(r, kind, label).map(drop),
        );
        let icon = crate::widgets::Icon::in_text_color(square.clone());
        check(
            &format!("widgets::Button::icon_only({kind:?})"),
            crate::widgets::Button::<(), ()>::icon_only(r, kind, icon).map(drop),
        );
    }
    let labels: Vec<El<'_>> = vec![
        iced_widget::Space::new().into(),
        iced_widget::Space::new().into(),
    ];
    check(
        "widgets::Segmented::new",
        crate::widgets::Segmented::<(), ()>::new(r, labels, 0, |_| ()).map(drop),
    );
    let labels: Vec<El<'_>> = vec![
        iced_widget::Space::new().into(),
        iced_widget::Space::new().into(),
    ];
    check(
        "widgets::TabBar::new",
        crate::widgets::TabBar::<(), ()>::new(r, labels, 0, |_| ()).map(drop),
    );
    let rows: Vec<El<'_>> = vec![iced_widget::Space::new().into()];
    check(
        "widgets::SideBar::new",
        crate::widgets::SideBar::<(), ()>::new(r, rows, 0, |_| ()).map(drop),
    );
    let rows: Vec<El<'_>> = vec![iced_widget::Space::new().into()];
    check(
        "widgets::List::new",
        crate::widgets::List::<(), ()>::new(r, rows, Some(0), |_| ()).map(drop),
    );
    let columns = vec![crate::widgets::Column::new(iced_widget::Space::new())];
    let cells: Vec<El<'_>> = vec![iced_widget::Space::new().into()];
    check(
        "widgets::Table::new",
        crate::widgets::Table::<(), ()>::new(r, columns, vec![cells], Some(0), |_| ()).map(drop),
    );
    check(
        "widgets::Slider::new",
        crate::widgets::Slider::<f32, ()>::new(r, 0.0..=1.0, 0.0, |_| ()).map(drop),
    );
    check(
        "widgets::TextField::new",
        crate::widgets::TextField::<(), ()>::new(r, "", "").map(drop),
    );
    let options = [String::new()];
    check(
        "widgets::DropDown::new",
        crate::widgets::DropDown::<String, (), ()>::new(r, &options, None, |_| ()).map(drop),
    );
    check(
        "widgets::ComboBox::new",
        crate::widgets::ComboBox::<String, (), ()>::new(r, &options, "", |_| ()).map(drop),
    );
    for view in [WidgetState::NONE, WidgetState::UNFOCUSED_VIEW] {
        for direction in [
            crate::widgets::Scroll::Vertical,
            crate::widgets::Scroll::Horizontal,
            crate::widgets::Scroll::Both,
        ] {
            let content: El<'_> = iced_widget::Space::new().into();
            check(
                &format!("widgets::scroll({direction:?})"),
                crate::widgets::scroll(r, view, direction, content).map(drop),
            );
        }
    }
    let content = iced_widget::text_editor::Content::<()>::new();
    check(
        "widgets::TextArea::new",
        crate::widgets::TextArea::<(), ()>::new(r, &content).map(drop),
    );
    for (part, home) in [
        (r.popover.panel.clone(), "popover.panel"),
        (r.status_bar.bar.clone(), "status_bar.bar"),
        (r.toolbar.bar(WidgetState::NONE), "toolbar.bar"),
        (r.card.container(WidgetState::NONE), "card.container"),
        (r.dialog.panel.clone(), "dialog.panel"),
        (r.tooltip.panel.clone(), "tooltip.panel"),
        (r.menu.panel(WidgetState::NONE), "menu.panel"),
    ] {
        let content: El<'_> = iced_widget::Space::new().into();
        check(
            &format!("widgets::part_box({home})"),
            crate::widgets::part_box(&part, home, None, content).map(drop),
        );
    }
    type BoxFn = fn(&ResolvedTheme, El<'static>) -> crate::Mapped<El<'static>>;
    let boxes: [(&str, BoxFn); 5] = [
        ("widgets::popover", |r, c| crate::widgets::popover(r, c)),
        ("widgets::status_bar", |r, c| {
            crate::widgets::status_bar(r, c)
        }),
        ("widgets::tool_bar", |r, c| crate::widgets::tool_bar(r, c)),
        ("widgets::card", |r, c| crate::widgets::card(r, c)),
        ("widgets::dialog", |r, c| crate::widgets::dialog(r, c)),
    ];
    for (name, make) in boxes {
        check(name, make(r, iced_widget::Space::new().into()).map(drop));
    }
    let (base, content): (El<'_>, El<'_>) = (
        iced_widget::Space::new().into(),
        iced_widget::Space::new().into(),
    );
    check(
        "widgets::Dialog::new",
        crate::widgets::Dialog::new(r, base, content).map(drop),
    );
    for enabled in [true, false] {
        check(
            "widgets::tool_separator",
            crate::widgets::tool_separator::<(), ()>(r, enabled).map(drop),
        );
    }
    for accept in [true, false] {
        check(
            "widgets::dialog_button_icon",
            crate::widgets::dialog_button_icon(r, accept).map(drop),
        );
    }
    for tip in ["", "Tip"] {
        let content: El<'_> = iced_widget::Space::new().into();
        let position = iced_widget::tooltip::Position::Top;
        check(
            "widgets::Tooltip::new",
            crate::widgets::Tooltip::<(), ()>::new(r, content, tip, position).map(drop),
        );
    }
    for (state, title) in [
        (WidgetState::NONE, None),
        (WidgetState::NONE, Some("")),
        (WidgetState::DISABLED, Some("")),
    ] {
        let content: El<'_> = iced_widget::Space::new().into();
        check(
            "widgets::group_box",
            crate::widgets::group_box(r, state, title, content).map(drop),
        );
    }
    for message in [None, Some(|_| ())] {
        let content = |_| -> El<'_> { iced_widget::Space::new().into() };
        check(
            "widgets::group_box_checkable",
            crate::widgets::group_box_checkable(r, "", true, message, content).map(drop),
        );
    }
    #[cfg(feature = "iced_aw")]
    {
        let space = || -> El<'_> { iced_widget::Space::new().into() };
        let frame = iced_aw::widget::LabeledFrame::new(space(), space());
        check(
            "widgets::labeled_frame",
            crate::widgets::labeled_frame(r, frame).map(drop),
        );
        let bar = iced_aw::widget::SlideBar::new(0.0..=1.0_f32, 0.0, |_| ());
        check(
            "widgets::slide_bar",
            crate::widgets::slide_bar(r, bar).map(drop),
        );
    }
    check(
        "widgets::close_button",
        crate::widgets::close_button::<(), ()>(r, ()).map(drop),
    );
    for checked in [
        crate::widgets::Checked::Off,
        crate::widgets::Checked::On,
        crate::widgets::Checked::Mixed,
    ] {
        check(
            "widgets::Checkbox::new",
            crate::widgets::Checkbox::<(), ()>::new(r, "", checked).map(drop),
        );
    }
    for selected in [false, true] {
        check(
            "widgets::Radio::new",
            crate::widgets::Radio::<(), ()>::new(r, "", selected).map(drop),
        );
    }
    for (expanded, hovered) in [(false, false), (true, true)] {
        check(
            "widgets::expander_arrow",
            crate::widgets::expander_arrow::<(), ()>(r, expanded, hovered).map(drop),
        );
    }
    for flag in [false, true] {
        check(
            "styles::button_flat",
            styles::button_flat(r, flag).map(drop),
        );
        check(
            "styles::button_toggle",
            styles::button_toggle(r, flag).map(drop),
        );
        check(
            "styles::toolbar_button",
            styles::toolbar_button(r, flag).map(drop),
        );
        check(
            "styles::segmented_control",
            styles::segmented_control(r, flag).map(drop),
        );
        check(
            "styles::segment_separator",
            styles::segment_separator(r, flag).map(drop),
        );
        for position in [
            SegmentPosition::First,
            SegmentPosition::Middle,
            SegmentPosition::Last,
            SegmentPosition::Only,
        ] {
            check(
                "styles::segment",
                styles::segment(r, flag, position).map(drop),
            );
        }
    }
    check("styles::expander", styles::expander(r).map(drop));
    check("styles::text_input", styles::text_input(r).map(drop));
    check("styles::text_editor", styles::text_editor(r).map(drop));
    check("styles::checkbox", styles::checkbox(r).map(drop));
    check(
        "styles::checkbox_over",
        styles::checkbox_over(r, backdrop).map(drop),
    );
    check("styles::radio", styles::radio(r).map(drop));
    check("styles::toggler", styles::toggler(r).map(drop));
    check(
        "styles::toggler_over",
        styles::toggler_over(r, backdrop).map(drop),
    );
    check("styles::pick_list", styles::pick_list(r).map(drop));
    check("styles::menu", styles::menu(r).map(drop));
    check("styles::slider", styles::slider(r).map(drop));
    check(
        "styles::vertical_slider",
        styles::vertical_slider(r).map(drop),
    );
    for view in [WidgetState::NONE, WidgetState::UNFOCUSED_VIEW] {
        check("styles::scrollable", styles::scrollable(r, view).map(drop));
    }
    let _ = styles::scrollbar(r);
    let _ = styles::rule(r);
    check(
        "styles::expander_frame",
        styles::expander_frame(r).map(drop),
    );
    check("styles::progress_bar", styles::progress_bar(r).map(drop));
    check("styles::toolbar_rule", styles::toolbar_rule(r).map(drop));
    check("styles::pane_grid", styles::pane_grid(r).map(drop));
    check("styles::tooltip", styles::tooltip(r).map(drop));
    check(
        "styles::container_card",
        styles::container_card(r).map(drop),
    );
    check("styles::dialog", styles::dialog(r).map(drop));
    check("styles::toolbar", styles::toolbar(r).map(drop));
    check("styles::application", styles::application(r).map(drop));
    #[cfg(feature = "iced_aw")]
    {
        check("styles::aw::card", styles::aw::card(r).map(drop));
        check("styles::aw::menu", styles::aw::menu(r).map(drop));
        check("styles::aw::tab_bar", styles::aw::tab_bar(r).map(drop));
        check("styles::aw::sidebar", styles::aw::sidebar(r).map(drop));
        check(
            "styles::aw::selection_list",
            styles::aw::selection_list(r).map(drop),
        );
        use native_theme::StatusKind;
        for kind in [
            StatusKind::Error,
            StatusKind::Warning,
            StatusKind::Success,
            StatusKind::Information,
        ] {
            check(
                &format!("styles::aw::badge({kind:?})"),
                styles::aw::badge(r, kind).map(drop),
            );
        }
        check(
            "styles::aw::labeled_frame",
            styles::aw::labeled_frame(r).map(drop),
        );
        check(
            "styles::aw::date_picker",
            styles::aw::date_picker(r).map(drop),
        );
        check(
            "styles::aw::color_picker",
            styles::aw::color_picker(r).map(drop),
        );
        check(
            "styles::aw::time_picker",
            styles::aw::time_picker(r).map(drop),
        );
        let _ = styles::aw::spinner(r);
    }
}

/// [`failures`] of each theme, named, in one list.
fn all_failures(themes: impl IntoIterator<Item = (String, ResolvedTheme)>) -> Vec<String> {
    themes
        .into_iter()
        .flat_map(|(name, r)| {
            failures(&r)
                .into_iter()
                .map(move |failure| format!("{name}: {failure}"))
        })
        .collect()
}

/// The presets, each in every context, with `patch` laid over each and
/// `edit` run on the resolved theme.
fn every_preset_with(
    label: &str,
    patch: &ThemePatch,
    edit: impl Fn(&mut ResolvedTheme),
) -> Vec<(String, ResolvedTheme)> {
    let mut out = Vec::new();
    for &preset in Preset::ALL {
        for ctx in every_context() {
            let mut r = Theme::preset(preset)
                .with_patch(patch.clone())
                .resolve(&ctx);
            edit(&mut r);
            out.push((
                format!(
                    "{label}{} {:?} {:?} active={}",
                    preset.as_str(),
                    ctx.scheme,
                    ctx.contrast,
                    ctx.window_active
                ),
                r,
            ));
        }
    }
    out
}

/// The one colour the patches state.
const LINE: Color = Color::new(0.2, 0.3, 0.9, 1.0);

/// A stroke 1 px wide on the edge `side` names (0 top, 1 right, 2 bottom,
/// 3 left) and none on the other three, which no toolkit border of one
/// width draws.
fn one_edge(side: usize) -> Stroke {
    let at = |i: usize| {
        if i == side {
            StrokeSide {
                width: 1.0,
                paint: Paint::Solid(LINE),
            }
        } else {
            StrokeSide {
                width: 0.0,
                paint: Paint::None,
            }
        }
    };
    Stroke::sides(at(0), at(1), at(2), at(3), StrokeAlign::Inside)
}

/// A patch that states `part` on every part of every widget a patch
/// reaches.
fn every_part(part: &PartPatch) -> ThemePatch {
    let p = || part.clone();
    let mut patch = ThemePatch::new()
        .button(ButtonRule::new().body(p()))
        .input(InputRule::new().field(p()))
        .text_area(InputRule::new().field(p()))
        .checkbox(CheckboxRule::new().indicator(p()))
        .radio(RadioRule::new().indicator(p()).dot(p()))
        .switch(SwitchRule::new().track(p()).thumb(p()))
        .slider(
            SliderRule::new()
                .track(p())
                .active_track(p())
                .thumb(p())
                .tick(p()),
        )
        .progress_bar(ProgressBarRule::new().track(p()).fill(p()))
        .scrollbar(ScrollbarRule::new().track(p()).thumb(p()))
        .tab(
            TabRule::new()
                .bar(p())
                .tab(p())
                .indicator(p())
                .close_button(p()),
        )
        .menu(MenuRule::new().panel(p()).item(p()).separator(p()))
        .menu_bar(MenuBarRule::new().bar(p()).item(p()))
        .list(
            ListRule::new()
                .container(p())
                .row(p())
                .highlight(p())
                .header(p())
                .header_separator(p()),
        )
        .sidebar(SidebarRule::new().container(p()).item(p()))
        .toolbar(ToolbarRule::new().bar(p()).button(p()).separator(p()))
        .combo_box(ComboBoxRule::new().field(p()))
        .segmented_control(
            SegmentedControlRule::new()
                .track(p())
                .segment(p())
                .separator(p()),
        )
        .expander(ExpanderRule::new().container(p()).header(p()))
        .card(CardRule::new().container(p()))
        .splitter(SplitterRule::new().handle(p()))
        .link(LinkRule::new().container(p()));
    let widgets = std::mem::take(&mut patch.widget_rules)
        .status_bar(native_theme::StatusBarPatch::new().bar(p()).separator(p()))
        .popover(native_theme::PopoverPatch::new().panel(p()).arrow(p()))
        .dialog(native_theme::DialogPatch::new().panel(p()))
        .tooltip(native_theme::TooltipPatch::new().panel(p()));
    patch.widget_rules(widgets)
}

/// Two outer layers, as KDE's menu states two (K1).
fn two_layers() -> Arc<[ShadowLayer]> {
    let layer = |offset_y, blur, alpha| ShadowLayer {
        offset_x: 0.0,
        offset_y,
        blur,
        spread: 0.0,
        color: Color::new(0.0, 0.0, 0.0, alpha),
        inset: false,
    };
    Arc::from([layer(1.0, 2.0, 0.2), layer(4.0, 12.0, 0.1)])
}

/// A patch that states two shadow layers on every panel and the tooltip.
fn shadowed_panels() -> ThemePatch {
    let shadow = || PartPatch::new().shadows(Some(two_layers()));
    let patch = ThemePatch::new()
        .menu(MenuRule::new().panel(shadow()))
        .card(CardRule::new().container(shadow()));
    let mut patch = patch;
    let widgets = std::mem::take(&mut patch.widget_rules)
        .popover(native_theme::PopoverPatch::new().panel(shadow()))
        .dialog(native_theme::DialogPatch::new().panel(shadow()))
        .tooltip(native_theme::TooltipPatch::new().panel(shadow()));
    patch.widget_rules(widgets)
}

/// A patch that rings the parts that state a ring of their own (the text
/// field, the text area and the button, read at `FOCUSED`) with `stroke`,
/// inside and outside alike.
fn ringed_parts(stroke: &Stroke) -> ThemePatch {
    let ring = FocusIndicator::new(
        FocusKind::Ring,
        stroke.clone(),
        stroke.clone(),
        1.0,
        None,
        None,
    );
    let p = || PartPatch::new().focus(Some(Arc::new(ring.clone())));
    ThemePatch::new()
        .input(InputRule::new().field(p()))
        .text_area(InputRule::new().field(p()))
        .button(ButtonRule::new().body(p()))
}

/// No least width on every part a resolved theme holds as one style; a
/// ruled part's least width a patch can only state, not take away.
fn no_least_width(r: &mut ResolvedTheme) {
    let parts: [&mut PartStyle; 6] = [
        &mut r.tooltip.panel,
        &mut r.popover.panel,
        &mut r.popover.arrow,
        &mut r.dialog.panel,
        &mut r.status_bar.bar,
        &mut r.status_bar.separator,
    ];
    for part in parts {
        part.min_size[0] = None;
    }
}

#[test]
fn every_preset_maps_in_every_context() {
    let failed = all_failures(every_preset_with("", &ThemePatch::new(), |_| ()));
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

#[test]
fn every_reader_case_maps() -> Result<(), native_theme::Error> {
    let cases = native_theme::reader_cases()?;
    assert!(!cases.is_empty());
    let failed = all_failures(
        cases
            .into_iter()
            .map(|(name, theme)| (name, theme.resolve_current())),
    );
    assert!(failed.is_empty(), "{}", failed.join("\n"));
    Ok(())
}

#[test]
fn every_preset_maps_with_a_line_on_one_edge_of_every_part() {
    let failed: Vec<String> = (0..4)
        .flat_map(|side| {
            let patch = every_part(&PartPatch::new().stroke(one_edge(side)));
            all_failures(every_preset_with(&format!("edge {side}: "), &patch, |_| ()))
        })
        .collect();
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

#[test]
fn every_preset_maps_with_no_least_width() {
    let failed = all_failures(every_preset_with("", &ThemePatch::new(), no_least_width));
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

#[test]
fn every_preset_maps_with_two_shadow_layers_on_every_panel_and_the_tooltip() {
    let failed = all_failures(every_preset_with("", &shadowed_panels(), |_| ()));
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// The global ring, its inner ring and each part's own ring with a line on
/// one edge alone.
#[test]
fn every_preset_maps_with_a_focus_ring_on_one_edge() {
    let failed: Vec<String> = (0..4)
        .flat_map(|side| {
            let stroke = one_edge(side);
            let patch = ringed_parts(&stroke);
            all_failures(every_preset_with(
                &format!("ring edge {side}: "),
                &patch,
                |r| {
                    r.focus_ring.stroke = stroke.clone();
                    r.focus_ring.inner_stroke = stroke.clone();
                },
            ))
        })
        .collect();
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// No least width on the ruled parts the connector sizes from: no public
/// route takes one away (a `PartPatch`'s `min_size` keeps a `None`
/// dimension, a theme file is a preset patched, and a resolved widget's
/// rules are the core's own), so their readers are mapped with none, and
/// give iced's own: its scroll bar 10 wide (iced_widget 0.14.2
/// `src/scrollable.rs:330-340`), and its toggler at `DEFAULT_SIZE` 16, a
/// track twice as wide, a thumb inset by `(0.1 * 16).round()` on each side
/// (`src/toggler.rs:111`, `:287`, `:444-455`, `:611`).
#[test]
fn every_ruled_least_width_maps_when_unstated() -> Result<(), crate::Unmapped> {
    assert_eq!(super::scrollbar_groove_width_of(None)?, 10.0);
    #[cfg(feature = "widgets")]
    assert_eq!(
        super::switch_look_of([None, None], [None, None], [None, None]),
        crate::SwitchLook {
            track_width: 32.0,
            track_height: 16.0,
            thumb_diameter: 12.0,
            unchecked_thumb_diameter: 12.0,
        }
    );
    Ok(())
}
