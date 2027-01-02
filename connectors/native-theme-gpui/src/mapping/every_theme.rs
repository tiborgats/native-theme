//! Every theme maps (0.8.3 spec, the gpui part, G1's first step; C10): every
//! preset in every scheme, contrast and window state, and every reader's test
//! data (`native_theme::reader_cases`, the core's private feature
//! `__reader-cases`), goes through `to_theme`, every builder and every
//! `…Look::of` without an [`Unmapped`]; the first one met is named. So does
//! each preset patched with what no preset of today holds: a line on one edge
//! of every part, no least width, and a shadow of two layers on every panel
//! and the tooltip.
//!
//! A least width of a ruled part (`button.body`, `combo_box.field`, the
//! progress bar's track, the tab, the switch's track, the scroll bar) has no
//! public route: a patch only states, and a resolved theme's ruled part is a
//! query. The toolkit's side of those is mapped with no least width by the
//! tests of `crate::toolkit::geometry` and of the widgets.

use std::sync::Arc;

use gpui::TestAppContext;
use native_theme::{
    ButtonRule, CardRule, CheckboxRule, Color, ComboBoxRule, Contrast, DialogPatch, ExpanderRule,
    InputRule, LinkRule, ListRule, MenuBarRule, MenuRule, Paint, PartPatch, PopoverPatch, Preset,
    ProgressBarRule, RadioRule, ResolvedTheme, ScrollbarRule, SegmentedControlRule, ShadowLayer,
    SidebarRule, SliderRule, SplitterRule, StatusBarPatch, Stroke, StrokeAlign, StrokeSide,
    StyleQuery, SwitchRule, TabRule, Theme, ThemeContext, ThemePatch, ToolbarRule, TooltipPatch,
    WidgetState,
};

use super::Unmapped;

/// What [`failures`] has called and what failed, each failure named
/// `<label>: <function>: <error>`.
#[derive(Default)]
struct Run {
    called: Vec<String>,
    failed: Vec<String>,
}

/// Call each `crate::` function that returns a [`super::Mapped`], recording
/// its name, and its error as a failure.
macro_rules! succeeds {
    ($run:expr, $label:expr, $name:expr, $result:expr) => {{
        $run.called.push(String::from($name));
        if let Err(e) = $result {
            $run.failed.push(format!("{}: {}: {e}", $label, $name));
        }
    }};
}

/// [`succeeds`] for a `crate::` function that names, as an
/// `Option<Unmapped>`, what of the theme it cannot draw.
macro_rules! draws {
    ($run:expr, $label:expr, $name:expr, $unmapped:expr) => {{
        $run.called.push(String::from($name));
        if let Some(e) = $unmapped {
            let e: Unmapped = e;
            $run.failed.push(format!("{}: {}: {e}", $label, $name));
        }
    }};
}

/// [`succeeds`] for each `crate::geometry` builder of the form
/// `fn(&ResolvedTheme) -> Mapped<T>`.
macro_rules! geometry_succeeds {
    ($run:expr, $label:expr, $r:expr, [$($name:ident),* $(,)?]) => {
        $(
            succeeds!(
                $run,
                $label,
                concat!("geometry::", stringify!($name)),
                super::geometry::$name($r)
            );
        )*
    };
}

/// The names of the top-level `pub fn`s of the source `src` that take a
/// resolved theme, `r`, and return a [`super::Mapped`], each after
/// `module::`. The readers of one part's fill, `fill_of` and
/// `state_fill_of`, are asked of every fill a preset states instead
/// (`no_bundled_preset_states_a_fill_gpui_cannot_paint`).
fn mapped_fns(module: &str, src: &str) -> Vec<String> {
    src.lines()
        .filter(|line| line.contains("-> Mapped<") && line.contains("(r: &ResolvedTheme"))
        .filter_map(|line| line.strip_prefix("pub fn "))
        .filter_map(|rest| rest.split(['(', '<']).next())
        .map(|name| format!("{module}::{name}"))
        .collect()
}

/// The `crate::geometry` builders that return a [`super::Mapped`], each
/// after `geometry::`: each entry `name -> Type;` of the source `src`'s
/// `builders!` invocation, which declares one apiece, the entries' doc
/// comments aside, and each of its [`mapped_fns`].
fn geometry_fns(src: &str) -> Vec<String> {
    let invoked = src
        .split_once("\nbuilders! {\n")
        .and_then(|(_, rest)| rest.split_once("\n}\n"))
        .map_or("", |(entries, _)| entries);
    invoked
        .lines()
        .map(str::trim)
        .filter(|line| !line.starts_with("//"))
        .filter_map(|line| line.split_once(" -> "))
        .map(|(name, _)| format!("geometry::{name}"))
        .chain(mapped_fns("geometry", src))
        .collect()
}

/// How many builders [`geometry_fns`] finds in mapping/geometry.rs: its 62
/// `builders!` entries and the 13 `pub fn`s that return a
/// [`super::Mapped`]. A count below it is a reader that lost some, and a
/// test that would no longer call them.
const GEOMETRY_FNS: usize = 75;

/// Every `crate::` function of `r` that can report an [`Unmapped`] source,
/// called on `r` (and `geometry::title_bar_inactive` on `inactive`, the same
/// theme for an inactive window), into `run`.
fn failures(
    label: &str,
    r: &ResolvedTheme,
    inactive: &ResolvedTheme,
    cx: &mut TestAppContext,
    run: &mut Run,
) {
    succeeds!(run, label, "root::to_theme", super::to_theme(r));
    succeeds!(
        run,
        label,
        "root::is_dark_resolved",
        super::is_dark_resolved(r)
    );
    succeeds!(run, label, "root::font_weight", super::font_weight(r));
    succeeds!(run, label, "root::root_text", super::root_text(r));
    succeeds!(
        run,
        label,
        "root::mono_font_weight",
        super::mono_font_weight(r)
    );
    succeeds!(
        run,
        label,
        "root::dialog_button_order",
        super::dialog_button_order(r)
    );
    succeeds!(
        run,
        label,
        "root::scrollbar_groove_width",
        super::scrollbar_groove_width(r)
    );
    succeeds!(
        run,
        label,
        "root::selection_inactive_background",
        super::selection_inactive_background(r)
    );
    succeeds!(
        run,
        label,
        "root::selection_inactive_text_color",
        super::selection_inactive_text_color(r)
    );
    succeeds!(
        run,
        label,
        "root::list_header_hover_background",
        super::list_header_hover_background(r)
    );
    succeeds!(
        run,
        label,
        "root::list_header_active_background",
        super::list_header_active_background(r)
    );
    succeeds!(
        run,
        label,
        "root::focus_ring_width",
        super::focus_ring_width(r)
    );
    draws!(
        run,
        label,
        "root::body_text_unmapped",
        super::body_text_unmapped(r)
    );
    succeeds!(
        run,
        label,
        "base_layer::scrollbar_geometry",
        super::base_layer::scrollbar_geometry(r)
    );
    succeeds!(
        run,
        label,
        "base_layer::resizable_theme",
        super::base_layer::resizable_theme(r)
    );
    succeeds!(
        run,
        label,
        "variants::switch_color",
        super::variants::switch_color(r)
    );
    geometry_succeeds!(
        run,
        label,
        r,
        [
            button,
            button_label,
            toggle,
            input,
            text_area,
            text_area_xsmall,
            editor,
            inline_code,
            blockquote,
            list_marker,
            input_token,
            input_token_selected,
            menu_item,
            list_item,
            tooltip,
            tooltip_content,
            popover,
            status_bar,
            dialog,
            dialog_entrance,
            dialog_placement,
            input_group_button,
            dialog_footer,
            dialog_title,
            dialog_description,
            list,
            table,
            progress,
            group_box_content,
            accordion_title,
            accordion,
            accordion_hover,
            checkbox,
            radio,
            select,
            combobox,
            title_bar,
            toolbar,
            spinner_size,
            data_table_size,
            list_header_height,
            data_table_bordered,
            icon_size_toolbar,
            icon_size_small,
            icon_size_large,
            icon_size_dialog,
            icon_size_panel,
            scrollbar_gutter,
            dialog_max_width,
            paragraph_gap,
            input_height,
            button_disabled,
            button_checked,
            toolbar_button_rest,
            toolbar_button_checked,
            group_box,
            tag,
            default_button_rest,
            list_item_selected,
            link,
            widget_gap,
            container_margin,
            window_margin,
            section_gap,
            calendar,
        ]
    );
    succeeds!(
        run,
        label,
        "geometry::title_bar_inactive",
        super::geometry::title_bar_inactive(r, inactive)
    );
    succeeds!(
        run,
        label,
        "geometry::sidebar",
        super::geometry::sidebar(r, gpui::px(1280.0))
    );
    succeeds!(
        run,
        label,
        "geometry::ghost_button_rest",
        super::geometry::ghost_button_rest(r)
    );
    succeeds!(
        run,
        label,
        "geometry::ghost_button_rest_own_padding",
        super::geometry::ghost_button_rest_own_padding(r)
    );
    succeeds!(
        run,
        label,
        "geometry::ghost_button_checked",
        super::geometry::ghost_button_checked(r)
    );
    succeeds!(
        run,
        label,
        "geometry::toolbar_button_disabled",
        super::geometry::toolbar_button_disabled(r)
    );
    for kind in [
        native_theme::StatusKind::Information,
        native_theme::StatusKind::Success,
        native_theme::StatusKind::Warning,
        native_theme::StatusKind::Error,
    ] {
        succeeds!(
            run,
            label,
            "geometry::status_tag",
            super::geometry::status_tag(r, kind)
        );
    }
    for disabled in [false, true] {
        succeeds!(
            run,
            label,
            "geometry::input_fill",
            super::geometry::input_fill(r, disabled)
        );
        succeeds!(
            run,
            label,
            "geometry::combo_box_fill",
            super::geometry::combo_box_fill(r, disabled)
        );
        succeeds!(
            run,
            label,
            "geometry::toggle_checked",
            super::geometry::toggle_checked(r, disabled)
        );
    }
    for state in [WidgetState::NONE, WidgetState::DISABLED] {
        for ix in 0..3 {
            let at = StyleQuery::new(state).position(super::segment_position(ix, 3));
            succeeds!(
                run,
                label,
                "geometry::toggle_segment_checked",
                super::geometry::toggle_segment_checked(r, at)
            );
        }
    }
    #[cfg(feature = "widgets")]
    widget_failures(label, r, run);
    cx.update(|cx| {
        succeeds!(
            run,
            label,
            "variants::bordered_button",
            super::variants::bordered_button(r, cx)
        );
        succeeds!(
            run,
            label,
            "variants::toolbar_button",
            super::variants::toolbar_button(r, cx)
        );
        succeeds!(
            run,
            label,
            "variants::default_button",
            super::variants::default_button(r, cx)
        );
        succeeds!(
            run,
            label,
            "variants::ghost_button",
            super::variants::ghost_button(r, cx)
        );
        succeeds!(run, label, "root::apply", super::apply(r, cx));
    });
}

/// [`failures`]' part for the looks of the feature `widgets`.
#[cfg(feature = "widgets")]
fn widget_failures(label: &str, r: &ResolvedTheme, run: &mut Run) {
    use crate::widgets::{
        CheckboxLook, ProgressBarLook, SeparatorLook, SliderLook, SpinnerLook, SwitchLabelFont,
        SwitchLook, TabLook, ThumbOutline,
    };
    use gpui_component::Size;

    for disabled in [false, true] {
        for checked in [false, true] {
            succeeds!(
                run,
                label,
                "CheckboxLook::of",
                CheckboxLook::of(r, checked, disabled)
            );
            succeeds!(
                run,
                label,
                "CheckboxLook::radio",
                CheckboxLook::radio(r, checked, disabled)
            );
            succeeds!(
                run,
                label,
                "SwitchLook::of",
                SwitchLook::of(r, checked, disabled)
            );
        }
        succeeds!(
            run,
            label,
            "CheckboxLook::mixed",
            CheckboxLook::mixed(r, disabled)
        );
        succeeds!(
            run,
            label,
            "ThumbOutline::of",
            ThumbOutline::of(r, disabled)
        );
        succeeds!(run, label, "SliderLook::of", SliderLook::of(r, disabled));
    }
    succeeds!(run, label, "ProgressBarLook::of", ProgressBarLook::of(r));
    succeeds!(run, label, "TabLook::of", TabLook::of(r));
    succeeds!(run, label, "SeparatorLook::of", SeparatorLook::of(r));
    succeeds!(run, label, "SpinnerLook::of", SpinnerLook::of(r));
    for size in [Size::XSmall, Size::Small, Size::Medium, Size::Large] {
        succeeds!(
            run,
            label,
            "SpinnerLook::of_size",
            SpinnerLook::of_size(r, size)
        );
    }
    succeeds!(run, label, "SwitchLabelFont::of", SwitchLabelFont::of(r));
    draws!(
        run,
        label,
        "widgets::focus_ring_unmapped",
        crate::widgets::focus_ring_unmapped(r)
    );
    draws!(
        run,
        label,
        "CheckboxLook::focus_unmapped",
        CheckboxLook::focus_unmapped(r)
    );
    draws!(
        run,
        label,
        "CheckboxLook::radio_focus_unmapped",
        CheckboxLook::radio_focus_unmapped(r)
    );
    draws!(
        run,
        label,
        "widgets::part_rings_unmapped",
        crate::widgets::part_rings_unmapped(r)
    );
    draws!(
        run,
        label,
        "SwitchLook::glyphs_unmapped",
        SwitchLook::glyphs_unmapped(r)
    );
}

/// Every scheme, contrast and window state.
fn every_context() -> Vec<ThemeContext> {
    let mut out = Vec::new();
    for base in [ThemeContext::light(), ThemeContext::dark()] {
        for contrast in [Contrast::Normal, Contrast::Increased, Contrast::High] {
            for window_active in [true, false] {
                out.push(
                    base.clone()
                        .with_contrast(contrast)
                        .with_window_active(window_active),
                );
            }
        }
    }
    out
}

/// `theme` in every context, each resolved and edited by `edit`, through
/// [`failures`] under the label `name`.
fn map_all(
    name: &str,
    theme: &Theme,
    edit: &dyn Fn(&mut ResolvedTheme),
    cx: &mut TestAppContext,
    run: &mut Run,
) {
    for ctx in every_context() {
        let mut r = theme.resolve(&ctx);
        let mut inactive = theme.resolve(&ctx.clone().with_window_active(false));
        edit(&mut r);
        edit(&mut inactive);
        let label = format!(
            "{name} {:?} {:?} active={}",
            ctx.scheme, ctx.contrast, ctx.window_active
        );
        failures(&label, &r, &inactive, cx, run);
    }
}

/// Every preset patched by `patch` and edited by `edit` through [`map_all`];
/// the failures, one per line.
fn every_preset_with(
    label: &str,
    patch: &ThemePatch,
    edit: &dyn Fn(&mut ResolvedTheme),
    cx: &mut TestAppContext,
) -> Vec<String> {
    cx.update(gpui_component::init);
    let mut run = Run::default();
    for &preset in Preset::ALL {
        let theme = Theme::preset(preset).with_patch(patch.clone());
        map_all(
            &format!("{label}{}", preset.as_str()),
            &theme,
            edit,
            cx,
            &mut run,
        );
    }
    run.failed
}

/// The one colour the patches state. Test data, no platform's value.
const LINE: Color = Color::new(0.2, 0.3, 0.9, 1.0);

/// A stroke 1 px wide on the edge `side` names (0 top, 1 right, 2 bottom,
/// 3 left) and none on the other three, which no gpui border of one colour
/// draws. Test data, no platform's value.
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
        .combo_box(ComboBoxRule::new().field(p()).list(p()))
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
        .status_bar(StatusBarPatch::new().bar(p()).separator(p()))
        .popover(PopoverPatch::new().panel(p()).arrow(p()))
        .dialog(DialogPatch::new().panel(p()))
        .tooltip(TooltipPatch::new().panel(p()));
    patch.widget_rules(widgets)
}

/// Two outer layers of two colours, one with a negative spread and a
/// fractional offset, the forms KDE's shadows take (kde-more.md K1, K8).
/// Test data, no platform's value.
fn two_layers() -> Arc<[ShadowLayer]> {
    let layer = |offset_y, blur, spread, color| ShadowLayer {
        offset_x: 0.0,
        offset_y,
        blur,
        spread,
        color,
        inset: false,
    };
    Arc::from([
        layer(0.71, 3.0, -2.0, Color::new(0.0, 0.0, 0.0, 0.3)),
        layer(4.0, 12.0, 0.0, Color::new(0.2, 0.0, 0.4, 0.15)),
    ])
}

/// A patch that states two shadow layers on every panel and the tooltip:
/// the menu's panel, the popover's, the dialog's, the card, the drop-down's
/// list and the tooltip's panel.
fn shadowed_panels() -> ThemePatch {
    let shadow = || PartPatch::new().shadows(Some(two_layers()));
    let mut patch = ThemePatch::new()
        .menu(MenuRule::new().panel(shadow()))
        .card(CardRule::new().container(shadow()))
        .combo_box(ComboBoxRule::new().list(shadow()));
    let widgets = std::mem::take(&mut patch.widget_rules)
        .popover(PopoverPatch::new().panel(shadow()))
        .dialog(DialogPatch::new().panel(shadow()))
        .tooltip(TooltipPatch::new().panel(shadow()));
    patch.widget_rules(widgets)
}

/// No least width, nor a greatest one, on every part a resolved theme holds
/// as one style; a ruled part's least width a patch can only state, not
/// take away.
fn no_least_width(r: &mut ResolvedTheme) {
    for part in [
        &mut r.tooltip.panel,
        &mut r.popover.panel,
        &mut r.popover.arrow,
        &mut r.dialog.panel,
        &mut r.status_bar.bar,
        &mut r.status_bar.separator,
    ] {
        part.min_size[0] = None;
        part.max_size[0] = None;
    }
}

/// Every `crate::` function that can report an [`Unmapped`] source succeeds
/// on every bundled preset in every scheme, contrast and window state: a
/// value the preset leaves unstated keeps the toolkit's own
/// (docs/archive/v0.8.0-spec.md §10, rule 0) rather than failing the call.
/// The functions the sources declare are all called.
#[gpui::test]
fn every_preset_maps_in_every_context(cx: &mut TestAppContext) {
    cx.update(gpui_component::init);
    let mut run = Run::default();
    for &preset in Preset::ALL {
        map_all(
            preset.as_str(),
            &Theme::preset(preset),
            &|_| (),
            cx,
            &mut run,
        );
    }
    let geometry = geometry_fns(include_str!("geometry.rs"));
    assert!(
        geometry.len() >= GEOMETRY_FNS,
        "mapping/geometry.rs's builders could not all be read: {geometry:?}"
    );
    let public: Vec<String> = mapped_fns("root", include_str!("../mapping.rs"))
        .into_iter()
        .chain(mapped_fns("base_layer", include_str!("base_layer.rs")))
        .chain(mapped_fns("variants", include_str!("variants.rs")))
        .chain(geometry)
        .collect();
    let missing: Vec<&String> = public.iter().filter(|n| !run.called.contains(n)).collect();
    assert!(
        !public.is_empty() && missing.is_empty(),
        "crate:: functions not called: {missing:?}"
    );
    assert!(run.failed.is_empty(), "{}", run.failed.join("\n"));
}

/// Every reader's test data maps in every context, and the cases hold each
/// reader of this platform.
#[gpui::test]
fn every_reader_case_maps(cx: &mut TestAppContext) {
    cx.update(gpui_component::init);
    let cases = native_theme::reader_cases();
    assert!(cases.is_ok(), "{:?}", cases.as_ref().err());
    let cases = cases.unwrap_or_default();
    let linux = ["GNOME: ", "KDE: "];
    for reader in ["Windows: ", "macOS: "]
        .into_iter()
        .chain(linux.into_iter().filter(|_| cfg!(target_os = "linux")))
    {
        assert!(
            cases.iter().any(|(name, _)| name.starts_with(reader)),
            "no case of {reader}"
        );
    }
    let mut run = Run::default();
    for (name, theme) in &cases {
        map_all(name, theme, &|_| (), cx, &mut run);
    }
    assert!(run.failed.is_empty(), "{}", run.failed.join("\n"));
}

/// The box of a check box and a switch's track, which macos-monterey fills in
/// gradients, are filled in one colour here: a frame alone paints gradients,
/// and none draws a line on one edge of a box with round corners, which such
/// a fill is reported for.
#[gpui::test]
fn every_preset_maps_with_a_line_on_one_edge_of_every_part(cx: &mut TestAppContext) {
    let mut failed = Vec::new();
    let filled = || PartPatch::new().fill(Paint::Solid(LINE));
    for side in 0..4 {
        let patch = every_part(&PartPatch::new().stroke(one_edge(side)))
            .checkbox(CheckboxRule::new().indicator(filled()))
            .switch(SwitchRule::new().track(filled()));
        failed.extend(every_preset_with(
            &format!("edge {side}: "),
            &patch,
            &|_| (),
            cx,
        ));
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

#[gpui::test]
fn every_preset_maps_with_two_shadow_layers_on_every_panel_and_the_tooltip(
    cx: &mut TestAppContext,
) {
    let failed = every_preset_with("", &shadowed_panels(), &|_| (), cx);
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

#[gpui::test]
fn every_preset_maps_with_no_least_width(cx: &mut TestAppContext) {
    let failed = every_preset_with("", &ThemePatch::new(), &no_least_width, cx);
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}
