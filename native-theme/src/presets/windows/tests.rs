use super::*;

use crate::preset::Theme;
use crate::query::{
    ButtonQuery, CalendarQuery, ListQuery, MotionPreference, StatusQuery, StyleQuery,
};
use crate::style::{PartStated, fade_states};
use crate::window::WindowState;

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn both_schemes() -> [ResolvedTheme; 2] {
    [ThemeContext::light(), ThemeContext::dark()]
        .map(|ctx| Theme::preset(Preset::Windows11).resolve(&ctx))
}

/// The status bar states no line: WinUI 3 has no status-bar control (platform-facts.md §2.14,
/// windows.md V4), so `← defaults.border` is no source for one.
#[test]
fn the_status_bar_states_no_line() {
    for theme in both_schemes() {
        let bar = &theme.status_bar.bar;
        assert!(!bar.stated.contains(crate::style::PartStated::STROKE));
        assert_eq!(bar.stroke, Stroke::None);
    }
}

/// What no source gives stays unstated: a tag, which WinUI does not have (windows.md E96).
#[test]
fn a_tag_without_a_source_is_unstated() {
    for theme in both_schemes() {
        assert_eq!(theme.tag, TagWidget::unstated(WidgetOrigin::Native));
    }
}

/// The motions drawn in the Windows run (windows-rows.md W-136 to W-139): a flyout and the
/// calendar fade in over 83 ms after 83 while they slide 50 to their place over 367 ms, at their
/// full size; the flyout fades out over 83 ms and the calendar is gone at once, not as a menu; a
/// tooltip fades over 167 ms both ways, from 105 ms after the pointer left; a progress bar's fill
/// moves over the 367 ms. With the animations off all of it is there and gone at once.
#[test]
fn the_popups_and_the_progress_bar_move_as_drawn() {
    let linear = |duration_ms, delay_ms| Transition {
        duration_ms,
        delay_ms,
        timing: Timing::Linear,
    };
    let moves = |duration_ms| Transition {
        duration_ms,
        delay_ms: 0,
        timing: Timing::CubicBezier(0.1, 0.9, 0.2, 1.0),
    };
    for (preference, shows, goes, fades, moved, slide) in [
        (
            MotionPreference::Full,
            linear(83, 83),
            linear(83, 0),
            linear(167, 0),
            moves(367),
            Some(PanelSlide::new(50.0, moves(367))),
        ),
        (
            MotionPreference::Reduced,
            linear(0, 0),
            linear(0, 0),
            linear(0, 0),
            moves(0),
            None,
        ),
    ] {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let theme = Theme::preset(Preset::Windows11).resolve(&ctx.with_motion(preference));
            let (popover, calendar) = (&theme.popover, &theme.calendar);
            for panel in [&popover.panel, &calendar.popup] {
                assert_eq!(panel.transition, Some(shows), "{preference:?}");
            }
            assert_eq!(popover.entrance_slide, slide, "{preference:?}");
            assert_eq!(calendar.popup_entrance_slide, slide, "{preference:?}");
            assert_eq!(popover.entrance_scale, Some(1.0));
            assert_eq!(popover.exit_transition, Some(goes), "{preference:?}");
            assert_eq!(calendar.popup_exit_transition, Some(AT_ONCE));
            let tooltip = &theme.tooltip;
            assert_eq!(tooltip.panel.transition, Some(fades), "{preference:?}");
            assert_eq!(tooltip.exit_transition, Some(fades), "{preference:?}");
            assert_eq!(theme.timings.tooltip_linger_ms, Some(105));
            let fill = theme.progress_bar.fill(WidgetState::NONE);
            assert_eq!(fill.transition, Some(moved), "{preference:?}");
        }
    }
}

/// A tree's arrow is the font's E70D at 8, wider and thinner than the drop-down's as it is drawn
/// at 12 (windows-rows.md W-140).
#[test]
fn a_tree_s_arrow_has_the_glyph_s_outline() {
    for theme in both_schemes() {
        let shape = MarkShape::Lines {
            lines: Arc::from([Arc::from([
                [0.15625, 0.34375],
                [0.5, 0.6875],
                [0.84375, 0.34375],
            ])]),
            round: true,
        };
        assert_ne!(theme.marks.arrow, Some(shape.clone()));
        assert_eq!(theme.tree.arrow_shape, Some(shape));
        assert_eq!(
            theme.tree.arrow(WidgetState::NONE).stroke_width,
            Some(0.0625 * 8.0)
        );
    }
}

/// An Expander's open content stands on a fill of its own, CardBackgroundFillColorSecondary, 16 in
/// from it, under high contrast on the window's colour (windows.md E26, E141); under a palette the
/// fill is the palette's at WinUI's alpha, as its other neutral fills are. No other preset states a
/// ground there.
#[test]
fn winui_fills_an_expanders_content() {
    use crate::reader::{OsColors, OsSurfaceOverrides};
    let content = |theme: &ResolvedTheme| theme.expander.content(WidgetState::NONE);
    for (theme, want) in both_schemes()
        .iter()
        .zip([srgb8(0xf6f6_f680), srgb8(0xffff_ff08)])
    {
        let content = content(theme);
        assert_eq!(content.fill, Paint::Solid(want));
        assert_eq!(content.padding, Edges::all(16.0));
    }
    let window = Color::from_srgb8(0, 0, 1, 0xff);
    let colors = OsColors {
        surfaces: Some(OsSurfaceOverrides {
            window: Some(SurfaceColors {
                background: Some(window),
                ..SurfaceColors::default()
            }),
            ..OsSurfaceOverrides::default()
        }),
        ..OsColors::default()
    };
    let high = Theme::preset(Preset::Windows11)
        .with_system_overrides(SystemOverrides {
            color_schemes: vec![((Scheme::Light, Contrast::High), colors)],
            ..SystemOverrides::default()
        })
        .resolve(&ThemeContext::light().with_contrast(Contrast::High));
    assert_eq!(content(&high).fill, Paint::Solid(window));
    for (scheme, ctx) in [
        (Scheme::Light, ThemeContext::light()),
        (Scheme::Dark, ThemeContext::dark()),
    ] {
        let p = distinct_palette(scheme);
        let want = match scheme {
            Scheme::Dark => p.foreground.mul_alpha(DARK.card_fill_secondary.a),
            Scheme::Light => p.surface_bg.mul_alpha(LIGHT.card_fill_secondary.a),
        };
        let theme = Theme::preset(Preset::Windows11)
            .with_palette(p)
            .resolve(&ctx);
        assert_eq!(content(&theme).fill, Paint::Solid(want), "{scheme:?}");
    }
    for &preset in Preset::ALL {
        let stated = content(&Theme::preset(preset).resolve_current()).stated;
        assert_eq!(stated.is_empty(), preset != Preset::Windows11, "{preset:?}");
    }
}

/// A day that cannot be chosen has one straight line over it, from the top left to the bottom right
/// of a square of 1.25 font sizes (windows.md E147); the weekdays' names are the day's text, semibold
/// (windows-rows.md W-27). No other preset states either, but that the macOS presets state the
/// names' colour (macos-rows.md MAC-61.15).
#[test]
fn a_refused_day_is_struck_through() -> TestResult {
    for (theme, color) in both_schemes()
        .iter()
        .zip([srgb8(0x0000_0072), srgb8(0xffff_ff8b)])
    {
        let calendar = &theme.calendar;
        let strike = calendar.refused_day_strike.ok_or("no line")?;
        assert_eq!(strike, DayStrike::new(color, 1.0, 1.25));
        assert_eq!(strike.line([40.0; 2], 14.0), [[11.0; 2], [29.0; 2]]);
        // A text wider than the box: the corners of the box.
        assert_eq!(strike.line([40.0, 30.0], 40.0), [[0.0; 2], [40.0, 30.0]]);
        let names = &calendar.weekday_label;
        let day = calendar.day_label(CalendarQuery::new(WidgetState::NONE));
        assert_eq!((names.weight, names.size_px), (600, day.size_px));
        assert_eq!((&names.family, names.color), (&day.family, day.color));
    }
    for &preset in Preset::ALL {
        let calendar = Theme::preset(preset).resolve_current().calendar;
        let windows = preset == Preset::Windows11;
        assert_eq!(calendar.refused_day_strike.is_some(), windows, "{preset:?}");
        let named = !calendar.weekday_label.stated.is_empty();
        let macos = matches!(
            preset,
            Preset::MacosMonterey | Preset::MacosTahoe | Preset::MacosGoldenGate
        );
        assert_eq!(named, windows || macos, "{preset:?}");
    }
    let [button_text, highlight, highlight_text, gray] =
        [2, 3, 4, 5].map(|b| Color::from_srgb8(0, 0, b, 0xff));
    let high = Theme::preset(Preset::Windows11)
        .with_system_overrides(high_contrast_system(
            button_text,
            Some([highlight, highlight_text]),
            gray,
        ))
        .resolve(&ThemeContext::light().with_contrast(Contrast::High));
    let strike = high.calendar.refused_day_strike.ok_or("no line")?;
    assert_eq!(strike.color, button_text);
    // The names and the days' numbers are of one brush, CalendarItemForeground (windows.md E130).
    let day = high
        .calendar
        .day_label(CalendarQuery::new(WidgetState::NONE));
    assert_eq!(high.calendar.weekday_label.color, button_text);
    assert_eq!(day.color, button_text);
    Ok(())
}

/// The left button's press, Ctrl alone, the control moved and the focus leaving it close a tooltip
/// (W-125, W-126). Unstated, each connector closed it by a rule of its own.
#[test]
fn a_tooltip_closes_by_winui_s_rule() {
    for theme in both_schemes() {
        assert_eq!(
            theme.tooltip.dismissal,
            Some(crate::widgets::TooltipDismissal::WinUiToolTip)
        );
    }
}

#[test]
fn the_preset_defines_the_normal_contrast_alone() {
    assert_eq!(CONTRAST_LEVELS, &[Contrast::Normal]);
    let ctx = ThemeContext::light().with_contrast(Contrast::High);
    let high = Theme::preset(Preset::Windows11).resolve(&ctx);
    assert_eq!(high.context.contrast, Contrast::Normal);
}

#[test]
fn the_constant_colours_are_their_8_bit_channels() {
    assert_eq!(LIGHT.window_foreground.to_srgb8(), [0x00, 0x00, 0x00, 0xe4]);
    assert_eq!(DARK.alt_fill_tertiary.to_srgb8(), [0xff, 0xff, 0xff, 0x0b]);
}

/// The push button's and the text field's outlines lie outside their fills
/// (`InnerBorderEdge`), the primary button's inside (`OuterBorderEdge`), as
/// a toolkit of one border colour draws them (`Stroke::prevailing`).
#[test]
fn the_default_button_and_the_text_field_fill_to_the_outline_s_inner_edge() {
    let align = |stroke: &Stroke| match stroke.prevailing() {
        Stroke::Uniform { align, .. } => Some(align),
        _ => None,
    };
    for theme in both_schemes() {
        let rest = ButtonQuery::new(WidgetState::NONE);
        for state in [
            WidgetState::NONE,
            WidgetState::HOVER,
            WidgetState::PRESSED,
            WidgetState::DISABLED,
        ] {
            assert_eq!(
                align(&theme.combo_box.field(state).stroke),
                Some(StrokeAlign::Outside),
                "{state:?}"
            );
        }
        assert_eq!(
            align(&theme.button.body(rest).stroke),
            Some(StrokeAlign::Outside)
        );
        assert_eq!(
            align(&theme.button.body(ButtonQuery::primary()).stroke),
            Some(StrokeAlign::Inside)
        );
        assert_eq!(
            align(&theme.input.field(WidgetState::NONE).stroke),
            Some(StrokeAlign::Outside)
        );
        // Focused, TextControlBorderThemeThicknessFocused = 1,1,1,2 (windows.md D22).
        let focused = theme.input.field(WidgetState::FOCUSED).stroke;
        assert!(
            matches!(&focused, Stroke::Complex(s) if s.align == StrokeAlign::Outside
                && [s.top.width, s.right.width, s.bottom.width, s.left.width] == [1.0, 1.0, 2.0, 1.0]),
            "{focused:?}"
        );
    }
}

/// The primary button is the accent's fill, at 0.9 hovered and 0.8 pressed,
/// and disabled `AccentFillColorDisabled` in `TextOnAccentFillColorDisabled`
/// (windows.md X11).
#[test]
fn a_primary_button_is_the_accent_until_disabled() {
    for (theme, c) in both_schemes()
        .iter()
        .zip([expected(Scheme::Light), expected(Scheme::Dark)])
    {
        let accent_fill = theme
            .button
            .body(ButtonQuery::new(WidgetState::CHECKED))
            .fill;
        for (state, opacity) in [
            (WidgetState::HOVER, HOVERED_ACCENT),
            (WidgetState::PRESSED, PRESSED_ACCENT),
            (WidgetState::CHECKED, 1.0),
        ] {
            let query = ButtonQuery::primary().state(state);
            assert_eq!(
                solid(&theme.button.body(query).fill),
                solid(&accent_fill).map(|accent| accent.mul_alpha(opacity)),
                "{state:?}"
            );
        }
        let disabled = ButtonQuery::primary().state(WidgetState::DISABLED);
        assert_eq!(
            theme.button.body(disabled).fill,
            Paint::Solid(c.accent_fill_disabled)
        );
        assert_eq!(theme.button.label(disabled).color, c.accent_text_disabled);
        let pressed_hover = ButtonQuery::new(WidgetState::PRESSED | WidgetState::HOVER);
        assert_eq!(
            theme.button.body(pressed_hover),
            theme.button.body(ButtonQuery::new(WidgetState::PRESSED))
        );
        let pressed_checked = ButtonQuery::new(WidgetState::PRESSED | WidgetState::CHECKED);
        assert_eq!(
            theme.button.label(pressed_checked).color,
            c.accent_text_secondary
        );
    }
}

/// A hovered primary button keeps its label and its outline at rest, as
/// WinUI's pointer-over brushes are the rest ones, and states both for the
/// pointer: without the rules the label and the outline would be at rest's
/// without a mark, as if no source gave them.
#[test]
fn a_hovered_primary_button_states_its_label_and_outline() {
    for theme in both_schemes() {
        let rest = ButtonQuery::primary();
        let hovered = rest.state(WidgetState::HOVER);
        let label = theme.button.label(hovered);
        assert_eq!(label.color, theme.button.label(rest).color);
        assert!(label.from_state.contains(crate::style::TextStated::COLOR));
        let body = theme.button.body(hovered);
        assert_eq!(body.stroke, theme.button.body(rest).stroke);
        assert!(body.from_state.contains(PartStated::STROKE));
    }
}

/// A checked box and a checked radio button change their fill under the
/// pointer ([`a_checked_or_mixed_box_hovered_and_pressed_takes_the_accent_s_secondary_and_tertiary_fills`]);
/// disabled, a checked or mixed box and a checked radio button take `AccentFillColorDisabled`
/// (#37000000 / #28FFFFFF), filled and stroked, where an unchecked one keeps
/// the disabled fill, outlined in `ControlStrongStrokeColorDisabled`
/// (CheckBox_themeresources.xaml:220, :44; RadioButton_themeresources.xaml:137,
/// :21); the mark takes `TextOnAccentFillColorDisabled` (#FFFFFF / #87FFFFFF),
/// the dot the rest's colour.
#[test]
fn a_checked_indicator_keeps_its_fill_under_the_pointer_and_its_own_when_disabled() {
    let [light, dark] = both_schemes();
    for (theme, accent_disabled, mark_disabled, colors) in [
        (
            light,
            [0, 0, 0, 0x37],
            [0xff, 0xff, 0xff, 0xff],
            expected(Scheme::Light),
        ),
        (
            dark,
            [0xff, 0xff, 0xff, 0x28],
            [0xff, 0xff, 0xff, 0x87],
            expected(Scheme::Dark),
        ),
    ] {
        let checked = WidgetState::CHECKED;
        let hovered = checked | WidgetState::HOVER;
        let disabled = WidgetState::DISABLED;
        assert_ne!(
            theme.checkbox.indicator(WidgetState::HOVER),
            theme.checkbox.indicator(checked)
        );
        assert_ne!(
            theme.checkbox.indicator(hovered),
            theme.checkbox.indicator(checked)
        );
        assert_ne!(
            theme.radio.indicator(hovered),
            theme.radio.indicator(checked)
        );
        for part in [
            theme.checkbox.indicator(checked | disabled),
            theme
                .checkbox
                .indicator(WidgetState::INDETERMINATE | disabled),
            theme.radio.indicator(checked | disabled),
        ] {
            assert_ne!(part.fill, theme.checkbox.indicator(disabled).fill);
            assert_eq!(
                solid(&part.fill).map(Color::to_srgb8),
                Some(accent_disabled)
            );
            let stroke = match part.stroke {
                Stroke::Uniform { color, .. } => Some(color.to_srgb8()),
                _ => None,
            };
            assert_eq!(stroke, Some(accent_disabled), "{:?}", part.stroke);
        }
        assert_eq!(
            theme
                .checkbox
                .checkmark(checked | disabled)
                .color
                .to_srgb8(),
            mark_disabled
        );
        assert_eq!(
            theme.radio.dot(checked | disabled).fill,
            theme.radio.dot(checked).fill
        );
        for state in [
            disabled,
            disabled | WidgetState::HOVER,
            disabled | WidgetState::PRESSED,
        ] {
            let edge = Stroke::uniform(theme.layout.border_width, colors.strong_stroke_disabled);
            assert_eq!(theme.checkbox.indicator(state).stroke, edge, "{state:?}");
            assert_eq!(theme.radio.indicator(state).stroke, edge, "{state:?}");
            assert_eq!(
                theme.radio.indicator(state).fill,
                theme.radio.indicator(disabled).fill,
                "{state:?}"
            );
        }
    }
}

/// The hovered on switch and the hovered check box are WinUI's whole
/// hovered fills (spec §6, step 2): `AccentFillColorSecondary`, the on
/// track's accent fill at 0.9 opacity, and `ControlAltFillColorTertiary`.
#[test]
fn the_hovered_switch_and_check_box_are_whole_fills() {
    let [light, dark] = both_schemes();
    for (theme, checkbox_hover) in [(light, [0, 0, 0, 0x0f]), (dark, [0xff, 0xff, 0xff, 0x0b])] {
        let on = solid(&theme.switch.track(WidgetState::CHECKED).fill);
        let on_hover = solid(
            &theme
                .switch
                .track(WidgetState::HOVER | WidgetState::CHECKED)
                .fill,
        );
        assert_eq!(on_hover, on.map(|c| c.mul_alpha(HOVERED_ACCENT)));
        for hovered in [
            theme.checkbox.indicator(WidgetState::HOVER).fill,
            theme.radio.indicator(WidgetState::HOVER).fill,
        ] {
            assert_eq!(solid(&hovered).map(Color::to_srgb8), Some(checkbox_hover));
        }
    }
}

#[test]
fn the_switch_s_track_has_no_outline_when_on() {
    for theme in both_schemes() {
        let on_hover = theme
            .switch
            .track(WidgetState::HOVER | WidgetState::CHECKED);
        assert_ne!(on_hover, theme.switch.track(WidgetState::HOVER));
        assert_ne!(on_hover, theme.switch.track(WidgetState::CHECKED));
        for state in [
            WidgetState::CHECKED,
            WidgetState::CHECKED | WidgetState::HOVER,
            WidgetState::CHECKED | WidgetState::DISABLED,
            WidgetState::CHECKED | WidgetState::DISABLED | WidgetState::HOVER,
        ] {
            assert_eq!(theme.switch.track(state).stroke, Stroke::None, "{state:?}");
        }
        assert_ne!(
            theme.switch.track(WidgetState::DISABLED).stroke,
            Stroke::None
        );
    }
}

#[test]
fn a_selected_item_wins_over_the_pointer() {
    for theme in both_schemes() {
        let selected = WidgetState::SELECTED;
        let hovered = selected | WidgetState::HOVER;
        // ListViewItemBackgroundSelectedPointerOver, …SelectedPressed (windows.md E10, E14).
        let row = |state| theme.list.highlight(ListQuery::new(state)).fill;
        let item = |state| theme.sidebar.item(state).fill;
        for fills in [&row as &dyn Fn(WidgetState) -> Paint, &item] {
            assert_ne!(fills(hovered), fills(selected));
            assert_eq!(fills(hovered), fills(WidgetState::PRESSED));
            assert_eq!(fills(selected | WidgetState::PRESSED), fills(selected));
        }
        assert_ne!(theme.tab.tab(WidgetState::HOVER), theme.tab.tab(selected));
        assert_eq!(theme.tab.tab(hovered), theme.tab.tab(selected));
        assert_eq!(theme.tab.label(hovered), theme.tab.label(selected));
        assert_eq!(
            theme.segmented_control.segment(hovered),
            theme.segmented_control.segment(selected)
        );
    }
}

/// The push button checked is WinUI's ToggleButton checked: hovered the
/// accent's fill at the secondary opacity, pressed at the tertiary one in no
/// outline, lettered in the accent's secondary text, not the unchecked
/// hovered and pressed looks (ToggleButton_themeresources.xaml:12-13, :25,
/// :37).
#[test]
fn a_checked_push_button_hovered_or_pressed_keeps_its_checked_look() {
    for (theme, c) in both_schemes()
        .iter()
        .zip([expected(Scheme::Light), expected(Scheme::Dark)])
    {
        let body = |state| theme.button.body(ButtonQuery::new(state));
        let label = |state| theme.button.label(ButtonQuery::new(state)).color;
        let (checked, hover, pressed) = (
            WidgetState::CHECKED,
            WidgetState::HOVER,
            WidgetState::PRESSED,
        );
        assert_eq!(
            body(checked | hover).fill,
            Paint::Solid(c.accent_fill.mul_alpha(HOVERED_ACCENT))
        );
        assert_eq!(body(checked | hover).stroke, body(checked).stroke);
        assert_eq!(label(checked | hover), label(checked));
        let checked_pressed = body(checked | pressed);
        assert_eq!(
            checked_pressed.fill,
            Paint::Solid(c.accent_fill.mul_alpha(PRESSED_ACCENT))
        );
        assert_eq!(checked_pressed.stroke, Stroke::None);
        assert_ne!(body(pressed).stroke, Stroke::None);
        assert_eq!(label(checked | pressed), c.accent_text_secondary);
        assert_ne!(label(checked | pressed), label(pressed));
    }
}

/// A checked push button disabled is `AccentFillColorDisabled` lettered in
/// `TextOnAccentFillColorDisabled`, as the toolbar's
/// (ToggleButton_themeresources.xaml, `ToggleButtonBackgroundCheckedDisabled`
/// and `ToggleButtonForegroundCheckedDisabled`), not the unchecked disabled
/// look; a flat one, which WinUI has not, keeps its own.
#[test]
fn a_checked_push_button_disabled_keeps_its_checked_look() {
    let state = WidgetState::CHECKED | WidgetState::DISABLED;
    for (theme, [fill, text, disabled]) in both_schemes().into_iter().zip([
        [0x0000_0037, 0xffff_ffff, 0x0000_005c],
        [0xffff_ff28, 0xffff_ff87, 0xffff_ff5d],
    ]) {
        let button = &theme.button;
        assert_eq!(solid(&button.body(state).fill), Some(srgb8(fill)));
        assert_eq!(button.body(state).stroke, Stroke::None);
        assert_eq!(button.label(state).color, srgb8(text));
        let unchecked = button.label(WidgetState::DISABLED).color;
        assert_eq!(unchecked, srgb8(disabled));
        let flat = button.label(ButtonQuery::flat().state(state)).color;
        assert_eq!(flat, srgb8(disabled));
    }
}

/// The push button's, the text field's and the combo box's outline at rest,
/// hovered and disabled is the three sides of their elevation brushes,
/// `ControlStrokeColorDefault` #0F000000 / #12FFFFFF
/// (Common_themeresources_any.xaml:243, :39), and in light also the default
/// border (`CardStrokeColorDefault` #0F000000, :250); under a palette its
/// `border`.
#[test]
fn the_neutral_elevation_borders_are_control_stroke_color_default() {
    for (scheme, want) in [
        (Scheme::Light, srgb8(0x0000_000f)),
        (Scheme::Dark, srgb8(0xffff_ff12)),
    ] {
        let ctx = ThemeContext::default().with_scheme(scheme);
        let preset = Theme::preset(Preset::Windows11).resolve(&ctx);
        let p = distinct_palette(scheme);
        let custom = Theme::preset(Preset::Windows11)
            .with_palette(p.clone())
            .resolve(&ctx);
        let edges = |t: &ResolvedTheme| {
            [WidgetState::NONE, WidgetState::HOVER, WidgetState::DISABLED].map(|state| {
                [
                    stroke_color(&t.button.body(ButtonQuery::new(state)).stroke.prevailing()),
                    stroke_color(&t.input.field(state).stroke.prevailing()),
                    stroke_color(&t.combo_box.field(state).stroke.prevailing()),
                ]
            })
        };
        assert_eq!(edges(&preset), [[Some(want); 3]; 3], "{scheme:?}");
        assert_eq!(edges(&custom), [[Some(p.border); 3]; 3], "{scheme:?}");
    }
    assert_eq!(
        Theme::preset(Preset::Windows11)
            .resolve(&ThemeContext::light())
            .colors
            .window
            .border,
        Some(srgb8(0x0000_000f))
    );
}

/// The primary button and a checked push or toolbar button are outlined in
/// the three sides of `AccentControlElevationBorderBrush`,
/// `ControlStrokeColorOnAccentDefault` #14FFFFFF in both schemes
/// (Common_themeresources_any.xaml:245, :41), inside their edge
/// (`OuterBorderEdge`), at rest and hovered, under a palette too; pressed
/// and disabled in none (`ControlFillColorTransparentBrush`).
#[test]
fn the_accent_elevation_border_is_control_stroke_color_on_accent_default() {
    let on_accent = srgb8(0xffff_ff14);
    for scheme in [Scheme::Light, Scheme::Dark] {
        let ctx = ThemeContext::default().with_scheme(scheme);
        for theme in [
            Theme::preset(Preset::Windows11).resolve(&ctx),
            Theme::preset(Preset::Windows11)
                .with_palette(distinct_palette(scheme))
                .resolve(&ctx),
        ] {
            let width = theme.layout.border_width;
            let edge = Stroke::uniform(width, on_accent);
            let checked = WidgetState::CHECKED;
            let primary = |state| {
                theme
                    .button
                    .body(ButtonQuery::primary().state(state))
                    .stroke
            };
            let push = |state| theme.button.body(ButtonQuery::new(state)).stroke;
            let tool = |state| theme.toolbar.button(state).stroke;
            let tool_edge = Stroke::uniform(1.0, on_accent);
            for state in [WidgetState::NONE, WidgetState::HOVER] {
                assert_eq!(primary(state).prevailing(), edge, "{scheme:?} {state:?}");
                assert_eq!(
                    push(checked | state).prevailing(),
                    edge,
                    "{scheme:?} {state:?}"
                );
                assert_eq!(
                    tool(checked | state).prevailing(),
                    tool_edge,
                    "{scheme:?} {state:?}"
                );
            }
            for state in [WidgetState::PRESSED, WidgetState::DISABLED] {
                assert_eq!(primary(state), Stroke::None, "{scheme:?} {state:?}");
                assert_eq!(push(checked | state), Stroke::None, "{scheme:?} {state:?}");
                assert_eq!(tool(checked | state), Stroke::None, "{scheme:?} {state:?}");
            }
        }
    }
}

/// A per-side outline `width` wide in `align`: `edge` on the top side where
/// `top`, else on the bottom, `sides` on the other three.
fn edge_stroke(width: f32, sides: Color, edge: Color, top: bool, align: StrokeAlign) -> Stroke {
    let side = |color| StrokeSide {
        width,
        paint: Paint::Solid(color),
    };
    let (top_side, bottom_side) = if top {
        (side(edge), side(sides))
    } else {
        (side(sides), side(edge))
    };
    Stroke::sides(top_side, side(sides), bottom_side, side(sides), align)
}

/// WinUI's elevation borders state their edge per side: the push button's
/// and the combo box's `ControlElevationBorderBrush` at rest and hovered,
/// `ControlStrokeColorSecondary` on the bottom in light and on the top in
/// dark (the dark brush is not flipped), #29000000 / #18FFFFFF
/// (Common_themeresources_any.xaml:244, :40); the text field's and the text
/// area's `TextControlElevationBorderBrush` at rest, hovered and pressed,
/// `ControlStrongStrokeColorDefault` on the bottom, #72000000 / #8BFFFFFF
/// (:252, :48); the primary button's, a checked push button's and a checked
/// toolbar button's `AccentControlElevationBorderBrush` at rest and hovered,
/// `ControlStrokeColorOnAccentSecondary` on the bottom, #66000000 /
/// #23000000 (:246, :42), inside the edge. The other three sides are the
/// uniform outline's colour, width and alignment, which
/// `Stroke::prevailing` gives back; the flat and absent outlines stay
/// uniform or none, and the combo box's outline lies outside its fill in
/// every state (`InnerBorderEdge`, Border's default).
#[test]
fn the_elevation_borders_state_their_edge_per_side() {
    let on_accent = srgb8(0xffff_ff14);
    for (scheme, neutral, neutral_edge, top, accent_edge, text_edge) in [
        (
            Scheme::Light,
            srgb8(0x0000_000f),
            srgb8(0x0000_0029),
            false,
            srgb8(0x0000_0066),
            srgb8(0x0000_0072),
        ),
        (
            Scheme::Dark,
            srgb8(0xffff_ff12),
            srgb8(0xffff_ff18),
            true,
            srgb8(0x0000_0023),
            srgb8(0xffff_ff8b),
        ),
    ] {
        let theme =
            Theme::preset(Preset::Windows11).resolve(&ThemeContext::default().with_scheme(scheme));
        let width = theme.layout.border_width;
        let outside = StrokeAlign::Outside;
        let inside = StrokeAlign::Inside;
        let elevated = edge_stroke(width, neutral, neutral_edge, top, outside);
        let text = edge_stroke(width, neutral, text_edge, false, outside);
        let accent = edge_stroke(width, on_accent, accent_edge, false, inside);
        let tool_accent = edge_stroke(1.0, on_accent, accent_edge, false, inside);
        let flat = Stroke::uniform_aligned(width, neutral, outside);
        let push = |state| theme.button.body(ButtonQuery::new(state)).stroke;
        let primary = |state| {
            theme
                .button
                .body(ButtonQuery::primary().state(state))
                .stroke
        };
        let checked = WidgetState::CHECKED;
        for state in [WidgetState::NONE, WidgetState::HOVER] {
            let rows = [
                ("push", push(state), &elevated),
                ("combo", theme.combo_box.field(state).stroke, &elevated),
                ("input", theme.input.field(state).stroke, &text),
                ("text area", theme.text_area.field(state).stroke, &text),
                ("primary", primary(state), &accent),
                ("checked", push(checked | state), &accent),
                (
                    "tool",
                    theme.toolbar.button(checked | state).stroke,
                    &tool_accent,
                ),
            ];
            for (name, got, want) in rows {
                assert_eq!(&got, want, "{scheme:?} {state:?} {name}");
            }
        }
        for field in [&theme.input, &theme.text_area] {
            assert_eq!(field.field(WidgetState::PRESSED).stroke, text, "{scheme:?}");
            assert_eq!(
                field.field(WidgetState::DISABLED).stroke,
                flat,
                "{scheme:?}"
            );
        }
        for (got, three) in [
            (&elevated, Stroke::uniform_aligned(width, neutral, outside)),
            (&text, Stroke::uniform_aligned(width, neutral, outside)),
            (&accent, Stroke::uniform(width, on_accent)),
            (&tool_accent, Stroke::uniform(1.0, on_accent)),
        ] {
            assert_eq!(got.prevailing(), three, "{scheme:?}");
        }
        for state in [
            WidgetState::PRESSED,
            WidgetState::DISABLED,
            WidgetState::DISABLED | WidgetState::HOVER,
        ] {
            assert_eq!(push(state), flat, "{scheme:?} {state:?}");
        }
        for state in [WidgetState::PRESSED, WidgetState::DISABLED] {
            assert_eq!(
                theme.combo_box.field(state).stroke,
                flat,
                "{scheme:?} {state:?}"
            );
            assert_eq!(push(checked | state), Stroke::None, "{scheme:?} {state:?}");
            assert_eq!(primary(state), Stroke::None, "{scheme:?} {state:?}");
        }
    }
}

/// Under a palette the neutral elevation borders are the palette's `border`
/// on four sides, one uniform stroke, and the accent elevation border keeps
/// WinUI's colours per side.
#[test]
fn a_palette_s_border_is_the_neutral_elevation_border_on_four_sides() {
    for (scheme, accent_edge) in [
        (Scheme::Light, srgb8(0x0000_0066)),
        (Scheme::Dark, srgb8(0x0000_0023)),
    ] {
        let p = distinct_palette(scheme);
        let theme = Theme::preset(Preset::Windows11)
            .with_palette(p.clone())
            .resolve(&ThemeContext::default().with_scheme(scheme));
        let width = theme.layout.border_width;
        let border = Stroke::uniform_aligned(width, p.border, StrokeAlign::Outside);
        let accent = edge_stroke(
            width,
            srgb8(0xffff_ff14),
            accent_edge,
            false,
            StrokeAlign::Inside,
        );
        for state in [WidgetState::NONE, WidgetState::HOVER] {
            assert_eq!(
                theme.button.body(ButtonQuery::new(state)).stroke,
                border,
                "{scheme:?} {state:?}"
            );
            assert_eq!(theme.combo_box.field(state).stroke, border, "{scheme:?}");
            assert_eq!(theme.input.field(state).stroke, border, "{scheme:?}");
            assert_eq!(
                theme
                    .button
                    .body(ButtonQuery::new(state | WidgetState::CHECKED))
                    .stroke,
                accent,
                "{scheme:?} {state:?}"
            );
            assert_eq!(
                theme
                    .button
                    .body(ButtonQuery::primary().state(state))
                    .stroke,
                accent,
                "{scheme:?} {state:?}"
            );
        }
    }
}

/// A checked tool bar button is the accent's fill, at 0.9 hovered and 0.8
/// pressed (AppBarToggleButton_themeresources.xaml at microsoft-ui-xaml
/// 2.7.2).
#[test]
fn a_checked_toolbar_button_keeps_the_accent_under_the_pointer() {
    for theme in both_schemes() {
        let checked = theme.toolbar.button(WidgetState::CHECKED);
        for (state, opacity) in [
            (WidgetState::HOVER, HOVERED_ACCENT),
            (WidgetState::PRESSED, PRESSED_ACCENT),
        ] {
            assert_ne!(theme.toolbar.button(state), checked, "{state:?}");
            assert_eq!(
                solid(&theme.toolbar.button(state | WidgetState::CHECKED).fill),
                solid(&checked.fill).map(|c| c.mul_alpha(opacity)),
                "{state:?}"
            );
        }
        assert_eq!(
            theme
                .toolbar
                .button(WidgetState::PRESSED | WidgetState::HOVER),
            theme.toolbar.button(WidgetState::PRESSED)
        );
    }
}

#[test]
fn a_pressed_link_wins_over_the_pointer_and_a_disabled_one_over_both() {
    for theme in both_schemes() {
        let pressed = theme.link.label(WidgetState::PRESSED);
        assert_eq!(
            theme.link.label(WidgetState::PRESSED | WidgetState::HOVER),
            pressed
        );
        assert_eq!(
            theme
                .link
                .label(WidgetState::DISABLED | WidgetState::PRESSED)
                .color,
            theme.link.label(WidgetState::DISABLED).color
        );
    }
}

/// Under a palette the title of an inactive window is its muted text; WinUI's
/// grey stood at 2.44 on Tokyo Night Day's window. High contrast keeps the
/// system's grey text.
#[test]
fn a_palette_letters_an_inactive_window_s_title() {
    let state = WindowState::default();
    for scheme in [Scheme::Light, Scheme::Dark] {
        let p = distinct_palette(scheme);
        let ctx = ThemeContext::default()
            .with_scheme(scheme)
            .with_window_active(false);
        let theme = Theme::preset(Preset::Windows11)
            .with_palette(p.clone())
            .resolve(&ctx);
        assert_eq!(theme.window.title(state).color, p.foreground_muted);
    }
    let gray = Color::from_srgb8(0, 0, 5, 0xff);
    let ctx = ThemeContext::light()
        .with_contrast(Contrast::High)
        .with_window_active(false);
    let kept = Theme::preset(Preset::Windows11)
        .with_system_overrides(high_contrast_system(
            Color::from_srgb8(0, 0, 2, 0xff),
            None,
            gray,
        ))
        .with_palette(distinct_palette(Scheme::Light))
        .preserve_palette_in_high_contrast(true)
        .resolve(&ctx);
    assert_eq!(kept.window.title(state).color, gray);
}

#[test]
fn an_inactive_window_has_the_inactive_title() {
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let theme = Theme::preset(Preset::Windows11);
        let active = theme.resolve(&ctx);
        let inactive = theme.resolve(&ctx.clone().with_window_active(false));
        let state = WindowState::default();
        assert_eq!(
            inactive.window.title_bar(state),
            active.window.title_bar(state)
        );
        assert_ne!(
            inactive.window.title(state).color,
            active.window.title(state).color
        );
    }
}

/// Right to left mirrors the per-side values the preset states unequal on
/// the left and the right, and nothing else.
#[test]
fn right_to_left_mirrors_the_unequal_sides() {
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let theme = Theme::preset(Preset::Windows11);
        let ltr = theme.resolve(&ctx);
        let rtl = theme.resolve(&ctx.clone().with_direction(Direction::Rtl));
        // Top, right, bottom, left, left to right and right to left.
        let sides = |t: &ResolvedTheme| {
            [
                t.list.row(ListQuery::new(REST)).padding,
                t.input.field(REST).padding,
                t.text_area.field(REST).padding,
                t.toolbar.bar(REST).padding,
                t.combo_box.field(REST).padding,
                t.combo_box.selection_indicator(REST).margin,
                t.expander.header(REST).padding,
                t.expander.arrow_button(REST).margin,
                t.tab.close_button(REST).margin,
                t.message.container(StatusQuery::new(REST)).padding,
                t.segmented_control
                    .segment(StyleQuery::<()>::new(REST).position(GroupPosition::First))
                    .margin,
                t.segmented_control
                    .segment(StyleQuery::<()>::new(REST).position(GroupPosition::Last))
                    .margin,
                t.tab.bar(REST).padding,
                t.sidebar.item(REST).padding,
            ]
        };
        assert_eq!(
            sides(&ltr),
            [
                Edges::new(0.0, 12.0, 0.0, 16.0),
                Edges::new(5.0, 6.0, 6.0, 10.0),
                Edges::new(5.0, 6.0, 6.0, 10.0),
                Edges::new(0.0, 0.0, 0.0, 4.0),
                Edges::new(5.0, 0.0, 7.0, 12.0),
                Edges::new(0.0, 0.0, 0.0, 1.0),
                Edges::new(0.0, 18.0, 0.0, 16.0),
                Edges::new(0.0, 8.0, 0.0, 0.0),
                Edges::new(0.0, 0.0, 0.0, 4.0),
                Edges::new(0.0, 0.0, 0.0, 16.0),
                Edges::new(4.0, 2.0, 4.0, 4.0),
                Edges::new(4.0, 4.0, 4.0, 2.0),
                Edges::new(8.0, 0.0, 0.0, 8.0),
                Edges::new(0.0, 22.0, 0.0, 12.0),
            ]
        );
        assert_eq!(
            sides(&rtl),
            [
                Edges::new(0.0, 16.0, 0.0, 12.0),
                Edges::new(5.0, 10.0, 6.0, 6.0),
                Edges::new(5.0, 10.0, 6.0, 6.0),
                Edges::new(0.0, 4.0, 0.0, 0.0),
                Edges::new(5.0, 12.0, 7.0, 0.0),
                Edges::new(0.0, 1.0, 0.0, 0.0),
                Edges::new(0.0, 16.0, 0.0, 18.0),
                Edges::new(0.0, 0.0, 0.0, 8.0),
                Edges::new(0.0, 4.0, 0.0, 0.0),
                Edges::new(0.0, 16.0, 0.0, 0.0),
                Edges::new(4.0, 4.0, 4.0, 2.0),
                Edges::new(4.0, 2.0, 4.0, 4.0),
                Edges::new(8.0, 8.0, 0.0, 0.0),
                Edges::new(0.0, 12.0, 0.0, 22.0),
            ]
        );
        // And nothing else differs, but the sides of the scroll bar's groove
        // and its handle, which `the_scroll_bar_s_parts_stand_and_end_as_winui_s`
        // reads, and the tree's arrow's, which `a_tree_s_first_arrow_is_mirrored`
        // reads.
        let mut same = rtl.clone();
        same.context = ltr.context.clone();
        same.scrollbar.track = ltr.scrollbar.track.clone();
        same.scrollbar.thumb = ltr.scrollbar.thumb.clone();
        same.tree.arrow_button = ltr.tree.arrow_button.clone();
        same.list = ltr.list.clone();
        same.input = ltr.input.clone();
        same.text_area = ltr.text_area.clone();
        same.toolbar = ltr.toolbar.clone();
        same.combo_box = ltr.combo_box.clone();
        same.expander = ltr.expander.clone();
        same.tab = ltr.tab.clone();
        same.message = ltr.message.clone();
        same.segmented_control = ltr.segmented_control.clone();
        same.sidebar = ltr.sidebar.clone();
        assert_eq!(same, ltr);
    }
}

/// At a text scale of 150 % each text is as large as WinUI draws it: the
/// lines W-43 of the 0.8.3 facts' `measured/windows-rows.md` measured at 12,
/// 14, 20, 28 and 68 px, over the font's factor. A line stays the font's
/// multiple of its size, each `defined_size` stays the unscaled size, and
/// nothing but the text changes.
#[test]
fn at_150_percent_each_text_is_as_large_as_winuis() -> TestResult {
    const LINE_12: f32 = 23.44;
    const LINE_14: f32 = 25.82;
    const LINE_20: f32 = 33.16;
    const LINE_28: f32 = 43.19;
    const LINE_68: f32 = 94.79;
    for scheme in [Scheme::Light, Scheme::Dark] {
        let ctx = ThemeContext::default().with_scheme(scheme);
        let base = Theme::preset(Preset::Windows11).resolve(&ctx);
        let scaled = Theme::preset(Preset::Windows11).resolve(&ctx.with_text_scale(1.5));
        let slots = |t: &ResolvedTheme| -> Result<Vec<(TextStyle, f32)>, String> {
            let entry = |slot: &Option<TextStyle>, name: &str| {
                slot.clone().ok_or_else(|| format!("no {name}"))
            };
            Ok(vec![
                (t.typography.body.clone(), LINE_14),
                (t.typography.monospace.clone(), LINE_14),
                (entry(&t.typography.display, "display")?, LINE_68),
                (entry(&t.typography.title1, "title1")?, LINE_28),
                (entry(&t.typography.headline, "headline")?, LINE_20),
                (entry(&t.typography.caption, "caption")?, LINE_12),
                (t.button.label(ButtonQuery::new(WidgetState::NONE)), LINE_14),
                (t.tooltip.text.clone(), LINE_12),
                (t.window.title(WindowState::default()), LINE_12),
            ])
        };
        for ((one, line), (large, _)) in slots(&base)?.into_iter().zip(slots(&scaled)?) {
            assert_eq!(large.defined_size, one.defined_size, "{scheme:?}");
            let drawn = large.size_px * LINE_HEIGHT;
            assert!(
                (drawn - line).abs() < 0.01,
                "{scheme:?}: {drawn}, not {line}"
            );
            if one.stated.contains(TextStated::LINE_HEIGHT) {
                let factor = one.line_height / one.size_px;
                let got = large.line_height / large.size_px;
                assert!(
                    (got - factor).abs() < 1e-5,
                    "{scheme:?}: {got}, not {factor}"
                );
            }
        }
        let rest = ButtonQuery::new(WidgetState::NONE);
        assert_eq!(scaled.button.body(rest), base.button.body(rest));
        assert_eq!(scaled.layout, base.layout);
        assert_eq!(scaled.icons, base.icons);
    }
    Ok(())
}

/// A text stands on the baseline of its face, as far below its line's middle
/// as the face's ascent and descent put it, at every size, and nothing lies
/// between two of its lines (windows-rows.md W-122): the pictures show the
/// baseline 5.8 below the middle at 14 px. Without it each toolkit would
/// centre the text its own way.
#[test]
fn a_text_stands_on_its_faces_baseline() -> TestResult {
    let near = |got: Option<f32>, want: f32| got.is_some_and(|got| (got - want).abs() < 1e-3);
    for theme in both_schemes() {
        let caption = theme.typography.caption.clone().ok_or("no caption")?;
        let headline = theme.typography.headline.clone().ok_or("no headline")?;
        for (name, text, below) in [
            ("body", theme.typography.body.clone(), 5.797),
            ("monospace", theme.typography.monospace.clone(), 4.854),
            ("caption", caption, 4.969),
            ("headline", headline, 8.281),
            (
                "button",
                theme.button.label(ButtonQuery::new(WidgetState::NONE)),
                5.797,
            ),
            ("tooltip", theme.tooltip.text.clone(), 4.969),
            (
                "menu shortcut",
                theme.menu.shortcut(StyleQuery::default()),
                4.969,
            ),
        ] {
            let got = text.centre_baseline;
            assert!(near(got, below), "{name}: {got:?}, not {below}");
            assert_eq!(text.line_gap, Some(0.0), "{name}");
        }
    }
    Ok(())
}

/// The baseline follows the system's font: a family whose ascent and descent
/// no row gives states neither it nor the gap, rather than Segoe UI's.
#[test]
fn a_face_no_row_measures_states_no_baseline() {
    let body = |family: &str| {
        let font = OsFont {
            family: Some(Arc::from(family)),
            ..OsFont::default()
        };
        let body = Theme::preset(Preset::Windows11)
            .with_system_overrides(SystemOverrides {
                ui_font: Some(font),
                ..SystemOverrides::default()
            })
            .resolve(&ThemeContext::light())
            .typography
            .body;
        (body.centre_baseline, body.line_gap)
    };
    assert_eq!(body("Segoe UI Variable Text"), (Some(5.796_875), Some(0.0)));
    assert_eq!(body("Comic Sans MS"), (None, None));
}

/// With *Animation effects* off every change between states ends at once
/// (windows.md E101): `MotionPreference::Reduced`, which the reader gives for
/// it, collapses the exits, the motion tokens and the parts' transitions, the
/// scroll bar's wait with them, as `None` does. The one exception is the fade
/// of a scroll bar that hides: it was measured with the effects off too
/// (windows-rows.md W-99), so `Reduced` keeps it, and the application's own
/// `None` ends it. The preset states no entrance of the dialog.
#[test]
fn reduced_motion_ends_every_change_at_once() {
    let resolve = |motion: MotionPreference| {
        Theme::preset(Preset::Windows11).resolve(&ThemeContext::light().with_motion(motion))
    };
    let exits = |theme: &ResolvedTheme| {
        [
            theme.menu.exit_transition,
            theme.combo_box.list_exit_transition,
            theme.dialog.exit_transition,
        ]
        .map(|exit| exit.map(|t| (t.duration_ms, t.delay_ms)))
    };
    assert_eq!(
        exits(&resolve(MotionPreference::Full)),
        // windows.md E74, E75, E18
        [Some((83, 0)), Some((83, 84)), Some((167, 0))]
    );
    for (motion, hides) in [
        (MotionPreference::Full, 123),
        (MotionPreference::Reduced, 123),
        (MotionPreference::None, 0),
    ] {
        let fade = resolve(motion).scrollbar.hide_transition;
        let fade = fade.map(|t| (t.duration_ms, t.delay_ms));
        assert_eq!(fade, Some((hides, 0)), "{motion:?}");
    }
    for motion in [MotionPreference::None, MotionPreference::Reduced] {
        let theme = resolve(motion);
        assert_eq!(exits(&theme), [Some((0, 0)); 3], "{motion:?}");
        let none = WidgetState::NONE;
        let hovered = WidgetState::HOVER_WITHIN;
        let changes = [
            theme.motion_tokens.fast,
            theme.motion_tokens.standard,
            theme.switch.track(none).transition,
            theme.switch.thumb(none).transition,
            theme.radio.dot(WidgetState::HOVER).transition,
            theme.slider.thumb_dot(WidgetState::HOVER).transition,
            theme.scrollbar.track(hovered).transition,
            theme.scrollbar.thumb(hovered).transition,
        ];
        assert_eq!(
            changes.map(|change| change.map(|t| (t.duration_ms, t.delay_ms))),
            [Some((0, 0)); 8],
            "{motion:?}"
        );
        assert_eq!(theme.dialog.entrance, None, "{motion:?}");
    }
}

/// The system's settings of `accent` and, for `(Scheme::Light, Contrast::High)`, of the
/// selection's colours `highlight` alone.
fn system_with(accent: Color, highlight: Option<(Color, Color)>) -> SystemOverrides {
    use crate::reader::{OsColors, OsSelectionColors};
    let color_schemes = highlight
        .map(|(background, foreground)| {
            let colors = OsColors {
                selection: Some(OsSelectionColors::new(
                    Some(background),
                    Some(foreground),
                    None,
                    None,
                )),
                ..OsColors::default()
            };
            vec![((Scheme::Light, Contrast::High), colors)]
        })
        .unwrap_or_default();
    SystemOverrides {
        accent: Some(accent),
        color_schemes,
        ..SystemOverrides::default()
    }
}

/// The system's accent is one value for both schemes: without a shade it is
/// the accent and the accent's fill in either scheme.
#[test]
fn the_system_s_accent_applies_in_either_scheme() {
    let accent = Color::from_srgb8(0x12, 0x34, 0x56, 0xff);
    let theme = Theme::preset(Preset::Windows11).with_system_overrides(system_with(accent, None));
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let resolved = theme.resolve(&ctx);
        assert_eq!(resolved.colors.accent.fill, accent, "{:?}", ctx.scheme);
        assert_eq!(
            resolved.button.body(ButtonQuery::primary()).fill,
            Paint::Solid(accent),
            "{:?}",
            ctx.scheme
        );
    }
}

/// The system's high-contrast colours make `Contrast::High` available for
/// their scheme alone; there a stated colour replaces the accent's values,
/// and a key whose colour is not stated keeps the preset's.
#[test]
fn the_system_s_high_contrast_colours_make_high_available() {
    let accent = Color::from_srgb8(0x12, 0x34, 0x56, 0xff);
    let highlight = Color::from_srgb8(5, 5, 5, 0xff);
    let highlight_text = Color::from_srgb8(6, 6, 6, 0xff);
    let theme = Theme::preset(Preset::Windows11)
        .with_system_overrides(system_with(accent, Some((highlight, highlight_text))));
    let high = theme.resolve(&ThemeContext::light().with_contrast(Contrast::High));
    assert_eq!(high.context.contrast, Contrast::High);
    assert_eq!(high.colors.accent.fill, highlight);
    assert_eq!(high.colors.selection.foreground, highlight_text);
    assert_eq!(
        high.button.body(ButtonQuery::primary()).fill,
        Paint::Solid(highlight)
    );
    let preset = Theme::preset(Preset::Windows11).resolve(&ThemeContext::light());
    assert_eq!(
        high.button.body(ButtonQuery::new(WidgetState::NONE)).fill,
        preset.button.body(ButtonQuery::new(WidgetState::NONE)).fill
    );
    assert_eq!(high.layout.border_opacity, preset.layout.border_opacity);
    let dark = theme.resolve(&ThemeContext::dark().with_contrast(Contrast::High));
    assert_eq!(dark.context.contrast, Contrast::Normal);
    assert_eq!(dark.colors.accent.fill, accent);
}

/// Under high contrast the hovered unchecked box and circle are the
/// selection's text colour, a disabled checked or mixed box the disabled text
/// with its mark in the window colour, a disabled checked radio's circle
/// the window colour in the disabled text with its dot in the disabled text,
/// and a disabled unchecked box and circle the window colour in the disabled
/// text (WinUI's high-contrast dictionaries, CheckBox_themeresources.xaml:142,
/// :148, :136, :160, :144, :132; RadioButton_themeresources.xaml:81, :91, :87,
/// :95, :83, :79).
#[test]
fn a_high_contrast_check_box_takes_the_system_colours() {
    use crate::reader::{OsColors, OsSelectionColors, OsSurfaceOverrides};
    let [highlight, highlight_text, window, gray] =
        [1, 2, 3, 4].map(|b| Color::from_srgb8(0, 0, b, 0xff));
    let colors = OsColors {
        surfaces: Some(OsSurfaceOverrides {
            window: Some(SurfaceColors {
                background: Some(window),
                ..SurfaceColors::default()
            }),
            ..OsSurfaceOverrides::default()
        }),
        selection: Some(OsSelectionColors::new(
            Some(highlight),
            Some(highlight_text),
            None,
            None,
        )),
        disabled_text: Some(gray),
        ..OsColors::default()
    };
    let system = SystemOverrides {
        color_schemes: vec![((Scheme::Light, Contrast::High), colors)],
        ..SystemOverrides::default()
    };
    let theme = Theme::preset(Preset::Windows11).with_system_overrides(system);
    let high = theme.resolve(&ThemeContext::light().with_contrast(Contrast::High));
    assert_eq!(high.context.contrast, Contrast::High);
    let solid = Paint::Solid;
    assert_eq!(
        high.checkbox.indicator(WidgetState::HOVER).fill,
        solid(highlight_text)
    );
    assert_eq!(
        high.radio.indicator(WidgetState::HOVER).fill,
        solid(highlight_text)
    );
    let width = high.layout.border_width;
    for on in [WidgetState::CHECKED, WidgetState::INDETERMINATE] {
        let state = WidgetState::DISABLED | on;
        let indicator = high.checkbox.indicator(state);
        assert_eq!(indicator.fill, solid(gray));
        assert_eq!(indicator.stroke, Stroke::uniform(width, gray));
        assert_eq!(high.checkbox.checkmark(state).color, window);
    }
    let state = WidgetState::DISABLED | WidgetState::CHECKED;
    let circle = high.radio.indicator(state);
    assert_eq!(circle.fill, solid(window));
    assert_eq!(circle.stroke, Stroke::uniform(width, gray));
    assert_eq!(high.radio.dot(state).fill, solid(gray));
    for part in [
        high.checkbox.indicator(WidgetState::DISABLED),
        high.radio.indicator(WidgetState::DISABLED),
    ] {
        assert_eq!(part.fill, solid(window));
        assert_eq!(part.stroke, Stroke::uniform(width, gray));
    }
    let circle = high.radio.indicator(WidgetState::CHECKED);
    assert_eq!(circle.fill, solid(highlight_text));
    assert_eq!(circle.stroke, Stroke::uniform(width, highlight));
    assert_eq!(high.radio.dot(WidgetState::CHECKED).fill, solid(highlight));
    let normal = theme.resolve(&ThemeContext::light());
    assert_eq!(
        normal.checkbox.indicator(WidgetState::HOVER).fill,
        solid(srgb8(0x0000_000f))
    );
}

/// A checked or mixed box at rest is filled and outlined in the accent's
/// fill, as WinUI paints it (CheckBox_themeresources.xaml:233, :221, :237,
/// :225), a checked radio button outlined in it (RadioButton_themeresources.xaml:142).
#[test]
fn a_mixed_box_is_the_accent_fill() -> TestResult {
    for theme in both_schemes() {
        let accent = theme.checkbox.indicator(WidgetState::CHECKED).fill;
        let Paint::Solid(color) = accent else {
            return Err("the checked fill is not solid".into());
        };
        let edge = Stroke::uniform(theme.layout.border_width, color);
        for state in [WidgetState::CHECKED, WidgetState::INDETERMINATE] {
            let part = theme.checkbox.indicator(state);
            assert_eq!(part.fill, accent);
            assert_eq!(part.stroke, edge);
        }
        assert_eq!(theme.radio.indicator(WidgetState::CHECKED).stroke, edge);
    }
    Ok(())
}

/// A checked or mixed box, hovered, is filled and outlined in
/// `AccentFillColorSecondaryBrush`, pressed in `AccentFillColorTertiaryBrush`:
/// the accent's fill at 0.9 and 0.8 (CheckBox_themeresources.xaml:234, :222,
/// :238, :226, :235, :223, :239, :227; Common_themeresources_any.xaml:330,
/// :331); the mark hovered as at rest, pressed `TextOnAccentFillColorSecondary`.
/// A checked radio button's circle the same (RadioButton_themeresources.xaml:147,
/// :143, :148, :144), its dot as at rest (:151, :152).
#[test]
fn a_checked_or_mixed_box_hovered_and_pressed_takes_the_accent_s_secondary_and_tertiary_fills()
-> TestResult {
    for theme in both_schemes() {
        let Paint::Solid(accent) = theme.checkbox.indicator(WidgetState::CHECKED).fill else {
            return Err("the checked fill is not solid".into());
        };
        let rest_mark = theme.checkbox.checkmark(WidgetState::CHECKED).color;
        for state in [WidgetState::CHECKED, WidgetState::INDETERMINATE] {
            for (extra, opacity) in [
                (WidgetState::HOVER, HOVERED_ACCENT),
                (WidgetState::PRESSED, PRESSED_ACCENT),
            ] {
                let expected = accent.mul_alpha(opacity);
                let part = theme.checkbox.indicator(state | extra);
                assert_eq!(part.fill, Paint::Solid(expected), "{state:?} {extra:?}");
                assert_eq!(
                    part.stroke,
                    Stroke::uniform(theme.layout.border_width, expected),
                    "{state:?} {extra:?}"
                );
            }
            assert_eq!(
                theme.checkbox.checkmark(state | WidgetState::HOVER).color,
                rest_mark
            );
            assert_ne!(
                theme.checkbox.checkmark(state | WidgetState::PRESSED).color,
                rest_mark
            );
        }
        let rest_dot = theme.radio.dot(WidgetState::CHECKED).fill;
        for (extra, opacity) in [
            (WidgetState::HOVER, HOVERED_ACCENT),
            (WidgetState::PRESSED, PRESSED_ACCENT),
        ] {
            let expected = accent.mul_alpha(opacity);
            let state = WidgetState::CHECKED | extra;
            let circle = theme.radio.indicator(state);
            assert_eq!(circle.fill, Paint::Solid(expected), "{extra:?}");
            assert_eq!(
                circle.stroke,
                Stroke::uniform(theme.layout.border_width, expected),
                "{extra:?}"
            );
            assert_eq!(theme.radio.dot(state).fill, rest_dot, "{extra:?}");
        }
    }
    Ok(())
}

/// Under high contrast the hovered on switch is the system's button face
/// (`ToggleSwitchFillOnPointerOver` = `SystemColorButtonFaceColorBrush`,
/// ToggleSwitch_themeresources.xaml:88), whatever the accent.
#[test]
fn a_high_contrast_hovered_on_switch_is_the_button_face() {
    use crate::reader::{OsColors, OsSurfaceOverrides};
    let accent = Color::from_srgb8(0x12, 0x34, 0x56, 0xff);
    let face = Color::from_srgb8(3, 3, 3, 0xff);
    let colors = OsColors {
        surfaces: Some(OsSurfaceOverrides {
            button: Some(SurfaceColors {
                background: Some(face),
                ..SurfaceColors::default()
            }),
            ..OsSurfaceOverrides::default()
        }),
        ..OsColors::default()
    };
    let system = SystemOverrides {
        accent: Some(accent),
        color_schemes: vec![((Scheme::Light, Contrast::High), colors)],
        ..SystemOverrides::default()
    };
    let theme = Theme::preset(Preset::Windows11).with_system_overrides(system);
    let high = theme.resolve(&ThemeContext::light().with_contrast(Contrast::High));
    assert_eq!(high.context.contrast, Contrast::High);
    assert_eq!(
        high.switch
            .track(WidgetState::HOVER | WidgetState::CHECKED)
            .fill,
        Paint::Solid(face)
    );
    let normal = theme.resolve(&ThemeContext::light());
    assert_eq!(
        normal
            .switch
            .track(WidgetState::HOVER | WidgetState::CHECKED)
            .fill,
        Paint::Solid(accent.mul_alpha(HOVERED_ACCENT))
    );
}

/// Under high contrast the box at rest is the button face in the button text,
/// a checked box hovered the button text with its mark in the button face and
/// pressed the reverse, a mixed box hovered the highlight's text in the
/// highlight with its bar in the highlight and pressed the highlight with its
/// bar in the highlight's text, an unchecked box hovered outlined and pressed
/// filled and outlined in the highlight (CheckBox_themeresources.xaml:129-163
/// at microsoft-ui-xaml 8463f45); an unchecked circle hovered outlined in the
/// highlight and pressed filled and outlined in the highlight's text, a
/// checked one hovered the button face in the button text and pressed the
/// button face in it, its dot the button text in both
/// (RadioButton_themeresources.xaml:77-94).
#[test]
fn a_high_contrast_box_hovered_and_pressed_takes_the_system_colours() {
    use crate::reader::{OsColors, OsSelectionColors, OsSurfaceOverrides};
    let [face, button_text, highlight, highlight_text] =
        [1, 2, 3, 4].map(|b| Color::from_srgb8(0, 0, b, 0xff));
    let colors = OsColors {
        surfaces: Some(OsSurfaceOverrides {
            button: Some(SurfaceColors {
                background: Some(face),
                foreground: Some(button_text),
                ..SurfaceColors::default()
            }),
            ..OsSurfaceOverrides::default()
        }),
        selection: Some(OsSelectionColors::new(
            Some(highlight),
            Some(highlight_text),
            None,
            None,
        )),
        ..OsColors::default()
    };
    let system = SystemOverrides {
        color_schemes: vec![((Scheme::Light, Contrast::High), colors)],
        ..SystemOverrides::default()
    };
    let theme = Theme::preset(Preset::Windows11).with_system_overrides(system);
    let high = theme.resolve(&ThemeContext::light().with_contrast(Contrast::High));
    assert_eq!(high.context.contrast, Contrast::High);
    let width = high.layout.border_width;
    let look = |fill: Color, edge: Color| (Paint::Solid(fill), Stroke::uniform(width, edge));
    let of = |state: WidgetState| {
        let part = high.checkbox.indicator(state);
        (part.fill, part.stroke)
    };
    let mark = |state: WidgetState| high.checkbox.checkmark(state).color;
    let (checked, mixed) = (WidgetState::CHECKED, WidgetState::INDETERMINATE);
    let (hover, pressed) = (WidgetState::HOVER, WidgetState::PRESSED);
    assert_eq!(of(WidgetState::NONE), look(face, button_text));
    assert_eq!(
        high.radio.indicator(WidgetState::NONE).stroke,
        Stroke::uniform(width, button_text)
    );
    assert_eq!(of(hover).1, Stroke::uniform(width, highlight));
    assert_eq!(of(pressed), look(highlight, highlight));
    assert_eq!(of(checked), look(highlight, highlight));
    assert_eq!(mark(checked), highlight_text);
    assert_eq!(of(checked | hover), look(button_text, button_text));
    assert_eq!(mark(checked | hover), face);
    assert_eq!(of(checked | pressed), look(face, face));
    assert_eq!(mark(checked | pressed), button_text);
    assert_eq!(of(mixed | hover), look(highlight_text, highlight));
    assert_eq!(mark(mixed | hover), highlight);
    assert_eq!(of(mixed | pressed), look(highlight, highlight));
    assert_eq!(mark(mixed | pressed), highlight_text);
    let circle = |state: WidgetState| {
        let part = high.radio.indicator(state);
        (part.fill, part.stroke)
    };
    let dot = |state: WidgetState| high.radio.dot(state).fill;
    assert_eq!(circle(hover).1, Stroke::uniform(width, highlight));
    assert_eq!(circle(pressed), look(highlight_text, highlight_text));
    assert_eq!(circle(checked | hover), look(face, button_text));
    assert_eq!(dot(checked | hover), Paint::Solid(button_text));
    assert_eq!(circle(checked | pressed), look(face, face));
    assert_eq!(dot(checked | pressed), Paint::Solid(button_text));
}

/// Under high contrast the push button is the button face in the button text,
/// hovered the highlight's text in the highlight, pressed the highlight's
/// text in it, disabled the button face in the grey text
/// (Button_themeresources.xaml:78-89 at microsoft-ui-xaml 8463f45); the flat
/// (subtle) button the same at rest, hovered, pressed and disabled (:66-77);
/// the push button checked and hovered the button text in it lettered in the
/// button face, checked and pressed the highlight's text in it lettered in
/// the highlight (ToggleButton_themeresources.xaml:70-71, :82-83, :94-95);
/// the toolbar's button hovered and pressed the highlight behind the
/// highlight's text, checked and hovered or pressed the highlight's text,
/// checked and disabled the grey text (AppBarButton_themeresources.xaml:41-47,
/// AppBarToggleButton_themeresources.xaml:74-77).
#[test]
fn a_high_contrast_button_takes_the_system_colours() {
    use crate::reader::{OsColors, OsSelectionColors, OsSurfaceOverrides};
    let [face, button_text, highlight, highlight_text, gray] =
        [1, 2, 3, 4, 5].map(|b| Color::from_srgb8(0, 0, b, 0xff));
    let colors = OsColors {
        surfaces: Some(OsSurfaceOverrides {
            button: Some(SurfaceColors {
                background: Some(face),
                foreground: Some(button_text),
                ..SurfaceColors::default()
            }),
            ..OsSurfaceOverrides::default()
        }),
        selection: Some(OsSelectionColors::new(
            Some(highlight),
            Some(highlight_text),
            None,
            None,
        )),
        disabled_text: Some(gray),
        ..OsColors::default()
    };
    let system = SystemOverrides {
        color_schemes: vec![((Scheme::Light, Contrast::High), colors)],
        ..SystemOverrides::default()
    };
    let theme = Theme::preset(Preset::Windows11).with_system_overrides(system);
    let high = theme.resolve(&ThemeContext::light().with_contrast(Contrast::High));
    assert_eq!(high.context.contrast, Contrast::High);
    let width = high.layout.border_width;
    let look = |fill: Color, edge: Color| {
        (
            Paint::Solid(fill),
            Stroke::uniform_aligned(width, edge, StrokeAlign::Outside),
        )
    };
    let (hover, pressed, disabled) = (
        WidgetState::HOVER,
        WidgetState::PRESSED,
        WidgetState::DISABLED,
    );
    for query in [ButtonQuery::new(WidgetState::NONE), ButtonQuery::flat()] {
        let of = |state: WidgetState| {
            let body = high.button.body(query.state(state));
            (body.fill, body.stroke)
        };
        assert_eq!(of(WidgetState::NONE), look(face, button_text), "{query:?}");
        assert_eq!(of(hover), look(highlight_text, highlight), "{query:?}");
        assert_eq!(
            of(pressed),
            look(highlight_text, highlight_text),
            "{query:?}"
        );
        assert_eq!(of(disabled), look(face, gray), "{query:?}");
        assert_eq!(
            high.button.label(query.state(disabled)).color,
            gray,
            "{query:?}"
        );
    }
    let checked = WidgetState::CHECKED;
    let push = |state: WidgetState| {
        let body = high.button.body(ButtonQuery::new(state));
        (body.fill, body.stroke)
    };
    let push_label = |state: WidgetState| high.button.label(ButtonQuery::new(state)).color;
    let inside = |edge: Color| Stroke::uniform(width, edge);
    assert_eq!(push(checked).1, inside(highlight_text));
    assert_eq!(
        push(checked | hover),
        (Paint::Solid(button_text), inside(button_text))
    );
    assert_eq!(push_label(checked | hover), face);
    assert_eq!(
        push(checked | pressed),
        (Paint::Solid(highlight_text), inside(highlight_text))
    );
    assert_eq!(push_label(checked | pressed), highlight);
    assert_eq!(push(checked | disabled), look(face, gray));
    let primary = |state: WidgetState| high.button.body(ButtonQuery::primary().state(state)).stroke;
    for state in [WidgetState::NONE, hover, pressed] {
        assert_eq!(primary(state), inside(highlight), "{state:?}");
    }
    assert_eq!(primary(disabled), inside(gray));
    let toolbar_edge = |state: WidgetState| high.toolbar.button(state).stroke;
    for state in [WidgetState::NONE, hover, pressed] {
        assert_eq!(
            toolbar_edge(checked | state),
            Stroke::uniform(1.0, highlight),
            "{state:?}"
        );
    }
    assert_eq!(toolbar_edge(checked | disabled), Stroke::uniform(1.0, gray));
    let toolbar = |state: WidgetState| high.toolbar.button(state).fill;
    assert_eq!(toolbar(hover), Paint::Solid(highlight));
    assert_eq!(toolbar(pressed), Paint::Solid(highlight));
    assert_eq!(
        toolbar(WidgetState::CHECKED | hover),
        Paint::Solid(highlight_text)
    );
    assert_eq!(
        toolbar(WidgetState::CHECKED | pressed),
        Paint::Solid(highlight_text)
    );
    assert_eq!(toolbar(WidgetState::CHECKED | disabled), Paint::Solid(gray));
    assert_eq!(high.toolbar.button_label(hover).color, highlight_text);
}

/// Under high contrast the text field's hovered (and pressed, which is
/// PointerOver) outline is TextControlBorderBrushPointerOver and the combo
/// box's pressed outline ComboBoxBorderBrushPressed, both
/// SystemColorHighlightColor (TextBox_themeresources.xaml:88,
/// ComboBox_themeresources.xaml:161 > generic.xaml:2072, :2071 at
/// microsoft-ui-xaml 2.5.1, the rc1 spike table); outside it the combo box's
/// pressed outline is ControlStrokeColorDefault, the elevation border's three
/// sides, which a palette's `border` replaces.
#[test]
fn a_high_contrast_hovered_field_and_a_pressed_combo_box_take_the_highlight() {
    use crate::reader::{OsColors, OsSelectionColors};
    let [highlight, highlight_text] = [3, 4].map(|b| Color::from_srgb8(0, 0, b, 0xff));
    let colors = OsColors {
        selection: Some(OsSelectionColors::new(
            Some(highlight),
            Some(highlight_text),
            None,
            None,
        )),
        ..OsColors::default()
    };
    let system = SystemOverrides {
        color_schemes: vec![((Scheme::Light, Contrast::High), colors)],
        ..SystemOverrides::default()
    };
    let high = Theme::preset(Preset::Windows11)
        .with_system_overrides(system)
        .resolve(&ThemeContext::light().with_contrast(Contrast::High));
    assert_eq!(high.context.contrast, Contrast::High);
    for state in [WidgetState::HOVER, WidgetState::PRESSED] {
        assert_eq!(
            stroke_color(&high.input.field(state).stroke),
            Some(highlight),
            "{state:?}"
        );
    }
    assert_eq!(
        stroke_color(&high.combo_box.field(WidgetState::PRESSED).stroke),
        Some(highlight)
    );
    for (scheme, want) in [
        (Scheme::Light, srgb8(0x0000_000f)),
        (Scheme::Dark, srgb8(0xffff_ff12)),
    ] {
        let ctx = ThemeContext::default().with_scheme(scheme);
        let pressed =
            |t: &ResolvedTheme| stroke_color(&t.combo_box.field(WidgetState::PRESSED).stroke);
        let p = distinct_palette(scheme);
        let custom = Theme::preset(Preset::Windows11)
            .with_palette(p.clone())
            .resolve(&ctx);
        assert_eq!(
            pressed(&Theme::preset(Preset::Windows11).resolve(&ctx)),
            Some(want),
            "{scheme:?}"
        );
        assert_eq!(pressed(&custom), Some(p.border), "{scheme:?}");
    }
}

/// Under high contrast the text field's (and the text area's, a TextBox too)
/// outline at rest is TextControlBorderBrush, SystemColorButtonTextColor
/// (TextBox_themeresources.xaml:87 > generic.xaml:2041), and the combo box's
/// hovered one ComboBoxBorderBrushPointerOver, SystemColorHighlightColor
/// (ComboBox_themeresources.xaml:160 > generic.xaml:2072 at microsoft-ui-xaml
/// 2.5.1, the rc1 spike table); outside it the push button's pressed outline
/// is ButtonBorderBrushPressed = ControlStrokeColorDefault, the elevation
/// border's three sides, which a palette's `border` replaces.
#[test]
fn a_high_contrast_field_and_hovered_combo_box_and_a_palette_s_pressed_button() {
    use crate::reader::{OsColors, OsSelectionColors, OsSurfaceOverrides};
    let [button_text, highlight, highlight_text] =
        [2, 3, 4].map(|b| Color::from_srgb8(0, 0, b, 0xff));
    let colors = OsColors {
        surfaces: Some(OsSurfaceOverrides {
            button: Some(SurfaceColors {
                foreground: Some(button_text),
                ..SurfaceColors::default()
            }),
            ..OsSurfaceOverrides::default()
        }),
        selection: Some(OsSelectionColors::new(
            Some(highlight),
            Some(highlight_text),
            None,
            None,
        )),
        ..OsColors::default()
    };
    let system = SystemOverrides {
        color_schemes: vec![((Scheme::Light, Contrast::High), colors)],
        ..SystemOverrides::default()
    };
    let high = Theme::preset(Preset::Windows11)
        .with_system_overrides(system)
        .resolve(&ThemeContext::light().with_contrast(Contrast::High));
    assert_eq!(high.context.contrast, Contrast::High);
    assert_eq!(
        stroke_color(&high.input.field(WidgetState::NONE).stroke),
        Some(button_text)
    );
    assert_eq!(
        stroke_color(&high.text_area.field(WidgetState::NONE).stroke),
        Some(button_text)
    );
    assert_eq!(
        stroke_color(&high.combo_box.field(WidgetState::HOVER).stroke),
        Some(highlight)
    );
    for (scheme, want) in [
        (Scheme::Light, srgb8(0x0000_000f)),
        (Scheme::Dark, srgb8(0xffff_ff12)),
    ] {
        let ctx = ThemeContext::default().with_scheme(scheme);
        let pressed = |t: &ResolvedTheme| stroke_color(&t.button.body(WidgetState::PRESSED).stroke);
        let p = distinct_palette(scheme);
        let custom = Theme::preset(Preset::Windows11)
            .with_palette(p.clone())
            .resolve(&ctx);
        assert_eq!(
            pressed(&Theme::preset(Preset::Windows11).resolve(&ctx)),
            Some(want),
            "{scheme:?}"
        );
        assert_eq!(pressed(&custom), Some(p.border), "{scheme:?}");
    }
}

/// Light high-contrast system colours: the button text, the highlight and its
/// text where `highlight` is set, and the grey text.
fn high_contrast_system(
    button_text: Color,
    highlight: Option<[Color; 2]>,
    gray: Color,
) -> SystemOverrides {
    use crate::reader::{OsColors, OsSelectionColors, OsSurfaceOverrides};
    let colors = OsColors {
        surfaces: Some(OsSurfaceOverrides {
            button: Some(SurfaceColors {
                foreground: Some(button_text),
                ..SurfaceColors::default()
            }),
            ..OsSurfaceOverrides::default()
        }),
        selection: highlight.map(|[highlight, text]| {
            OsSelectionColors::new(Some(highlight), Some(text), None, None)
        }),
        disabled_text: Some(gray),
        ..OsColors::default()
    };
    SystemOverrides {
        color_schemes: vec![((Scheme::Light, Contrast::High), colors)],
        ..SystemOverrides::default()
    }
}

/// Under high contrast the combo box's outline is ComboBoxBorderBrush,
/// SystemColorButtonTextColor, and disabled ComboBoxBorderBrushDisabled,
/// SystemColorGrayTextColor (ComboBox_themeresources.xaml:159 >
/// generic.xaml:2041, :162 > generic.xaml:2025 at microsoft-ui-xaml 2.5.1,
/// the rc1 spike table). Where the system states no highlight, the text
/// field's hovered outline and the combo box's hovered and pressed ones are
/// the rest outline, the button text, no normal-contrast colour.
#[test]
fn a_high_contrast_combo_box_takes_the_button_text_and_the_grey_text() {
    let [button_text, highlight, highlight_text, gray] =
        [2, 3, 4, 5].map(|b| Color::from_srgb8(0, 0, b, 0xff));
    let ctx = ThemeContext::light().with_contrast(Contrast::High);
    let high = Theme::preset(Preset::Windows11)
        .with_system_overrides(high_contrast_system(
            button_text,
            Some([highlight, highlight_text]),
            gray,
        ))
        .resolve(&ctx);
    assert_eq!(high.context.contrast, Contrast::High);
    let combo = |t: &ResolvedTheme, state| stroke_color(&t.combo_box.field(state).stroke);
    assert_eq!(combo(&high, WidgetState::NONE), Some(button_text));
    assert_eq!(combo(&high, WidgetState::DISABLED), Some(gray));
    let width = high.layout.border_width;
    for (state, color) in [
        (WidgetState::NONE, button_text),
        (WidgetState::HOVER, highlight),
        (WidgetState::PRESSED, highlight),
        (WidgetState::DISABLED, gray),
    ] {
        assert_eq!(
            high.combo_box.field(state).stroke,
            Stroke::uniform_aligned(width, color, StrokeAlign::Outside),
            "{state:?}"
        );
    }
    let partial = Theme::preset(Preset::Windows11)
        .with_system_overrides(high_contrast_system(button_text, None, gray))
        .resolve(&ctx);
    assert_eq!(partial.context.contrast, Contrast::High);
    for state in [WidgetState::HOVER, WidgetState::PRESSED] {
        assert_eq!(
            stroke_color(&partial.input.field(state).stroke),
            Some(button_text),
            "{state:?}"
        );
        assert_eq!(combo(&partial, state), Some(button_text), "{state:?}");
    }
}

/// A submenu's arrow is drawn pressed as at rest (windows-rows.md W-76);
/// pressed it was `TextFillColorTertiary`.
#[test]
fn a_pressed_submenu_arrow_keeps_its_colour() {
    for (theme, color) in both_schemes().into_iter().zip([0x0000_009e, 0xffff_ffc5]) {
        for state in [REST, HOVER, PRESSED] {
            assert_eq!(
                theme.menu.submenu_arrow(state).color,
                srgb8(color),
                "{state:?}"
            );
        }
    }
}

/// Only a selected item has the accent's bar (windows.md E13 to E15, E116);
/// without the `SELECTED` rule each item would have one.
#[test]
fn only_a_selected_item_has_the_bar() {
    for theme in both_schemes() {
        for state in [REST, HOVER, PRESSED, DISABLED] {
            for (name, bar) in [
                (
                    "list",
                    theme.list.selection_indicator(ListQuery::new(state)),
                ),
                ("sidebar", theme.sidebar.selection_indicator(state)),
                ("combo box", theme.combo_box.selection_indicator(state)),
                ("segment", theme.segmented_control.indicator(state)),
            ] {
                assert_eq!(bar.fill, PartStyle::default().fill, "{name}, {state:?}");
            }
        }
    }
}

/// A menu draws a check and a chevron of its own, both in the secondary text
/// (fits.md M6, M18; windows-rows.md W-121); unstated, it would draw the check
/// box's and the drop-down's, the check white on light Windows' menu.
#[test]
fn a_menu_has_its_own_check() {
    for theme in both_schemes() {
        let check = mark_line([[0.155, 0.53], [0.375, 0.75], [0.845, 0.28]]);
        let arrow = mark_line([[0.207, 0.374], [0.5, 0.667], [0.793, 0.374]]);
        assert_ne!(theme.marks.check.as_ref(), Some(&check));
        assert_ne!(theme.marks.arrow.as_ref(), Some(&arrow));
        assert_eq!(theme.menu.check_shape, Some(check));
        assert_eq!(theme.menu.submenu_arrow_shape, Some(arrow));
        let colors = match theme.context.scheme {
            Scheme::Light => &LIGHT,
            Scheme::Dark => &DARK,
        };
        for (icon, stroke) in [
            (theme.menu.check(REST), 0.85),
            (theme.menu.submenu_arrow(REST), 0.87),
        ] {
            assert_eq!((icon.size, icon.stroke_width), (12.0, Some(stroke)));
            assert_eq!(icon.color, colors.window_foreground_muted);
        }
        assert_eq!(theme.menu.check(DISABLED).color, colors.disabled_text);
    }
}

/// A day of the calendar is a circle 40 wide (windows-rows.md W-27): the
/// chosen one outlined in the accent and lettered in its text, today filled
/// with it, and one that is both with a line inside its edge; unstated, each
/// would be a list's row, and today like any other day.
#[test]
fn a_calendar_s_days_are_marked() {
    for theme in both_schemes() {
        let c = match theme.context.scheme {
            Scheme::Light => &LIGHT,
            Scheme::Dark => &DARK,
        };
        let calendar = &theme.calendar;
        let day = |state, kind| calendar.parts(CalendarQuery::new(state).variant(kind));
        let plain = day(REST, CalendarDay::InMonth);
        assert_eq!(look(&plain.day), (None, None));
        assert!(
            plain
                .day
                .stated
                .contains(PartStated::FILL | PartStated::STROKE)
        );
        assert_eq!(plain.day.min_size, [Some(40.0); 2]);
        assert_eq!(plain.day.max_size, [None; 2]);
        assert_eq!(plain.day.corners, Corners::pill());
        assert_eq!(plain.day_label.color, c.window_foreground);
        let hovered = day(HOVER, CalendarDay::InMonth).day;
        assert_eq!(look(&hovered), (Some(c.subtle_fill), Some(c.subtle_fill)));

        let chosen = day(SELECTED, CalendarDay::InMonth);
        assert_eq!(look(&chosen.day), (None, Some(c.accent_fill)));
        assert_eq!(chosen.day_label.color, c.link);

        let today = day(REST, CalendarDay::Today);
        assert_eq!(look(&today.day), (Some(c.accent_fill), None));
        assert_eq!(today.day_label.color, c.accent_foreground);
        let pressed = look(&day(PRESSED, CalendarDay::Today).day);
        assert_eq!(
            pressed,
            (Some(c.accent_fill.mul_alpha(PRESSED_ACCENT)), None)
        );

        let both = day(SELECTED, CalendarDay::Today);
        assert_eq!(
            look(&both.day),
            (Some(c.accent_fill), Some(c.accent_foreground))
        );
        assert_eq!(both.day.stroke_inset, Some(1.5));
        assert_eq!(both.day_label.color, c.accent_foreground);

        let other = day(REST, CalendarDay::OtherMonth);
        assert_eq!(other.day_label.color, c.window_foreground_muted);
        let off = day(DISABLED, CalendarDay::OtherMonth);
        assert_eq!(off.day_label.color, c.disabled_text);

        let container = &calendar.container;
        assert_eq!(look(container), look(&calendar.popup));
        assert_eq!(container.corners.radius, CornerRadius::Uniform(4.0));
    }
    for t in ContrastTheme::all() {
        let calendar = t.resolve().calendar;
        let today = calendar.parts(CalendarDay::Today);
        let chosen = calendar.parts(CalendarQuery::new(SELECTED));
        t.check(&[
            ("today", look(&today.day).0, t.highlight),
            ("chosen day's line", look(&chosen.day).1, t.highlight),
        ]);
    }
}

/// A dialog's buttons share its row in two equal parts at least, its text at
/// the start (windows-rows.md W-16, W-39): unstated, each button would be as
/// wide as its text at the row's end.
#[test]
fn a_dialog_s_buttons_share_the_row() {
    for theme in both_schemes() {
        let dialog = &theme.dialog;
        assert_eq!(
            dialog.button_row_shares,
            Some(DialogButtonShares::Equal { min_shares: 2 })
        );
        assert_eq!(dialog.text_align, Some(DialogTextAlign::Start));
    }
}

/// The title, the content and the command area each have ContentDialogPadding's 24, the title 12
/// over the content (windows-rows.md W-16, W-39): the content's 24 below stand over the line.
#[test]
fn a_dialog_s_areas_have_their_own_room() {
    for theme in both_schemes() {
        let dialog = &theme.dialog;
        assert_eq!(
            dialog.header_padding,
            Some(Edges::new(24.0, 24.0, 12.0, 24.0))
        );
        assert_eq!(dialog.panel.padding, Edges::new(0.0, 24.0, 24.0, 24.0));
        assert_eq!(dialog.footer_padding, Some(Edges::all(24.0)));
    }
}

/// The line over the command area stands always, in a dialog that does not scroll too, and none is
/// under the title (windows-rows.md W-16, W-39): unstated, a connector draws both, and while the
/// content scrolls alone.
#[test]
fn a_dialog_s_line_stands_over_the_command_area_always() {
    for (theme, line) in both_schemes().into_iter().zip([0x0000_000f, 0x0000_0019]) {
        assert_eq!(
            theme.dialog.area_line,
            Some(Stroke::uniform(1.0, srgb8(line)))
        );
        assert_eq!(
            theme.dialog.area_line_placement,
            Some(DialogAreaLinePlacement::FooterAlways)
        );
    }
}

/// The selected tab reaches 1 over its neighbours at both sides
/// (windows-rows.md W-89), and the pointer's fill of a segment ends 4 from
/// its item above and below, 4 at the group's ends and 2 between two items
/// (W-53), mirrored right to left: unstated, the line would stand on the
/// tab's edge, and the fill would touch the group's frame.
#[test]
fn a_selected_tab_and_a_hovered_segment_have_their_margins() {
    for (ctx, leading) in [
        (ThemeContext::light(), true),
        (ThemeContext::light().with_direction(Direction::Rtl), false),
    ] {
        let theme = Theme::preset(Preset::Windows11).resolve(&ctx);
        let tab = |state| theme.tab.tab(state).margin;
        assert_eq!(tab(SELECTED), Edges::new(0.0, -1.0, 0.0, -1.0));
        assert_eq!(tab(HOVER), Edges::ZERO);
        let hovered = |position| {
            let query: StyleQuery = StyleQuery::new(HOVER).position(position);
            theme.segmented_control.segment(query).margin
        };
        let [first, last] = if leading {
            [(2.0, 4.0), (4.0, 2.0)]
        } else {
            [(4.0, 2.0), (2.0, 4.0)]
        };
        for (position, (right, left)) in [
            (GroupPosition::First, first),
            (GroupPosition::Middle, (2.0, 2.0)),
            (GroupPosition::Last, last),
        ] {
            assert_eq!(hovered(position), Edges::new(4.0, right, 4.0, left));
        }
        let query: StyleQuery = StyleQuery::new(SELECTED).position(GroupPosition::First);
        let selected = theme.segmented_control.segment(query);
        assert_eq!(selected.margin, Edges::ZERO);
    }
}

/// The ring's line grows with it (windows.md E72), and the pointer's motion
/// shows a hidden scroll bar (E93): unstated, a ring of 64 would keep a line
/// of 3, and the bar would wait for a scroll.
#[test]
fn a_spinner_s_line_grows_and_a_motion_shows_the_scroll_bar() {
    for theme in both_schemes() {
        assert_eq!(theme.spinner.stroke_scales, Some(true));
        assert_eq!(theme.spinner.max_diameter, None);
        assert_eq!(
            theme.scrollbar.reveal,
            Some(ScrollbarReveal::ScrollOrPointer)
        );
    }
}

/// The bars at a selected item, the line under a selected segment and the dot
/// in the slider's handle have WinUI's sizes (windows.md E13 to E15, X10;
/// limits.md L204): swapped or left to a default they would still be drawn.
#[test]
fn the_marks_of_a_selection_have_winui_s_sizes() {
    for theme in both_schemes() {
        let size = |part: &PartStyle| (part.min_size, part.corners.radius);
        let bar = |radius| ([Some(3.0), Some(16.0)], CornerRadius::Uniform(radius));
        let selected = ListQuery::new(SELECTED);
        assert_eq!(size(&theme.list.selection_indicator(selected)), bar(1.5));
        assert_eq!(size(&theme.sidebar.selection_indicator(SELECTED)), bar(2.0));
        assert_eq!(
            size(&theme.combo_box.selection_indicator(SELECTED)),
            bar(1.5)
        );
        let line = theme.segmented_control.indicator(SELECTED);
        let radius = CornerRadius::Uniform(1.0);
        assert_eq!(size(&line), ([Some(16.0), Some(3.0)], radius));
        assert_eq!(line.margin, Edges::new(0.0, 0.0, 1.0, 0.0));
        let line = theme.segmented_control.indicator(SELECTED | PRESSED);
        assert_eq!(line.min_size, [Some(8.0), Some(3.0)]);
        for (state, diameter) in [
            (REST, 10.3),
            (HOVER, 14.0),
            (PRESSED, 8.5),
            (DISABLED, 14.0),
        ] {
            let dot = theme.slider.thumb_dot(state);
            assert_eq!(dot.min_size, [Some(diameter); 2], "{state:?}");
            assert_eq!(dot.max_size, [Some(diameter); 2], "{state:?}");
        }
    }
}

/// The list, the side bar, the menu, the combo box and both fields answer the
/// keys and the pointer as WinUI's controls (windows.md E35 to E65, E67);
/// unstated, a connector would leave them to its toolkit.
#[test]
fn lists_menus_and_fields_act_as_winui_s() {
    for theme in both_schemes() {
        assert_eq!(theme.list.interaction, Some(ListInteraction::WinUiListView));
        assert_eq!(
            theme.sidebar.interaction,
            Some(SidebarInteraction::WinUiNavigationView)
        );
        assert_eq!(
            theme.menu.interaction,
            Some(MenuInteraction::WinUiMenuFlyout)
        );
        assert_eq!(
            theme.combo_box.interaction,
            Some(ComboBoxInteraction::WinUiComboBox)
        );
        for field in [&theme.input, &theme.text_area] {
            assert_eq!(field.interaction, Some(InputInteraction::WinUiTextBox));
        }
    }
}

/// A busy bar draws WinUI's two segments and no groove (windows.md E69); with
/// the groove's fill left as at rest they would run on a grey line. Its
/// outline, 1 wide under a contrast theme, stays. The spinner's middle turns
/// once in 2000 / 3 ms (E71).
#[test]
fn busy_bars_and_spinners_move_as_winui_s() {
    for theme in both_schemes() {
        let bar = &theme.progress_bar;
        let busy = bar.track(WidgetState::INDETERMINATE);
        assert_eq!(busy.fill, Paint::None);
        assert!(busy.stated.contains(PartStated::FILL));
        assert_ne!(bar.track(REST).fill, Paint::None);
        assert_eq!(bar.indeterminate_period_ms, Some(2000));
        let curve = Timing::CubicBezier(0.4, 0.0, 0.6, 1.0);
        assert_eq!(
            bar.indeterminate_motion,
            Some(IndeterminateMotion::Segments(Arc::from([
                IndeterminateSegment::new(0.4, -0.4, 1.2, 0, 1500, curve),
                IndeterminateSegment::new(0.6, -0.9, 0.996, 750, 2000, curve),
            ])))
        );
        let spinner = &theme.spinner;
        assert!(
            spinner
                .period_ms
                .is_some_and(|period| (period - 666.666_7).abs() < 0.001)
        );
        assert_eq!(
            spinner.arc_motion,
            Some(ArcMotion::new(0.0, 180.0, 1000, 1000, 0, ArcTurns::Middle))
        );
    }
    for t in ContrastTheme::all() {
        let busy = t.resolve().progress_bar.track(WidgetState::INDETERMINATE);
        assert_eq!(busy.stroke, Stroke::uniform(1.0, t.window_text));
    }
}

/// A row of a combo box's open list is 37 high with its margin, as the
/// captured list of three rows, 121 high, has it (windows-rows.md W-118): with
/// the template's padding alone it would be 35 and the list 115.
#[test]
fn a_combo_box_s_row_is_as_high_as_captured() {
    for theme in both_schemes() {
        let combo = &theme.combo_box;
        let item = combo.item(REST);
        assert_eq!(item.padding, Edges::new(6.0, 12.0, 8.0, 12.0));
        assert_eq!(item.margin, Edges::new(2.0, 5.0, 2.0, 5.0));
        let bar = combo.selection_indicator(WidgetState::SELECTED);
        assert_eq!(bar.margin, Edges::new(0.0, 0.0, 0.0, 1.0));
        assert_eq!(bar.min_size, [Some(3.0), Some(16.0)]);
    }
}

/// Each popup's shadow as fitted to its capture (fits.md S5 to S8), and the
/// calendar's popup, a flyout's presenter, a flyout's and not the menu's
/// (windows.md E88).
#[test]
fn popups_cast_their_fitted_shadows() {
    let [light, dark] = both_schemes();
    for (theme, tooltip, menu, flyout, dialog) in [
        (
            light,
            0x21,
            0x24,
            0x24,
            [(3.0, 12.0, 1.8, 0x18), (37.0, 39.0, -1.4, 0x21)],
        ),
        (
            dark,
            0x3d,
            0x45,
            0x42,
            [(2.3, 12.0, 2.0, 0x38), (36.0, 38.0, -1.4, 0x45)],
        ),
    ] {
        let check = |part: &str, panel: &PartStyle, layers: &[(f32, f32, f32, u32)]| {
            let want: Vec<ShadowLayer> = layers
                .iter()
                .map(|&(down, blur, spread, alpha)| shadow(down, blur, spread, srgb8(alpha)))
                .collect();
            assert_eq!(panel.shadows.as_deref(), Some(want.as_slice()), "{part}");
        };
        check(
            "tooltip",
            &theme.tooltip.panel,
            &[(3.8, 6.0, -0.6, tooltip)],
        );
        check("menu", &theme.menu.panel(REST), &[(8.7, 12.0, -1.8, menu)]);
        check(
            "combo list",
            &theme.combo_box.list(REST),
            &[(8.7, 12.0, -1.8, menu)],
        );
        check(
            "popover",
            &theme.popover.panel,
            &[(7.8, 11.4, -1.1, flyout)],
        );
        check(
            "calendar",
            &theme.calendar.popup,
            &[(7.8, 11.4, -1.1, flyout)],
        );
        check("dialog", &theme.dialog.panel, &dialog);
    }
}

/// A tab's upper corners are round in every state, a hovered one's fill with
/// them (windows-rows.md W-116); on the selected tab alone, a hovered one
/// would be square.
#[test]
fn every_tab_has_round_upper_corners() {
    for theme in both_schemes() {
        for state in [REST, HOVER, PRESSED, SELECTED] {
            assert_eq!(
                theme.tab.tab(state).corners.radius,
                CornerRadius::PerCorner {
                    top_left: 8.0,
                    top_right: 8.0,
                    bottom_right: 0.0,
                    bottom_left: 0.0,
                },
                "{state:?}"
            );
        }
    }
}

/// The line between two tabs is hidden beside the selected tab and the
/// hovered one (backlog 118); without the rule it would run down both sides of
/// the selected tab's outline. A disabled tab does not answer the pointer, so
/// the line stays beside it.
#[test]
fn no_line_between_tabs_beside_the_selected_or_hovered_one() {
    for theme in both_schemes() {
        let alpha = |state| {
            look(&theme.tab.separator(state))
                .0
                .map(|color| color.to_srgb8()[3])
        };
        assert!(alpha(REST).is_some_and(|alpha| alpha > 0));
        for state in [SELECTED, HOVER, SELECTED | HOVER] {
            assert_eq!(alpha(state), Some(0), "{state:?}");
        }
        assert_eq!(alpha(DISABLED | HOVER), alpha(REST));
    }
}

/// The colours a contrast theme gives.
#[derive(Clone, Copy, Debug)]
struct ContrastTheme {
    scheme: Scheme,
    window: Color,
    window_text: Color,
    face: Color,
    button_text: Color,
    highlight: Color,
    highlight_text: Color,
    gray: Color,
    /// Not read for the two themes of Windows.
    hotlight: Option<Color>,
}

impl ContrastTheme {
    /// The themes of the rows below: *High Contrast Black* and *High Contrast
    /// White* as read on Windows 11 (windows-rows.md W-50, W-80), and eight
    /// colours of their own in either scheme, which tell apart what the two
    /// have alike.
    fn all() -> [Self; 4] {
        let apart = |scheme| Self {
            scheme,
            window: hex(0x01),
            window_text: hex(0x02),
            face: hex(0x03),
            button_text: hex(0x04),
            highlight: hex(0x05),
            highlight_text: hex(0x06),
            gray: hex(0x07),
            hotlight: Some(hex(0x08)),
        };
        [
            Self {
                scheme: Scheme::Dark,
                window: hex(0x202020),
                window_text: hex(0xffffff),
                face: hex(0x202020),
                button_text: hex(0xffffff),
                highlight: hex(0x8ee3f0),
                highlight_text: hex(0x263b50),
                gray: hex(0xa6a6a6),
                hotlight: None,
            },
            Self {
                scheme: Scheme::Light,
                window: hex(0xfffaef),
                window_text: hex(0x3d3d3d),
                face: hex(0xfffaef),
                button_text: hex(0x202020),
                highlight: hex(0x903909),
                highlight_text: hex(0xfff5e3),
                gray: hex(0x676767),
                hotlight: None,
            },
            apart(Scheme::Light),
            apart(Scheme::Dark),
        ]
    }

    /// The preset under this theme.
    fn resolve(&self) -> ResolvedTheme {
        self.resolve_in(Direction::Ltr)
    }

    /// The preset under this theme, laid out in `direction`.
    fn resolve_in(&self, direction: Direction) -> ResolvedTheme {
        use crate::reader::{OsColors, OsSelectionColors, OsSurfaceOverrides};
        let surface = |background, foreground| {
            Some(SurfaceColors {
                background: Some(background),
                foreground: Some(foreground),
                ..SurfaceColors::default()
            })
        };
        let colors = OsColors {
            surfaces: Some(OsSurfaceOverrides {
                window: surface(self.window, self.window_text),
                button: surface(self.face, self.button_text),
                ..OsSurfaceOverrides::default()
            }),
            selection: Some(OsSelectionColors::new(
                Some(self.highlight),
                Some(self.highlight_text),
                None,
                None,
            )),
            disabled_text: Some(self.gray),
            link: self.hotlight,
            ..OsColors::default()
        };
        let system = SystemOverrides {
            color_schemes: vec![((self.scheme, Contrast::High), colors)],
            ..SystemOverrides::default()
        };
        Theme::preset(Preset::Windows11)
            .with_system_overrides(system)
            .resolve(
                &ThemeContext::default()
                    .with_scheme(self.scheme)
                    .with_contrast(Contrast::High)
                    .with_direction(direction),
            )
    }

    /// Each row's colour is the one it names.
    fn check(&self, rows: &[(&str, Option<Color>, Color)]) {
        for (cell, got, want) in rows {
            assert_eq!(*got, Some(*want), "{cell} in {self:?}");
        }
    }
}

/// The fill and the outline of a part.
fn look(part: &PartStyle) -> (Option<Color>, Option<Color>) {
    (solid(&part.fill), stroke_color(&part.stroke))
}

const HOVER: WidgetState = WidgetState::HOVER;
const PRESSED: WidgetState = WidgetState::PRESSED;
const SELECTED: WidgetState = WidgetState::SELECTED;
const CHECKED: WidgetState = WidgetState::CHECKED;
const DISABLED: WidgetState = WidgetState::DISABLED;
const REST: WidgetState = WidgetState::NONE;

/// WinUI draws every text under a contrast theme, and every icon that is a
/// glyph of its font, in the window's text colour on a plate of the window's
/// colour, disabled in the grey text, whatever it stands on (windows-rows.md
/// W-154, windows.md E156). In the brushes' colours a hovered menu item's text
/// was the highlighted text. A link's is the hotlight's, and a tab's keeps its
/// brushes and has no plate, as the marks that are animated pictures do.
#[test]
fn contrast_themes_lay_texts_on_a_plate() {
    let states = [
        REST,
        HOVER,
        PRESSED,
        SELECTED,
        CHECKED,
        WidgetState::OPEN,
        SELECTED | HOVER,
        CHECKED | PRESSED,
        DISABLED,
        SELECTED | DISABLED,
        CHECKED | DISABLED,
    ];
    for t in ContrastTheme::all() {
        let theme = t.resolve();
        for state in states {
            let row = ListQuery::new(state);
            let push = ButtonQuery::new(state);
            let texts = [
                ("button", theme.button.label(push)),
                (
                    "primary button",
                    theme.button.label(ButtonQuery::primary().state(state)),
                ),
                ("check box", theme.checkbox.label(state)),
                ("radio button", theme.radio.label(state)),
                ("switch", theme.switch.label(state)),
                ("field", theme.input.text(state)),
                ("placeholder", theme.input.placeholder(state)),
                ("field's helper", theme.input.helper_text(state)),
                ("text area", theme.text_area.text(state)),
                (
                    "text area's placeholder",
                    theme.text_area.placeholder(state),
                ),
                ("text area's helper", theme.text_area.helper_text(state)),
                ("combo box", theme.combo_box.label(state)),
                (
                    "combo box's placeholder",
                    theme.combo_box.placeholder(state),
                ),
                ("combo box's row", theme.combo_box.item_label(state)),
                ("segment", theme.segmented_control.label(state)),
                ("list row", theme.list.item_label(row)),
                ("list header", theme.list.header_label(row)),
                ("tree row", theme.tree.item_label(state)),
                ("side bar item", theme.sidebar.item_label(state)),
                ("side bar header", theme.sidebar.section_header(state)),
                ("menu item", theme.menu.item_label(state)),
                ("menu shortcut", theme.menu.shortcut(state)),
                ("menu bar item", theme.menu_bar.item_label(state)),
                ("tool button", theme.toolbar.button_label(state)),
                ("breadcrumb", theme.breadcrumb.item_label(state)),
                ("expander", theme.expander.header_label(state)),
                ("group box", theme.group_box.title(state)),
                (
                    "calendar's day",
                    theme
                        .calendar
                        .day_label(CalendarQuery::new(state).variant(CalendarDay::Today)),
                ),
            ];
            let icons = [
                ("button", theme.button.icon(push)),
                ("tree arrow", theme.tree.arrow(state)),
                ("side bar item", theme.sidebar.item_icon(state)),
                ("menu item", theme.menu.icon(state)),
                ("menu check", theme.menu.check(state)),
                ("submenu arrow", theme.menu.submenu_arrow(state)),
                ("tool button", theme.toolbar.button_icon(state)),
            ];
            let ink = if state.contains(DISABLED) {
                t.gray
            } else {
                t.window_text
            };
            let plate = Some(t.window);
            for (name, text) in &texts {
                assert_eq!(text.color, ink, "{name}, {state:?} in {t:?}");
                assert_eq!(text.plate, plate, "{name}, {state:?} in {t:?}");
                assert!(text.stated.contains(TextStated::PLATE), "{name}");
            }
            for (name, icon) in &icons {
                assert_eq!(icon.color, ink, "{name}'s icon, {state:?} in {t:?}");
                assert_eq!(icon.plate, plate, "{name}'s icon, {state:?} in {t:?}");
            }
            let link = theme.link.label(state);
            let hotlight = if state.contains(DISABLED) {
                t.gray
            } else {
                theme.colors.link
            };
            assert_eq!((link.color, link.plate), (hotlight, plate), "{state:?}");
            assert_eq!(theme.tab.label(state).plate, None, "{state:?}");
            assert_eq!(theme.tab.close_icon(state).plate, None, "{state:?}");
            assert_eq!(theme.checkbox.checkmark(state).plate, None, "{state:?}");
            assert_eq!(theme.combo_box.chevron(state).plate, None, "{state:?}");
            assert_eq!(theme.expander.arrow(state).plate, None, "{state:?}");
        }
        if let Some(hotlight) = t.hotlight {
            assert_eq!(theme.colors.link, hotlight);
        }
        for text in [
            &theme.menu.section_label,
            &theme.calendar.title,
            &theme.calendar.weekday_label,
            &theme.dialog.title,
            &theme.dialog.body,
            &theme.popover.text,
            &theme.tooltip.text,
            &theme.status_bar.label,
        ] {
            assert_eq!((text.color, text.plate), (t.window_text, Some(t.window)));
        }
        for kind in STATUS_KINDS {
            for text in [theme.message.label(kind), theme.badge.label(kind)] {
                assert_eq!((text.color, text.plate), (t.window_text, Some(t.window)));
            }
            assert_eq!(theme.message.icon(kind).plate, None);
        }
    }
    for theme in both_schemes() {
        assert_eq!(theme.menu.item_label(HOVER).plate, None);
        assert!(
            !theme
                .menu
                .item_label(HOVER)
                .stated
                .contains(TextStated::PLATE)
        );
    }
}

/// A tree's row in each state: its fill, its outline of 1 and the bar of a
/// selected one (windows.md E152;
/// `TreeViewItemSelectionIndicatorForeground…`). Without a look of its own
/// the row had the list's, the highlight for its fill.
#[test]
fn contrast_themes_outline_a_tree_s_rows() {
    for t in ContrastTheme::all() {
        let theme = t.resolve();
        for (state, fill, outline, bar) in [
            (REST, t.window, t.window, None),
            (HOVER, t.window, t.highlight, None),
            (PRESSED, t.window, t.window, None),
            (DISABLED, t.window, t.window, None),
            (SELECTED, t.window, t.highlight, Some(t.highlight)),
            (SELECTED | HOVER, t.face, t.button_text, Some(t.button_text)),
            (SELECTED | PRESSED, t.face, t.face, Some(t.button_text)),
            (SELECTED | DISABLED, t.window, t.gray, Some(t.gray)),
        ] {
            let tree = theme.tree.parts(state);
            let what = format!("{state:?} in {t:?}");
            assert_eq!(solid(&tree.highlight.fill), Some(fill), "{what}");
            let outline = Stroke::uniform(1.0, outline);
            assert_eq!(tree.highlight.stroke, outline, "{what}");
            assert_eq!(solid(&tree.selection_indicator.fill), bar, "{what}");
        }
    }
}

/// Under a contrast theme a tree's row is 38 high and its content, its arrow's
/// box and with it its text stand 3 further in, and a chosen row's bar 1 in
/// from the highlight's leading edge (windows-rows.md W-150).
#[test]
fn a_contrast_theme_makes_a_tree_s_row_higher() {
    for direction in [Direction::Ltr, Direction::Rtl] {
        let side = |edges: Edges| match direction {
            Direction::Ltr => edges.left,
            Direction::Rtl => edges.right,
        };
        let plain = ThemeContext::light().with_direction(direction);
        let plain = Theme::preset(Preset::Windows11).resolve(&plain);
        for (theme, height, above, below, arrow) in std::iter::once((plain, 32.0, 5.0, 7.0, 4.0))
            .chain(ContrastTheme::all().map(|t| (t.resolve_in(direction), 38.0, 8.0, 10.0, 7.0)))
        {
            let high = height > 32.0;
            let parts = theme.tree.parts(SELECTED);
            assert_eq!(parts.row.min_size, [None, Some(height)], "{direction:?}");
            assert_eq!(parts.row.padding.top, above, "{direction:?}");
            assert_eq!(parts.row.padding.bottom, below, "{direction:?}");
            assert_eq!(side(parts.arrow_button.margin), arrow, "{direction:?}");
            let bar = parts.selection_indicator;
            let leading = match direction {
                Direction::Ltr => PartStated::MARGIN_LEFT,
                Direction::Rtl => PartStated::MARGIN_RIGHT,
            };
            assert_eq!(bar.stated.contains(leading), high, "{direction:?}");
            assert!(!bar.stated.contains(PartStated::MARGIN_TOP));
            if high {
                assert_eq!(side(bar.margin), 1.0, "{direction:?}");
            }
        }
    }
}

/// In light and dark a tree's row is filled as a list's, in every state but
/// one: a selected row of a disabled tree has no fill, and its bar is in the
/// disabled text's colour, 3 by 16 as a list's (windows.md E150, E152).
#[test]
fn a_disabled_tree_s_selected_row_has_no_fill() {
    for theme in both_schemes() {
        for state in [
            REST,
            HOVER,
            PRESSED,
            SELECTED,
            SELECTED | HOVER,
            SELECTED | PRESSED,
            DISABLED,
        ] {
            let own = theme.tree.highlight(state);
            assert_eq!(own, PartStyle::default(), "{state:?}");
        }
        let off = theme.tree.highlight(SELECTED | DISABLED);
        assert_eq!(off.fill, Paint::None);
        assert!(off.stated.contains(PartStated::FILL));
        let bar = |state| theme.tree.selection_indicator(state);
        for state in [SELECTED, SELECTED | HOVER, SELECTED | PRESSED] {
            let list = theme.list.selection_indicator(ListQuery::new(state)).fill;
            assert!(solid(&list).is_some(), "{state:?}");
            assert_eq!(bar(state).fill, list, "{state:?}");
        }
        let text = theme.tree.item_label(DISABLED).color;
        assert_eq!(solid(&bar(SELECTED | DISABLED).fill), Some(text));
        assert_eq!(bar(SELECTED).min_size, [Some(3.0), Some(16.0)]);
        assert_eq!(bar(SELECTED).corners, Corners::uniform(2.0));
        assert_eq!(bar(REST).fill, PartStyle::default().fill);
    }
}

/// The box of a tree's arrow is as high as the row's content (windows.md
/// E153): WinUI's 20 where the text's line, 18.62 at 14 px, is lower, and the
/// line where the system's text size makes it higher, 1.5 times that. A box
/// of 20 alone left the arrow's press a part of such a row.
#[test]
fn a_tree_s_arrow_s_box_grows_with_the_text() {
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let height = |scale| {
            let ctx = ctx.clone().with_text_scale(scale);
            let scaled = Theme::preset(Preset::Windows11).resolve(&ctx);
            let [width, height] = scaled.tree.arrow_button(REST).min_size;
            assert_eq!(width, Some(40.0));
            (height, scaled.typography.body.line_height)
        };
        assert_eq!(height(1.0).0, Some(20.0));
        let (box_height, line) = height(1.5);
        assert!(line > 20.0);
        assert_eq!(box_height, Some(line));
    }
}

/// windows.md, *High contrast*: the lists, the menus, the side bar and the
/// combo box, each cell (D33, E9).
#[test]
fn contrast_themes_colour_lists_and_menus() {
    for t in ContrastTheme::all() {
        let theme = t.resolve();
        let (list, menu, bar) = (&theme.list, &theme.menu, &theme.menu_bar);
        let (sidebar, combo) = (&theme.sidebar, &theme.combo_box);
        let item = |state| ListQuery::new(state);
        t.check(&[
            ("menu outline", look(&menu.panel(REST)).1, t.window_text),
            (
                "menu separator",
                look(&menu.separator(REST)).0,
                t.window_text,
            ),
            ("combo fill", look(&combo.field(REST)).0, t.face),
            ("combo fill, hovered", look(&combo.field(HOVER)).0, t.window),
            ("combo fill, pressed", look(&combo.field(PRESSED)).0, t.face),
            ("combo list", look(&combo.list(REST)).0, t.face),
            (
                "combo list outline",
                look(&combo.list(REST)).1,
                t.button_text,
            ),
            (
                "selected row's bar",
                look(&list.selection_indicator(item(SELECTED))).0,
                t.highlight_text,
            ),
            (
                "selected row's bar, disabled",
                look(&list.selection_indicator(item(SELECTED | DISABLED))).0,
                t.gray,
            ),
            (
                "side bar's bar",
                look(&sidebar.selection_indicator(SELECTED)).0,
                t.highlight_text,
            ),
            (
                "combo item's bar",
                look(&combo.selection_indicator(SELECTED)).0,
                t.highlight,
            ),
        ]);
        for state in [HOVER, PRESSED] {
            t.check(&[
                (
                    "list row",
                    look(&list.highlight(item(state))).0,
                    t.highlight,
                ),
                ("menu item", look(&menu.item(state)).0, t.highlight),
            ]);
        }
        for state in [HOVER, PRESSED, SELECTED] {
            t.check(&[
                ("side bar item", look(&sidebar.item(state)).0, t.highlight),
                ("combo item", look(&combo.item(state)).0, t.highlight),
            ]);
        }
        assert!(
            matches!(menu.panel(REST).stroke, Stroke::Uniform { width, .. } if width == 2.0 * theme.layout.border_width)
        );
        // MenuBarItemBorderThickness 2, in every state (W-113).
        for (state, color) in [
            (REST, t.button_text),
            (HOVER, t.highlight),
            (PRESSED, t.highlight),
            (WidgetState::OPEN, t.highlight),
        ] {
            assert_eq!(
                bar.item(state).stroke,
                Stroke::uniform(2.0, color),
                "{state:?}"
            );
        }
        for panel in [
            &menu.panel(REST),
            &combo.list(REST),
            &theme.popover.panel,
            &theme.tooltip.panel,
            &theme.dialog.panel,
        ] {
            // None stated, not left unstated, which would be the toolkit's own shadow.
            assert!(panel.stated.contains(PartStated::SHADOWS));
            assert_eq!(panel.shadows, None);
        }
    }
}

/// What a contrast theme's own colours do not give, by the path in the
/// serialized theme, each with its source.
#[cfg(feature = "serde")]
const NOT_A_SYSTEM_COLOR: [&str; 3] = [
    // A role every theme has; no popup states a shadow under high contrast (windows.md E9).
    ".colors.shadow",
    // `ContentDialogSmokeFill`: the window colour at 0.8 (ContentDialog_themeresources.xaml).
    ".colors.scrim",
    // The disabled sizer, the grip's one rule: the button text at 0.45 (windows.md E84).
    ".splitter.grip.rules[0]",
];

/// The colours in `value`, at `path`, that are drawn and not in `system`.
#[cfg(feature = "serde")]
fn other_colors(
    value: &serde_json::Value,
    path: &str,
    system: &[serde_json::Value],
    found: &mut Vec<String>,
) {
    use serde_json::Value;
    match value {
        Value::Object(map) => {
            for (key, value) in map {
                other_colors(value, &format!("{path}.{key}"), system, found);
            }
        }
        Value::Array(values) => {
            for (i, value) in values.iter().enumerate() {
                other_colors(value, &format!("{path}[{i}]"), system, found);
            }
        }
        Value::String(text) => {
            let color = text.starts_with('#') || text.starts_with("srgb(");
            // `#rrggbb00` draws nothing.
            let clear = text.len() == 9 && text.ends_with("00");
            if color && !clear && !system.contains(value) {
                found.push(format!("{path}: {text}"));
            }
        }
        _ => {}
    }
}

/// Under a contrast theme every colour stated is one of the theme's own, but
/// those of [`NOT_A_SYSTEM_COLOR`]: a part that forgets it keeps a colour of
/// the light or the dark scheme and is named here. The two themes of Windows
/// are left out, their hotlight not read.
#[cfg(feature = "serde")]
#[test]
fn contrast_themes_state_no_colour_of_a_scheme() -> TestResult {
    for t in ContrastTheme::all() {
        let Some(hotlight) = t.hotlight else {
            continue;
        };
        let system = [
            t.window,
            t.window_text,
            t.face,
            t.button_text,
            t.highlight,
            t.highlight_text,
            t.gray,
            hotlight,
        ]
        .map(serde_json::to_value)
        .into_iter()
        .collect::<Result<Vec<_>, _>>()?;
        let mut found = Vec::new();
        other_colors(&serde_json::to_value(t.resolve())?, "", &system, &mut found);
        let (known, others): (Vec<_>, Vec<_>) = found
            .into_iter()
            .partition(|at| NOT_A_SYSTEM_COLOR.iter().any(|known| at.starts_with(known)));
        assert!(others.is_empty(), "{:?}: {others:#?}", t.scheme);
        for path in NOT_A_SYSTEM_COLOR {
            assert!(known.iter().any(|at| at.starts_with(path)), "{path}");
        }
    }
    Ok(())
}

/// The surfaces and the muted text: the card, a table's header and the
/// window's roles (windows-rows.md W-106, W-107), which kept the light and the
/// dark scheme's colours.
#[test]
fn contrast_themes_colour_surfaces() {
    for t in ContrastTheme::all() {
        let theme = t.resolve();
        let card = theme.card.container(REST);
        let window = &theme.colors.window;
        t.check(&[
            ("card", look(&card).0, t.face),
            ("card outline", look(&card).1, t.button_text),
            (
                "list header",
                look(&theme.list.header(ListQuery::new(REST))).0,
                t.window,
            ),
            ("window", window.background, t.window),
            ("text", window.foreground, t.window_text),
            ("muted text", window.foreground_muted, t.window_text),
            ("border", window.border, t.window_text),
        ]);
        // A status as the InfoBar's icon draws it (W-108), its text readable on it.
        let colors = &theme.colors;
        for status in [
            &colors.error,
            &colors.warning,
            &colors.success,
            &colors.info,
        ] {
            t.check(&[
                ("status", Some(status.fill), t.highlight),
                ("status text", Some(status.foreground), t.highlight_text),
            ]);
        }
    }
}

/// windows.md, *High contrast*: the switch, the slider and the scroll bar,
/// each cell (D33).
#[test]
fn contrast_themes_colour_switch_slider_and_scroll_bar() {
    for t in ContrastTheme::all() {
        let theme = t.resolve();
        let track = |state| look(&theme.switch.track(state));
        let thumb = |state| look(&theme.switch.thumb(state)).0;
        t.check(&[
            ("off track", track(REST).0, t.face),
            ("off outline", track(REST).1, t.button_text),
            ("off thumb", thumb(REST), t.button_text),
            ("off track, disabled", track(DISABLED).0, t.window),
            ("off outline, disabled", track(DISABLED).1, t.gray),
            ("off thumb, disabled", thumb(DISABLED), t.gray),
            ("on track", track(CHECKED).0, t.highlight),
            ("on outline", track(CHECKED).1, t.highlight),
            ("on thumb", thumb(CHECKED), t.highlight_text),
            ("on track, disabled", track(CHECKED | DISABLED).0, t.window),
            ("on outline, disabled", track(CHECKED | DISABLED).1, t.gray),
            ("on thumb, disabled", thumb(CHECKED | DISABLED), t.gray),
            ("groove", look(&theme.slider.track(REST)).0, t.button_text),
            (
                "groove, disabled",
                look(&theme.slider.track(DISABLED)).0,
                t.gray,
            ),
            (
                "filled part",
                look(&theme.slider.active_track(REST)).0,
                t.highlight,
            ),
            (
                "filled part, disabled",
                look(&theme.slider.active_track(DISABLED)).0,
                t.gray,
            ),
            ("handle", look(&theme.slider.thumb(REST)).0, t.button_text),
            ("dot", look(&theme.slider.thumb_dot(REST)).0, t.button_text),
            (
                "dot, hovered",
                look(&theme.slider.thumb_dot(HOVER)).0,
                t.highlight,
            ),
            (
                "dot, disabled",
                look(&theme.slider.thumb_dot(DISABLED)).0,
                t.gray,
            ),
            (
                "scroll thumb",
                look(&theme.scrollbar.thumb(REST)).0,
                t.button_text,
            ),
            (
                "scroll thumb, disabled",
                look(&theme.scrollbar.thumb(DISABLED)).0,
                t.gray,
            ),
        ]);
        for state in [HOVER, PRESSED] {
            t.check(&[
                (
                    "scroll thumb",
                    look(&theme.scrollbar.thumb(state)).0,
                    t.button_text,
                ),
                ("off track", track(state).0, t.highlight_text),
                ("off outline", track(state).1, t.highlight),
                ("off thumb", thumb(state), t.highlight),
                ("on track", track(CHECKED | state).0, t.face),
                ("on outline", track(CHECKED | state).1, t.button_text),
                ("on thumb", thumb(CHECKED | state), t.button_text),
            ]);
        }
        // Pressed, the dot is the hotlight (windows-rows.md W-114), not read of Windows' own two.
        if let Some(hotlight) = t.hotlight {
            let dot = theme.slider.thumb_dot(PRESSED);
            t.check(&[("dot, pressed", look(&dot).0, hotlight)]);
        }
        let width = theme.layout.border_width;
        assert_eq!(
            theme.switch.track(CHECKED).stroke,
            Stroke::uniform(width, t.highlight)
        );
        assert_eq!(theme.slider.track(REST).min_size, [None, Some(2.0)]);
    }
}

/// windows.md, *High contrast*: the tab, the expander, the segmented control
/// (backlog 1636), the link (D34), the disabled field (D35) and the tool
/// bar's button, each cell.
#[test]
fn contrast_themes_colour_tabs_links_and_fields() {
    for t in ContrastTheme::all() {
        let theme = t.resolve();
        let tab = |state: WidgetState| look(&theme.tab.tab(state)).0;
        let tab_text = |state: WidgetState| Some(theme.tab.label(state).color);
        let expander = &theme.expander;
        let segments = &theme.segmented_control;
        t.check(&[
            ("tab", tab(REST), t.face),
            ("tab text", tab_text(REST), t.window_text),
            (
                "line between tabs",
                look(&theme.tab.separator(REST)).0,
                t.window_text,
            ),
            (
                "expander arrow's box",
                look(&expander.arrow_button(REST)).0,
                t.face,
            ),
            (
                "expander arrow's box's line",
                look(&expander.arrow_button(REST)).1,
                t.button_text,
            ),
            (
                "expander arrow's box's line, hovered",
                look(&expander.arrow_button(HOVER)).1,
                t.highlight,
            ),
            (
                "expander arrow's box's line, pressed",
                look(&expander.arrow_button(PRESSED)).1,
                t.highlight,
            ),
            ("selected tab", tab(SELECTED), t.window),
            ("selected tab text", tab_text(SELECTED), t.highlight),
            ("expander header", look(&expander.header(REST)).0, t.face),
            (
                "expander outline",
                look(&expander.container(REST)).1,
                t.button_text,
            ),
            (
                "expander outline, disabled",
                look(&expander.container(DISABLED)).1,
                t.gray,
            ),
            (
                "selected segment's outline",
                look(&segments.segment(SELECTED)).1,
                t.window_text,
            ),
            (
                "selected segment's line",
                look(&segments.indicator(SELECTED)).0,
                t.window,
            ),
            (
                "selected segment's line, pressed",
                look(&segments.indicator(SELECTED | PRESSED)).0,
                t.window,
            ),
            (
                "dialog's button row",
                look(&theme.dialog.button_row).0,
                t.window,
            ),
            (
                "field outline, disabled",
                look(&theme.input.field(DISABLED)).1,
                t.gray,
            ),
        ]);
        for state in [HOVER, PRESSED] {
            t.check(&[
                ("tab", tab(state), t.highlight),
                ("tab text", tab_text(state), t.highlight_text),
                ("expander header", look(&expander.header(state)).0, t.face),
                (
                    "expander outline",
                    look(&expander.container(state)).1,
                    t.highlight,
                ),
                (
                    "tool button",
                    look(&theme.toolbar.button(state)).0,
                    t.highlight,
                ),
            ]);
        }
        for state in [HOVER, PRESSED, SELECTED] {
            t.check(&[("segment", look(&segments.segment(state)).0, t.highlight)]);
        }
        assert!(
            matches!(expander.container(REST).stroke, Stroke::Uniform { width, .. } if width == 2.0 * theme.layout.border_width)
        );
    }
}

/// The message, the badge and the calendar's popup under a contrast theme (the
/// `HighContrast` dictionaries of InfoBar, InfoBadge and CalendarView at
/// microsoft-ui-xaml 2.7.2).
#[test]
fn contrast_themes_colour_messages_and_badges() {
    for t in ContrastTheme::all() {
        let theme = t.resolve();
        for kind in STATUS_KINDS {
            t.check(&[
                ("message", look(&theme.message.container(kind)).0, t.window),
                (
                    "message outline",
                    look(&theme.message.container(kind)).1,
                    t.button_text,
                ),
                (
                    "message icon",
                    Some(theme.message.icon(kind).color),
                    t.highlight,
                ),
                ("badge", look(&theme.badge.container(kind)).0, t.highlight),
            ]);
        }
        t.check(&[
            ("calendar popup", look(&theme.calendar.popup).0, t.face),
            (
                "calendar popup's outline",
                look(&theme.calendar.popup).1,
                t.button_text,
            ),
        ]);
    }
}

/// Under high contrast every outline is uniform, also where the system
/// states some of its colours alone (no highlight, no window text): the
/// hovered push button's, the primary button's, a checked push button's and
/// a checked toolbar button's, the text field's and the combo box's state no
/// elevation edge.
#[test]
fn a_partial_high_contrast_states_no_elevation_edge() {
    let [button_text, gray] = [2, 5].map(|b| Color::from_srgb8(0, 0, b, 0xff));
    let ctx = ThemeContext::light().with_contrast(Contrast::High);
    let partial = Theme::preset(Preset::Windows11)
        .with_system_overrides(high_contrast_system(button_text, None, gray))
        .resolve(&ctx);
    assert_eq!(partial.context.contrast, Contrast::High);
    let checked = WidgetState::CHECKED;
    for state in [
        WidgetState::NONE,
        WidgetState::HOVER,
        WidgetState::PRESSED,
        WidgetState::DISABLED,
    ] {
        let rows = [
            ("push", partial.button.body(ButtonQuery::new(state)).stroke),
            (
                "primary",
                partial
                    .button
                    .body(ButtonQuery::primary().state(state))
                    .stroke,
            ),
            (
                "checked",
                partial
                    .button
                    .body(ButtonQuery::new(checked | state))
                    .stroke,
            ),
            ("tool", partial.toolbar.button(checked | state).stroke),
            ("input", partial.input.field(state).stroke),
            ("text area", partial.text_area.field(state).stroke),
            ("combo", partial.combo_box.field(state).stroke),
        ];
        for (name, got) in rows {
            assert!(
                matches!(got, Stroke::None | Stroke::Uniform { .. }),
                "{state:?} {name}: {got:?}"
            );
        }
    }
}

/// Under a palette kept under high contrast
/// (`preserve_palette_in_high_contrast`, spec §6, step 1) the palette's
/// `border` stands over the high-contrast colours of the text field's, the
/// text area's, the combo box's and the push button's outline in every state;
/// the primary button's outline, which no palette slot restates, stays the
/// high-contrast highlight.
#[test]
fn a_palette_kept_under_high_contrast_stands_over_its_outlines() {
    let [button_text, highlight, highlight_text, gray] =
        [2, 3, 4, 5].map(|b| Color::from_srgb8(0, 0, b, 0xff));
    let p = distinct_palette(Scheme::Light);
    let ctx = ThemeContext::light().with_contrast(Contrast::High);
    let kept = Theme::preset(Preset::Windows11)
        .with_system_overrides(high_contrast_system(
            button_text,
            Some([highlight, highlight_text]),
            gray,
        ))
        .with_palette(p.clone())
        .preserve_palette_in_high_contrast(true)
        .resolve(&ctx);
    assert_eq!(kept.context.contrast, Contrast::High);
    for state in [WidgetState::NONE, WidgetState::HOVER, WidgetState::PRESSED] {
        assert_eq!(
            stroke_color(&kept.input.field(state).stroke),
            Some(p.border),
            "{state:?}"
        );
        assert_eq!(
            stroke_color(&kept.text_area.field(state).stroke),
            Some(p.border),
            "{state:?}"
        );
    }
    for state in [
        WidgetState::NONE,
        WidgetState::HOVER,
        WidgetState::PRESSED,
        WidgetState::DISABLED,
    ] {
        assert_eq!(
            stroke_color(&kept.combo_box.field(state).stroke),
            Some(p.border),
            "{state:?}"
        );
        assert_eq!(
            stroke_color(&kept.button.body(state).stroke),
            Some(p.border),
            "{state:?}"
        );
    }
    let primary = |state| kept.button.body(ButtonQuery::primary().state(state)).stroke;
    for state in [WidgetState::NONE, WidgetState::PRESSED] {
        assert_eq!(
            primary(state),
            Stroke::uniform(kept.layout.border_width, highlight),
            "{state:?}"
        );
    }
}

/// High contrast's grounds, layers and fainter texts are the system's, a
/// palette kept there or not.
#[test]
fn a_palette_kept_under_high_contrast_leaves_the_system_s_grounds_and_layers() {
    let [button_text, highlight, highlight_text, gray] =
        [2, 3, 4, 5].map(|b| Color::from_srgb8(0, 0, b, 0xff));
    let ctx = ThemeContext::light().with_contrast(Contrast::High);
    let system = Theme::preset(Preset::Windows11).with_system_overrides(high_contrast_system(
        button_text,
        Some([highlight, highlight_text]),
        gray,
    ));
    let kept = system
        .clone()
        .with_palette(distinct_palette(Scheme::Light))
        .preserve_palette_in_high_contrast(true)
        .resolve(&ctx);
    let system = system.resolve(&ctx);
    let (none, hover, pressed, selected) = (
        WidgetState::NONE,
        WidgetState::HOVER,
        WidgetState::PRESSED,
        WidgetState::SELECTED,
    );
    let fills = |t: &ResolvedTheme| {
        [
            solid(&t.menu.panel(none).fill),
            solid(&t.combo_box.list(none).fill),
            solid(&t.calendar.popup.fill),
            solid(&t.tab.tab(hover).fill),
            solid(&t.tab.tab(pressed).fill),
            solid(&t.tab.tab(selected).fill),
            solid(&t.list.highlight(ListQuery::new(hover)).fill),
            solid(&t.list.highlight(ListQuery::new(pressed)).fill),
            solid(&t.toolbar.button(pressed).fill),
            Some(t.breadcrumb.item_label(pressed).color),
        ]
    };
    assert_eq!(fills(&kept), fills(&system));
}

/// The focus visual is the 2px outer ring around the 1px inner one in
/// `FocusStrokeColorInner` (#B3FFFFFF / #B3000000), 1 px outside the part
/// (Button's `FocusVisualMargin` -3); a list row's lies inside it, its outer
/// ring's inner edge 3 px inside (`ListViewItem`'s `FocusVisualMargin` 1,
/// ListViewItem_themeresources.xaml:248-252); under high contrast the rings
/// are the window text around the window (Common_themeresources_any.xaml:472,
/// :473; ListViewItem_themeresources.xaml:94, :95).
#[test]
fn the_focus_visual_is_two_rings_and_a_list_row_s_lies_inside_it() -> TestResult {
    use crate::reader::{OsColors, OsSurfaceOverrides};
    for (theme, inner) in both_schemes().into_iter().zip([0xffff_ffb3, 0x0000_00b3]) {
        let ring = &theme.focus_ring;
        assert_eq!(ring.kind, FocusKind::Ring);
        assert_eq!(ring.stroke, Stroke::uniform(2.0, theme.colors.focus_ring));
        assert_eq!(ring.inner_stroke, Stroke::uniform(1.0, srgb8(inner)));
        assert_eq!(ring.offset, 1.0);
        assert_eq!(ring.trigger, Some(FocusTrigger::KeyboardOnly));
        let row = theme.list.row(ListQuery::new(WidgetState::NONE));
        let Some(row_ring) = row.focus.as_deref() else {
            return Err("the list row states no focus ring".into());
        };
        assert_eq!(row_ring.offset, -3.0);
        assert_eq!(
            (&row_ring.stroke, &row_ring.inner_stroke, row_ring.trigger),
            (&ring.stroke, &ring.inner_stroke, ring.trigger)
        );
        // Round the whole control, 7 px out at the sides: a check box's and a radio button's 3 px
        // out above and below, a slider's on its edge (windows.md E6, W-8); with the corners of the
        // captures (windows-rows.md W-119), which the parts, without corners, do not give. Round a
        // switch the same 7 and 3 from an area 5 higher and lower than the track (windows.md E134);
        // round a sidebar's item on the item with its margin of 4,2 (windows.md E139).
        for (part, offset, sides, radius) in [
            (theme.checkbox.container(WidgetState::NONE), 1.0, 5.0, 8.0),
            (theme.radio.container(WidgetState::NONE), 1.0, 5.0, 8.0),
            (theme.slider.container(WidgetState::NONE), -2.0, 5.0, 6.5),
            (theme.switch.container(WidgetState::NONE), 6.0, 5.0, 8.0),
            (theme.sidebar.item(WidgetState::NONE), 0.0, 2.0, 3.0),
        ] {
            let Some(control_ring) = part.focus.as_deref() else {
                return Err("the control states no focus ring".into());
            };
            let mut want = ring.clone();
            (want.offset, want.offset_sides) = (offset, Some(sides));
            want.corners = Some(Corners::uniform(radius));
            assert_eq!(control_ring, &want);
        }
    }
    let [window_text, window] = [1, 2].map(|b| Color::from_srgb8(0, 0, b, 0xff));
    let colors = OsColors {
        surfaces: Some(OsSurfaceOverrides {
            window: Some(SurfaceColors {
                background: Some(window),
                foreground: Some(window_text),
                ..SurfaceColors::default()
            }),
            ..OsSurfaceOverrides::default()
        }),
        ..OsColors::default()
    };
    let system = SystemOverrides {
        color_schemes: vec![((Scheme::Light, Contrast::High), colors)],
        ..SystemOverrides::default()
    };
    let theme = Theme::preset(Preset::Windows11).with_system_overrides(system);
    let high = theme.resolve(&ThemeContext::light().with_contrast(Contrast::High));
    assert_eq!(high.context.contrast, Contrast::High);
    assert_eq!(high.focus_ring.stroke, Stroke::uniform(2.0, window_text));
    assert_eq!(high.focus_ring.inner_stroke, Stroke::uniform(1.0, window));
    let row = high.list.row(ListQuery::new(WidgetState::NONE));
    let Some(row_ring) = row.focus.as_deref() else {
        return Err("the high-contrast list row states no focus ring".into());
    };
    assert_eq!(row_ring.inner_stroke, Stroke::uniform(1.0, window));
    Ok(())
}

// ---------------------------------------------------------------------------
// The palette and the explicit accent
// ---------------------------------------------------------------------------

/// The 8-bit opaque colour `0xRRGGBB`.
fn hex(rgb: u32) -> Color {
    let [_, r, g, b] = rgb.to_be_bytes();
    Color::from_srgb8(r, g, b, u8::MAX)
}

/// An explicit accent whose text is white in both schemes
/// (`accent-decision.md`, W4's cases).
const PURPLE: u32 = 0x5c2d91;

/// A palette for `scheme` whose every slot has a colour of its own.
fn distinct_palette(scheme: Scheme) -> Palette {
    Palette {
        name: Arc::from("distinct"),
        scheme,
        window_bg: hex(0xf0e0d0),
        view_bg: hex(0xfaf5f0),
        surface_bg: hex(0xe8f0e8),
        header_bg: hex(0xd8d0f0),
        sidebar_bg: hex(0xe0f0f8),
        tooltip_bg: hex(0xf8f0c0),
        foreground: hex(0x201810),
        foreground_muted: hex(0x605850),
        border: hex(0xa09080),
        divider: hex(0xb0a8a0),
        accent: hex(0x8020c0),
        accent_fg: hex(0xfff8e0),
        selection_bg: hex(0x40a060),
        selection_fg: hex(0x002010),
        link: hex(0x1040a0),
        caret: hex(0xc04010),
        error: hex(0xc00020),
        warning: hex(0xc08000),
        success: hex(0x208020),
        info: hex(0x2080c0),
    }
}

/// `AccentFillColorSecondary` and `…Tertiary`: the accent's fill at 0.9 and
/// at 0.8 (Common_themeresources_any.xaml, `AccentFillColorSecondaryBrush`
/// and `AccentFillColorTertiaryBrush`).
const HOVERED_ACCENT: f32 = 0.9;
const PRESSED_ACCENT: f32 = 0.8;

/// The colours the tests expect of a scheme, written out rather than read
/// from the preset.
struct Expected {
    accent_fill: Color,
    accent_fill_disabled: Color,
    accent_text_secondary: Color,
    accent_text_disabled: Color,
    strong_stroke_disabled: Color,
    status_foreground: Color,
    selection_foreground: Color,
    focus_ring: Color,
    disabled_text: Color,
    link_disabled: Color,
    shadow: Color,
}

/// The expected colours of `scheme`.
fn expected(scheme: Scheme) -> Expected {
    let [
        accent_fill,
        accent_fill_disabled,
        accent_text_secondary,
        accent_text_disabled,
        strong_stroke_disabled,
        status_foreground,
        selection_foreground,
        focus_ring,
        disabled_text,
        link_disabled,
        shadow,
    ] = match scheme {
        Scheme::Light => [
            0x0067_c0ff,
            0x0000_0037,
            0xffff_ffb3,
            0xffff_ffff,
            0x0000_0037,
            0xffff_ffff,
            0xffff_ffff,
            0x0000_00e4,
            0x0000_005c,
            0x0000_005c,
            0x0000_0024,
        ],
        Scheme::Dark => [
            0x4cc2_ffff,
            0xffff_ff28,
            0x0000_0080,
            0xffff_ff87,
            0xffff_ff28,
            0x0000_00e4,
            0xffff_ffff,
            0xffff_ffff,
            0xffff_ff5d,
            0xffff_ff5d,
            0x0000_0045,
        ],
    }
    .map(srgb8);
    Expected {
        accent_fill,
        accent_fill_disabled,
        accent_text_secondary,
        accent_text_disabled,
        strong_stroke_disabled,
        status_foreground,
        selection_foreground,
        focus_ring,
        disabled_text,
        link_disabled,
        shadow,
    }
}

/// The colour of a solid paint.
fn solid(paint: &Paint) -> Option<Color> {
    match paint {
        Paint::Solid(color) => Some(*color),
        _ => None,
    }
}

/// The colour of a uniform stroke.
fn stroke_color(stroke: &Stroke) -> Option<Color> {
    match stroke {
        Stroke::Uniform { color, .. } => Some(*color),
        _ => None,
    }
}

/// Every colour the theme draws in the accent's fill of the resolved scheme
/// (WinUI's `AccentFillColorDefault`), each by its name.
fn accent_fills(theme: &ResolvedTheme) -> [(&'static str, Option<Color>); 10] {
    let checked = WidgetState::CHECKED;
    [
        (
            "primary button",
            solid(&theme.button.body(ButtonQuery::primary()).fill),
        ),
        (
            "checked button",
            solid(&theme.button.body(ButtonQuery::new(checked)).fill),
        ),
        (
            "checked check box",
            solid(&theme.checkbox.indicator(checked).fill),
        ),
        (
            "checked radio button",
            solid(&theme.radio.indicator(checked).fill),
        ),
        ("on switch", solid(&theme.switch.track(checked).fill)),
        (
            "checked toolbar button",
            solid(&theme.toolbar.button(checked).fill),
        ),
        (
            "slider's filled part",
            solid(&theme.slider.active_track(WidgetState::NONE).fill),
        ),
        (
            "progress",
            solid(&theme.progress_bar.fill(WidgetState::NONE).fill),
        ),
        ("spinner", Some(theme.spinner.color)),
        (
            "focused text field's line",
            match &theme.input.field(WidgetState::FOCUSED).stroke {
                Stroke::Complex(sides) => solid(&sides.bottom.paint),
                stroke => stroke_color(stroke),
            },
        ),
    ]
}

/// The link's colours at rest, hovered and pressed.
fn link_trio(theme: &ResolvedTheme) -> [Color; 3] {
    [WidgetState::NONE, WidgetState::HOVER, WidgetState::PRESSED]
        .map(|state| theme.link.label(state).color)
}

/// Every text and mark the theme draws on the accent's fill, each by its
/// name.
fn on_accent(theme: &ResolvedTheme) -> [(&'static str, Option<Color>); 5] {
    let checked = WidgetState::CHECKED;
    [
        (
            "primary button's label",
            Some(theme.button.label(ButtonQuery::primary()).color),
        ),
        (
            "checked button's label",
            Some(theme.button.label(ButtonQuery::new(checked)).color),
        ),
        ("check mark", Some(theme.checkbox.checkmark(checked).color)),
        ("radio button's dot", solid(&theme.radio.dot(checked).fill)),
        ("on switch's knob", solid(&theme.switch.thumb(checked).fill)),
    ]
}

/// An explicit accent is written as given: the accent, every use of the
/// accent's fill, the informational fill and the selection; the link and its
/// hovered and pressed colours, and every other role, keep the preset's.
#[test]
fn an_explicit_accent_is_written_as_given() {
    let accent = hex(PURPLE);
    for scheme in [Scheme::Light, Scheme::Dark] {
        let ctx = ThemeContext::default().with_scheme(scheme);
        let preset = Theme::preset(Preset::Windows11).resolve(&ctx);
        let theme = Theme::preset(Preset::Windows11)
            .with_accent(accent)
            .resolve(&ctx);
        for (name, got) in accent_fills(&theme) {
            assert_eq!(got, Some(accent), "{scheme:?} {name}");
        }
        assert_eq!(link_trio(&theme), link_trio(&preset), "{scheme:?}");
        let mut want = preset.colors.clone();
        want.accent.fill = accent;
        want.accent.foreground = srgb8(0xffff_ffff);
        want.info.fill = accent;
        want.info.origin = RoleOrigin::Custom;
        want.selection.background = accent;
        want.selection.unfocused_background = Some(accent);
        want.text_selection.background = accent;
        assert_eq!(theme.colors, want, "{scheme:?}");
    }
}

/// An explicit accent stands over the system's accent and its six shades:
/// none of the shades is drawn as the accent's fill, and the link's three
/// colours are the system's text shades.
#[test]
fn an_explicit_accent_stands_over_the_system_s_shades() {
    use crate::reader::WindowsAccentRamp;
    let accent = hex(PURPLE);
    let [light1, light2, light3] = [hex(0xa0c0e0), hex(0xb0d0f0), hex(0xc0e0ff)];
    let [dark1, dark2, dark3] = [hex(0x103050), hex(0x082840), hex(0x002030)];
    let shades = [light1, light2, light3, dark1, dark2, dark3];
    let system = SystemOverrides {
        accent: Some(hex(0x2060a0)),
        windows_accent_ramp: Some(WindowsAccentRamp {
            light: [Some(light1), Some(light2), Some(light3)],
            dark: [Some(dark1), Some(dark2), Some(dark3)],
        }),
        ..SystemOverrides::default()
    };
    for (scheme, link) in [
        (Scheme::Light, [dark2, dark3, dark1]),
        (Scheme::Dark, [light3, light3, light2]),
    ] {
        let theme = Theme::preset(Preset::Windows11)
            .with_system_overrides(system.clone())
            .with_accent(accent)
            .resolve(&ThemeContext::default().with_scheme(scheme));
        assert_eq!(theme.colors.accent.fill, accent, "{scheme:?}");
        assert_eq!(theme.colors.info.fill, accent, "{scheme:?}");
        assert_eq!(theme.colors.selection.background, accent, "{scheme:?}");
        for (name, got) in accent_fills(&theme) {
            assert_eq!(got, Some(accent), "{scheme:?} {name}");
            assert!(
                got.is_none_or(|got| !shades.contains(&got)),
                "{scheme:?} {name}"
            );
        }
        assert_eq!(theme.colors.link, link[0], "{scheme:?}");
        assert_eq!(link_trio(&theme), link, "{scheme:?}");
    }
}

/// The text on an explicit accent is the scheme's
/// `TextOnAccentFillColorPrimary` where it reads at 3:1 or better, else the
/// other scheme's (`accent-decision.md`, W4's four cases), and every text and
/// mark on the accent's fill is that role.
#[test]
fn the_text_on_an_explicit_accent_reads_on_it() {
    let white = [0xff, 0xff, 0xff, 0xff];
    let black = [0x00, 0x00, 0x00, 0xff];
    assert_eq!(LIGHT.accent_foreground.to_srgb8(), white);
    assert_eq!(DARK.accent_foreground.to_srgb8(), black);
    for (scheme, accent, want) in [
        (Scheme::Light, 0x0078d4, white),
        (Scheme::Light, 0xffb900, black),
        (Scheme::Dark, 0x7b2ff7, black),
        (Scheme::Dark, PURPLE, white),
    ] {
        let theme = Theme::preset(Preset::Windows11)
            .with_accent(hex(accent))
            .resolve(&ThemeContext::default().with_scheme(scheme));
        let role = theme.colors.accent.foreground;
        assert_eq!(role.to_srgb8(), want, "{scheme:?} {accent:06x}");
        for (name, got) in on_accent(&theme) {
            assert_eq!(got, Some(role), "{scheme:?} {accent:06x} {name}");
        }
    }
}

/// A palette states the roles its slots name (spec §7), its accent written
/// as given; the link's hovered and pressed colours are its link.
#[test]
fn a_palette_states_its_roles() {
    for scheme in [Scheme::Light, Scheme::Dark] {
        let p = distinct_palette(scheme);
        let theme = Theme::preset(Preset::Windows11)
            .with_palette(p.clone())
            .resolve(&ThemeContext::default().with_scheme(scheme));
        let colors = &theme.colors;
        for (name, surface, background) in [
            ("window", colors.window, p.window_bg),
            ("view", colors.view, p.view_bg),
            ("header", colors.header, p.header_bg),
            ("sidebar", colors.sidebar, p.sidebar_bg),
            ("card", colors.card, p.surface_bg),
            ("dialog", colors.dialog, p.surface_bg),
            ("popover", colors.popover, p.surface_bg),
            ("tooltip", colors.tooltip, p.tooltip_bg),
        ] {
            assert_eq!(surface.background, Some(background), "{scheme:?} {name}");
            assert_eq!(surface.foreground, Some(p.foreground), "{scheme:?} {name}");
        }
        assert_eq!(colors.window.foreground_muted, Some(p.foreground_muted));
        assert_eq!(colors.window.border, Some(p.border));
        assert_eq!(colors.window.divider, Some(p.divider));
        assert_eq!(colors.accent.fill, p.accent);
        assert_eq!(colors.accent.foreground, p.accent_fg);
        assert_eq!(
            colors.selection,
            SelectionColors::new(
                p.selection_bg,
                p.selection_fg,
                Some(p.selection_bg),
                Some(p.selection_fg)
            )
        );
        assert_eq!(
            colors.text_selection,
            SelectionColors::new(
                p.selection_bg,
                p.selection_fg,
                Some(srgb8(0x0000_0000)),
                Some(p.foreground)
            )
        );
        assert_eq!(colors.view.foreground_muted, Some(p.foreground_muted));
        assert_eq!(
            theme.input.helper_text(WidgetState::NONE).color,
            p.foreground_muted
        );
        // Windows' fainter text, which no slot of a palette names, would else show in its own colour
        // on the palette's ground.
        for (name, faint) in [
            (
                "placeholder",
                theme.combo_box.placeholder(WidgetState::PRESSED).color,
            ),
            ("tab", theme.tab.label(WidgetState::PRESSED).color),
            (
                "breadcrumb",
                theme.breadcrumb.item_label(WidgetState::PRESSED).color,
            ),
        ] {
            assert_eq!(faint, p.foreground_muted, "{scheme:?} {name}");
        }
        let arrow = theme
            .combo_box
            .chevron(WidgetState::FOCUS_VISIBLE | WidgetState::PRESSED);
        assert_eq!(arrow.color, p.foreground_muted, "{scheme:?}");
        assert_eq!(colors.link, p.link);
        assert_eq!(colors.caret, p.caret);
        let c = expected(scheme);
        for (status, fill) in [
            (colors.error, p.error),
            (colors.warning, p.warning),
            (colors.success, p.success),
            (colors.info, p.info),
        ] {
            assert_eq!(status.fill, fill, "{scheme:?}");
            assert_eq!(
                status.foreground,
                p.text_on(fill, c.status_foreground),
                "{scheme:?}"
            );
            assert_eq!(status.origin, RoleOrigin::Custom, "{scheme:?}");
        }
        assert_eq!(colors.focus_ring, c.focus_ring);
        assert_eq!(colors.disabled_text, c.disabled_text);
        assert_eq!(colors.shadow, c.shadow);
        for (name, got) in accent_fills(&theme) {
            assert_eq!(got, Some(p.accent), "{scheme:?} {name}");
        }
        for (name, got) in on_accent(&theme) {
            assert_eq!(got, Some(p.accent_fg), "{scheme:?} {name}");
        }
        assert_eq!(link_trio(&theme), [p.link; 3], "{scheme:?}");
        assert_eq!(
            theme.link.label(WidgetState::DISABLED).color,
            c.link_disabled
        );
    }
}

/// The widgets the preset draws in a colour a slot replaces take the slot's
/// colour, and the text on a pressed accent fill and the neutral fills and
/// strokes are the palette's at WinUI's alphas. No grey of WinUI stays
/// a ground under the palette's text, whose contrast its author did not
/// choose: the menu and the selected tab stand on `surface_bg`, and a layer
/// is `foreground` where WinUI's takes the ground towards the scheme's text,
/// `surface_bg` where it takes it the other way. The disabled accent's fill,
/// the disabled texts and the focus ring keep the preset's.
#[test]
fn a_palette_recolours_what_it_states_and_nothing_else() {
    for scheme in [Scheme::Light, Scheme::Dark] {
        let p = distinct_palette(scheme);
        let ctx = ThemeContext::default().with_scheme(scheme);
        let preset = Theme::preset(Preset::Windows11).resolve(&ctx);
        let theme = Theme::preset(Preset::Windows11)
            .with_palette(p.clone())
            .resolve(&ctx);
        let normal = WindowState::default();
        let none = WidgetState::NONE;
        for (name, got, want) in [
            (
                "window frame",
                solid(&theme.window.frame(normal).fill),
                p.window_bg,
            ),
            (
                "title bar",
                solid(&theme.window.title_bar(normal).fill),
                p.window_bg,
            ),
            (
                "list's header",
                solid(&theme.list.header(ListQuery::new(none)).fill),
                p.window_bg,
            ),
            (
                "sidebar",
                solid(&theme.sidebar.container(none).fill),
                p.sidebar_bg,
            ),
            (
                "card",
                solid(&theme.card.container(none).fill),
                p.surface_bg,
            ),
            ("popover", solid(&theme.popover.panel.fill), p.surface_bg),
            ("dialog", solid(&theme.dialog.panel.fill), p.surface_bg),
            ("menu", solid(&theme.menu.panel(none).fill), p.surface_bg),
            (
                "selected tab",
                solid(&theme.tab.tab(WidgetState::SELECTED).fill),
                p.surface_bg,
            ),
            ("tooltip", solid(&theme.tooltip.panel.fill), p.tooltip_bg),
            (
                "card's outline",
                stroke_color(&theme.card.container(none).stroke),
                p.border,
            ),
            (
                "button's outline",
                stroke_color(&theme.button.body(ButtonQuery::new(none)).stroke),
                p.border,
            ),
            ("separator", Some(theme.separator.color), p.divider),
            ("list's grid", Some(theme.list.grid_color), p.border),
        ] {
            assert_eq!(got, Some(want), "{scheme:?} {name}");
        }
        assert_eq!(theme.typography.body.color, p.foreground);
        assert_eq!(theme.tooltip.text.color, p.foreground);
        assert_eq!(theme.popover.text.color, p.foreground);
        assert_eq!(
            theme.button.label(ButtonQuery::new(none)).color,
            p.foreground
        );
        assert_eq!(theme.input.placeholder(none).color, p.foreground_muted);
        let pressed = |t: &ResolvedTheme| {
            [
                t.button
                    .label(ButtonQuery::primary().state(WidgetState::PRESSED))
                    .color,
                t.button
                    .label(ButtonQuery::new(
                        WidgetState::PRESSED | WidgetState::CHECKED,
                    ))
                    .color,
            ]
        };
        let [primary, checked] = pressed(&preset).map(|text| text.a);
        assert_eq!(
            pressed(&theme),
            [
                p.accent_fg.mul_alpha(primary),
                p.accent_fg.mul_alpha(checked),
            ],
            "{scheme:?}"
        );
        // `TextFillColor`'s side in both schemes, the other one in both, and the two that change
        // sides: the control fills are white, the alternate ones black, in light and in dark.
        let text_side = |t: &ResolvedTheme| {
            [
                solid(&t.list.highlight(ListQuery::new(WidgetState::HOVER)).fill),
                solid(&t.toolbar.button(WidgetState::HOVER).fill),
                solid(&t.toolbar.button(WidgetState::PRESSED).fill),
                solid(&t.tab.tab(WidgetState::HOVER).fill),
                solid(&t.checkbox.indicator(WidgetState::HOVER).fill),
                solid(&t.checkbox.indicator(WidgetState::PRESSED).fill),
                stroke_color(&t.checkbox.indicator(none).stroke),
                solid(&t.slider.track(none).fill),
            ]
        };
        let other_side = |t: &ResolvedTheme| {
            [
                solid(&t.tab.tab(WidgetState::PRESSED).fill),
                solid(&t.slider.thumb(none).fill),
            ]
        };
        let white = |t: &ResolvedTheme| {
            [
                solid(&t.button.body(ButtonQuery::new(none)).fill),
                solid(&t.button.body(ButtonQuery::new(WidgetState::HOVER)).fill),
                solid(&t.button.body(ButtonQuery::new(WidgetState::PRESSED)).fill),
                solid(&t.button.body(ButtonQuery::new(WidgetState::DISABLED)).fill),
                solid(&t.input.field(none).fill),
                solid(&t.combo_box.field(none).fill),
                solid(&t.segmented_control.segment(WidgetState::SELECTED).fill),
                solid(&t.message.container(StatusKind::Information).fill),
            ]
        };
        let black = |t: &ResolvedTheme| {
            [
                solid(&t.checkbox.indicator(none).fill),
                solid(&t.radio.indicator(none).fill),
                solid(&t.switch.track(none).fill),
                solid(&t.segmented_control.track(none).fill),
            ]
        };
        let (white_slot, black_slot) = match scheme {
            Scheme::Light => (p.surface_bg, p.foreground),
            Scheme::Dark => (p.foreground, p.surface_bg),
        };
        let laid = |slot: Color| move |layer: Color| slot.mul_alpha(layer.a);
        for (got, want) in text_side(&theme)
            .into_iter()
            .zip(text_side(&preset).map(|layer| layer.map(laid(p.foreground))))
            .chain(
                other_side(&theme)
                    .into_iter()
                    .zip(other_side(&preset).map(|layer| layer.map(laid(p.surface_bg)))),
            )
            .chain(
                white(&theme)
                    .into_iter()
                    .zip(white(&preset).map(|layer| layer.map(laid(white_slot)))),
            )
            .chain(
                black(&theme)
                    .into_iter()
                    .zip(black(&preset).map(|layer| layer.map(laid(black_slot)))),
            )
        {
            assert!(want.is_some(), "{scheme:?}");
            assert_eq!(got, want, "{scheme:?}");
        }
        let unchanged = |t: &ResolvedTheme| {
            [
                solid(
                    &t.switch
                        .track(WidgetState::DISABLED | WidgetState::CHECKED)
                        .fill,
                ),
                solid(&t.slider.active_track(WidgetState::DISABLED).fill),
                Some(
                    t.button
                        .label(ButtonQuery::new(WidgetState::DISABLED))
                        .color,
                ),
                Some(t.colors.focus_ring),
                Some(t.colors.disabled_text),
            ]
        };
        assert_eq!(unchanged(&theme), unchanged(&preset), "{scheme:?}");
        assert_eq!(
            solid(
                &theme
                    .switch
                    .track(WidgetState::HOVER | WidgetState::CHECKED)
                    .fill
            ),
            Some(p.accent.mul_alpha(HOVERED_ACCENT)),
            "{scheme:?}"
        );
    }
}

/// An explicit accent over a palette replaces the palette's accent, its
/// text, its informational colour and its selection, whose text is then the
/// preset's; every other slot of the palette stands, its link with it.
#[test]
fn an_explicit_accent_replaces_the_palette_s_accent_slots() {
    let accent = hex(PURPLE);
    for scheme in [Scheme::Light, Scheme::Dark] {
        let p = distinct_palette(scheme);
        let ctx = ThemeContext::default().with_scheme(scheme);
        let theme = Theme::preset(Preset::Windows11)
            .with_palette(p.clone())
            .with_accent(accent)
            .resolve(&ctx);
        let palette_only = Theme::preset(Preset::Windows11)
            .with_palette(p.clone())
            .resolve(&ctx);
        let c = expected(scheme);
        let colors = &theme.colors;
        assert_eq!(colors.accent.fill, accent);
        assert_eq!(colors.accent.foreground, srgb8(0xffff_ffff));
        assert_eq!(
            colors.selection,
            SelectionColors::new(
                accent,
                c.selection_foreground,
                Some(accent),
                Some(c.selection_foreground)
            )
        );
        assert_eq!(colors.info.fill, accent);
        assert_eq!(colors.info.origin, RoleOrigin::Custom);
        for (name, got) in accent_fills(&theme) {
            assert_eq!(got, Some(accent), "{scheme:?} {name}");
        }
        let pressed = ButtonQuery::primary().state(WidgetState::PRESSED);
        assert_eq!(
            theme.button.label(pressed).color,
            c.accent_text_secondary,
            "{scheme:?}"
        );
        assert_eq!(colors.window, palette_only.colors.window);
        assert_eq!(colors.card, palette_only.colors.card);
        assert_eq!(colors.tooltip, palette_only.colors.tooltip);
        assert_eq!(colors.error, palette_only.colors.error);
        assert_eq!(colors.caret, p.caret);
        assert_eq!(link_trio(&theme), [p.link; 3], "{scheme:?}");
    }
}

/// An application with shades of its own states them as the system's accent
/// and ramp and gives no explicit accent: the accent's fill is the scheme's
/// shade and the link's colours the text shades (spec §8, "The Windows
/// part").
#[test]
fn an_application_s_own_shades_run_the_system_s_rule() {
    use crate::reader::WindowsAccentRamp;
    let accent = hex(PURPLE);
    let [light1, light2, light3] = [hex(0x8a5cc0), hex(0xa880d8), hex(0xc8a8f0)];
    let [dark1, dark2, dark3] = [hex(0x4a2078), hex(0x3a1860), hex(0x2a1048)];
    let system = SystemOverrides {
        accent: Some(accent),
        windows_accent_ramp: Some(WindowsAccentRamp {
            light: [Some(light1), Some(light2), Some(light3)],
            dark: [Some(dark1), Some(dark2), Some(dark3)],
        }),
        ..SystemOverrides::default()
    };
    for (scheme, fill, info, link) in [
        (Scheme::Light, dark1, accent, [dark2, dark3, dark1]),
        (Scheme::Dark, light2, light2, [light3, light3, light2]),
    ] {
        let theme = Theme::preset(Preset::Windows11)
            .with_system_overrides(system.clone())
            .resolve(&ThemeContext::default().with_scheme(scheme));
        assert_eq!(theme.colors.accent.fill, accent, "{scheme:?}");
        assert_eq!(theme.colors.info.fill, info, "{scheme:?}");
        for (name, got) in accent_fills(&theme) {
            assert_eq!(got, Some(fill), "{scheme:?} {name}");
        }
        assert_eq!(link_trio(&theme), link, "{scheme:?}");
    }
}

// ---------------------------------------------------------------------------
// The system's settings
// ---------------------------------------------------------------------------

/// Each of the pointer's, the tooltip's, the submenu's and the caret's times,
/// the drag and double-click distances and whether the scroll bars lie over the
/// content is the system's where it states one; a submenu closes after the time
/// it opens after. Without the system's the double click's distance is half of
/// SM_CXDOUBLECLK 4 (windows.md E131).
#[test]
fn the_system_s_times_and_scroll_bars_reach_the_theme() {
    let system = SystemOverrides {
        tooltip_show_ms: Some(600),
        tooltip_reshow_delay_ms: Some(300),
        double_click_ms: Some(450),
        double_click_distance_px: Some(3.0),
        drag_threshold_px: Some(7.0),
        menu_hover_open_ms: Some(250),
        overlay_scrollbars: Some(false),
        caret_blink_on_ms: Some(1200),
        caret_blink_off_ms: Some(1200),
        caret_blink_timeout_ms: Some(4800),
        ..SystemOverrides::default()
    };
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let preset = Theme::preset(Preset::Windows11).resolve(&ctx);
        let theme = Theme::preset(Preset::Windows11)
            .with_system_overrides(system.clone())
            .resolve(&ctx);
        let mut timings = preset.timings;
        assert_eq!(timings.double_click_distance_px, Some(2.0));
        timings.tooltip_show_ms = Some(600);
        timings.tooltip_reshow_delay_ms = Some(300);
        timings.double_click_ms = Some(450);
        timings.double_click_distance_px = Some(3.0);
        timings.drag_threshold_px = Some(7.0);
        timings.menu_hover_open_ms = Some(250);
        timings.menu_hover_close_ms = Some(250);
        assert_eq!(theme.timings, timings);
        let mut caret = preset.caret;
        caret.blink_on_ms = Some(1200);
        caret.blink_off_ms = Some(1200);
        caret.blink_timeout_ms = Some(4800);
        assert_eq!(theme.caret, caret);
        assert!(preset.scrollbar.overlay_mode);
        assert!(!theme.scrollbar.overlay_mode);
    }
}

/// A caret that never hides, which is how the system states one that does not
/// blink, has no time-out; where the system states no caret time the preset's
/// stand.
#[test]
fn a_caret_that_does_not_blink_has_no_time_out() {
    let caret = |caret_blink_off_ms| {
        let theme = Theme::preset(Preset::Windows11)
            .with_system_overrides(SystemOverrides {
                caret_blink_off_ms,
                ..SystemOverrides::default()
            })
            .resolve(&ThemeContext::light());
        (theme.caret.blink_off_ms, theme.caret.blink_timeout_ms)
    };
    assert_eq!(caret(Some(0)), (Some(0), None));
    assert_eq!(
        caret(None),
        (Some(CARET_BLINK_OFF_MS), Some(CARET_BLINK_TIMEOUT_MS))
    );
}

/// The accent on title bars is an active window's alone, and a palette
/// stands over it (windows.md V13, W-86, W-97).
#[test]
fn the_system_s_title_bar_is_an_active_window_s() {
    use crate::reader::{OsColors, OsSurfaceOverrides};
    let (accent, white) = (hex(PURPLE), hex(0xffffff));
    let colors = OsColors {
        surfaces: Some(OsSurfaceOverrides {
            title_bar: Some(SurfaceColors {
                background: Some(accent),
                foreground: Some(white),
                ..SurfaceColors::default()
            }),
            ..OsSurfaceOverrides::default()
        }),
        ..OsColors::default()
    };
    let system = SystemOverrides {
        color_schemes: [Scheme::Light, Scheme::Dark]
            .map(|scheme| ((scheme, Contrast::Normal), colors.clone()))
            .into(),
        ..SystemOverrides::default()
    };
    let state = WindowState::default();
    for scheme in [Scheme::Light, Scheme::Dark] {
        let ctx = ThemeContext::default().with_scheme(scheme);
        let preset = Theme::preset(Preset::Windows11);
        let theme = preset.clone().with_system_overrides(system.clone());
        let active = theme.resolve(&ctx).window;
        assert_eq!(active.title_bar(state).fill, Paint::Solid(accent));
        assert_eq!(active.title(state).color, white);
        let inactive = ctx.clone().with_window_active(false);
        assert_eq!(
            theme.resolve(&inactive).window,
            preset.resolve(&inactive).window
        );
        let palette = distinct_palette(scheme);
        assert_eq!(
            theme.with_palette(palette.clone()).resolve(&ctx).window,
            preset.with_palette(palette).resolve(&ctx).window
        );
    }
}

/// A transition's duration and wait, and whether it runs on WinUI's easing (`true`) or linearly.
fn change(transition: Option<Transition>) -> Option<(u32, u32, bool)> {
    transition.map(|t| {
        (
            t.duration_ms,
            t.delay_ms,
            t.timing == Timing::CubicBezier(0.0, 0.0, 0.0, 1.0),
        )
    })
}

/// The fill of a push button, a tool button and a segment goes to the next state's in 83 ms,
/// their line and text at once (windows.md E132): a fade per state, of the fill alone, and no
/// transition of the whole part. A release that checks the button starts at the pressed fill, and
/// under no motion nothing fades.
#[test]
fn winui_fades_the_fill_alone() -> TestResult {
    let parts = |theme: &ResolvedTheme| {
        [
            (
                theme.button.body(ButtonQuery::new(REST)),
                WidgetState::CHECKED,
            ),
            (theme.toolbar.button(REST), WidgetState::CHECKED),
            (theme.segmented_control.segment(REST), WidgetState::SELECTED),
        ]
    };
    for theme in both_schemes() {
        for (part, chosen) in parts(&theme) {
            assert_eq!(part.transition, None, "{chosen:?}");
            let fades = part.stated_fades().ok_or("no fades")?;
            assert_eq!(
                fades.iter().map(|fade| fade.flags).collect::<Vec<_>>(),
                [HOVER, PRESSED, chosen, DISABLED]
            );
            for fade in fades {
                assert_eq!(fade.properties, PartStated::FILL);
                assert_eq!(fade.drawn, FadeDrawn::Both);
                assert_eq!(change(Some(fade.transition)), Some((83, 0, false)));
            }
            let released = [None, Some(1.0), Some(0.0), None];
            let states = fade_states(fades, HOVER | chosen, PartStated::FILL, &released)
                .ok_or("one property")?;
            let whole = states.iter().filter(|(_, weight)| *weight == 1.0);
            assert_eq!(
                whole.map(|(state, _)| *state).collect::<Vec<_>>(),
                [HOVER | PRESSED]
            );
        }
    }
    for motion in [MotionPreference::None, MotionPreference::Reduced] {
        let still = ThemeContext::light().with_motion(motion);
        for (part, _) in parts(&Theme::preset(Preset::Windows11).resolve(&still)) {
            let fades = part.stated_fades().ok_or("no fades")?;
            assert!(fades.iter().all(|fade| !fade.runs(true, 0.0)));
        }
    }
    Ok(())
}

/// What fades and what changes at once (windows.md E132): the switch's track in 83 ms, a field's,
/// a row's and a box's look in one frame. Unstated, a toolkit's own fade, or its jump, would stay.
#[test]
fn a_switch_fades_and_a_row_changes_at_once() {
    for theme in both_schemes() {
        let track = theme.switch.track(REST);
        assert_eq!(change(track.transition), Some((83, 0, false)));
        for (name, part) in [
            ("check box", theme.checkbox.indicator(REST)),
            ("radio button", theme.radio.indicator(REST)),
            ("list", theme.list.highlight(ListQuery::new(HOVER))),
            ("menu", theme.menu.item(HOVER)),
            ("menu panel", theme.menu.panel(REST)),
            ("menu bar", theme.menu_bar.item(HOVER)),
            ("tab", theme.tab.tab(HOVER)),
            ("sidebar", theme.sidebar.item(HOVER)),
            ("combo box", theme.combo_box.field(HOVER)),
            ("open list", theme.combo_box.list(REST)),
            ("combo box row", theme.combo_box.item(HOVER)),
            ("text field", theme.input.field(HOVER)),
            ("text area", theme.text_area.field(HOVER)),
            ("slider's handle", theme.slider.thumb(REST)),
        ] {
            assert_eq!(change(part.transition), Some((0, 0, false)), "{name}");
        }
        let tokens = &theme.motion_tokens;
        assert_eq!(change(tokens.fast), Some((167, 0, true)));
        assert_eq!(change(tokens.standard), Some((250, 0, true)));
    }
}

/// The dots and the knob grow on the easing, each state in its own time, and the scroll bar waits
/// 400 ms before it widens and 500 ms before it narrows (windows.md E132; windows-rows.md W-55).
/// Without the waits it would widen under a pointer that only passes.
#[test]
fn dots_grow_and_the_scroll_bar_waits() {
    for theme in both_schemes() {
        let dot = |state| change(theme.radio.dot(state).transition);
        assert_eq!(
            [REST, HOVER, PRESSED, DISABLED].map(dot),
            [(0, false), (250, true), (250, true), (167, true)].map(|(ms, e)| Some((ms, 0, e)))
        );
        let dot = |state| change(theme.slider.thumb_dot(state).transition);
        assert_eq!(
            [REST, HOVER, PRESSED, DISABLED].map(dot),
            [167, 250, 250, 167].map(|ms| Some((ms, 0, true)))
        );
        let knob = |state| change(theme.switch.thumb(state).transition);
        assert_eq!(
            [REST, HOVER, DISABLED].map(knob),
            [83, 83, 250].map(|ms| Some((ms, 0, true)))
        );
        let bar = &theme.scrollbar;
        let on = WidgetState::HOVER_WITHIN;
        assert_eq!(change(bar.track(on).transition), Some((83, 400, false)));
        assert_eq!(change(bar.track(REST).transition), Some((83, 500, false)));
        assert_eq!(change(bar.thumb(on).transition), Some((167, 400, true)));
        assert_eq!(change(bar.thumb(REST).transition), Some((167, 500, true)));
    }
}

/// The scroll bar's indicator and its thumb stand 3 from the groove's outer edge (W-55), the
/// groove's ends are round at twice the thumb's corners (ScrollBar_themeresources.xaml at
/// microsoft-ui-xaml 2.7.2): with no margin the indicator of 2 stood in the middle of the 12, and
/// the groove had each toolkit's own ends. The groove stands 1 in from its view's edge and ends 1
/// before its view's ends, so that two bars leave a corner of 14 by 14 (W-158), and keeps 12 at each
/// end, and 3 at each end of the handle are not drawn, at rest too (W-133): without the 1 the bar
/// lay against the view's edge, without the 12 the handle ran under the arrows' places, and without
/// the 3 all the 30 of the shortest were drawn.
#[test]
fn the_scroll_bar_s_parts_stand_and_end_as_winui_s() {
    let along_upright = PartStated::MARGIN_TOP
        | PartStated::MARGIN_BOTTOM
        | PartStated::PADDING_TOP
        | PartStated::PADDING_BOTTOM;
    let along_flat = PartStated::MARGIN_LEFT
        | PartStated::MARGIN_RIGHT
        | PartStated::PADDING_LEFT
        | PartStated::PADDING_RIGHT;
    for (direction, edge, [at_edge, inner]) in [
        (
            Direction::Ltr,
            Edges::new(3.0, 3.0, 3.0, 0.0),
            [PartStated::MARGIN_RIGHT, PartStated::MARGIN_LEFT],
        ),
        (
            Direction::Rtl,
            Edges::new(3.0, 0.0, 3.0, 3.0),
            [PartStated::MARGIN_LEFT, PartStated::MARGIN_RIGHT],
        ),
    ] {
        let theme = Theme::preset(Preset::Windows11)
            .resolve(&ThemeContext::light().with_direction(direction));
        let bar = &theme.scrollbar;
        // the handle's box, the undrawn 3 at each end counted in
        assert_eq!(bar.min_thumb_length, 30.0);
        for state in [REST, WidgetState::HOVER_WITHIN] {
            let at =
                |orientation| -> StyleQuery { StyleQuery::new(state).orientation(orientation) };
            let upright = bar.thumb(at(Orientation::Vertical));
            assert_eq!(upright.margin, edge, "{direction:?} {state:?}");
            let flat = bar.thumb(at(Orientation::Horizontal));
            assert_eq!(flat.margin, Edges::new(0.0, 3.0, 3.0, 3.0), "{state:?}");
            let beside = match direction {
                Direction::Ltr => Edges::new(1.0, 1.0, 1.0, 0.0),
                Direction::Rtl => Edges::new(1.0, 0.0, 1.0, 1.0),
            };
            for (orientation, [stated, unstated], room, arrows) in [
                (
                    Orientation::Vertical,
                    [along_upright | at_edge, inner],
                    beside,
                    Edges::symmetric(12.0, 0.0),
                ),
                (
                    Orientation::Horizontal,
                    [
                        along_flat | PartStated::MARGIN_BOTTOM,
                        PartStated::MARGIN_TOP,
                    ],
                    Edges::new(0.0, 1.0, 1.0, 1.0),
                    Edges::symmetric(0.0, 12.0),
                ),
            ] {
                let track = bar.track(at(orientation));
                assert!(track.stated.contains(PartStated::CORNERS), "{state:?}");
                assert_eq!(track.corners, Corners::uniform(6.0), "{state:?}");
                assert!(track.stated.contains(stated), "{orientation:?} {state:?}");
                assert!(
                    !track.stated.contains(unstated),
                    "{orientation:?} {state:?}"
                );
                assert_eq!(track.margin, room, "{orientation:?} {state:?}");
                assert_eq!(track.padding, arrows, "{orientation:?} {state:?}");
            }
            // what the upright bar takes across its view, and the flat one's own room at its end
            let [upright, flat] =
                [Orientation::Vertical, Orientation::Horizontal].map(|way| bar.track(at(way)));
            let across = upright.min_size[0].map(|groove| {
                groove + upright.margin.left + upright.margin.right + flat.margin.right
            });
            assert_eq!(across, Some(14.0), "{direction:?} {state:?}");
        }
    }
}

/// What a part does not draw is stated as none (windows.md E133 to E141; windows-rows.md W-53, W-134):
/// left unstated, a toolkit would draw its own fill, line, shadow or ring there.
#[test]
fn a_part_that_draws_nothing_says_so() {
    for theme in both_schemes() {
        let nothing = |name: &str, part: &PartStyle, which: PartStated| {
            assert!(part.stated.contains(which), "{name}: {which:?}");
            if which == PartStated::FILL {
                assert_eq!(part.fill, Paint::None, "{name}");
            } else if which == PartStated::STROKE {
                assert_eq!(part.stroke, Stroke::None, "{name}");
            } else if which == PartStated::SHADOWS {
                assert_eq!(part.shadows, None, "{name}");
            } else {
                assert_eq!(part.focus, None, "{name}");
            }
        };
        let (segment, tool) = (
            theme.segmented_control.segment(REST),
            theme.toolbar.button(REST),
        );
        let (crumb, crumbs) = (
            theme.breadcrumb.item(REST),
            theme.breadcrumb.container(REST),
        );
        let row = theme.combo_box.item(REST);
        for (name, part) in [
            ("segment", &segment),
            (
                "between two segments",
                &theme.segmented_control.separator(REST),
            ),
            ("tool button", &tool),
            ("breadcrumb", &crumb),
            ("breadcrumb's bar", &crumbs),
            ("combo box row", &row),
        ] {
            nothing(name, part, PartStated::FILL);
            nothing(name, part, PartStated::STROKE);
        }
        nothing(
            "expander",
            &theme.expander.container(REST),
            PartStated::FILL,
        );
        for (name, part) in [
            ("menu item", theme.menu.item(REST)),
            ("menu bar", theme.menu_bar.bar(REST)),
            ("menu bar item", theme.menu_bar.item(REST)),
            ("list row", theme.list.highlight(ListQuery::new(REST))),
            ("sidebar item", theme.sidebar.item(REST)),
            ("groove", theme.slider.track(REST)),
            ("filled groove", theme.slider.active_track(REST)),
            ("scroll bar", theme.scrollbar.track(REST)),
            ("scroll bar's handle", theme.scrollbar.thumb(REST)),
            ("progress bar", theme.progress_bar.fill(REST)),
            ("badge", theme.badge.container(StatusKind::Information)),
            ("tab's close button", theme.tab.close_button(REST)),
            (
                "tab's close button hovered",
                theme.tab.close_button(WidgetState::HOVER),
            ),
        ] {
            nothing(name, &part, PartStated::STROKE);
        }
        for (name, part) in [
            ("segment", segment),
            ("combo box row", row),
            ("breadcrumb's bar", crumbs),
            ("knob", theme.switch.thumb(REST)),
            ("slider's handle", theme.slider.thumb(REST)),
            ("scroll bar's handle", theme.scrollbar.thumb(REST)),
            ("tab's close button", theme.tab.close_button(REST)),
        ] {
            nothing(name, &part, PartStated::SHADOWS);
        }
        for (name, part) in [
            (
                "tab's close button",
                theme
                    .tab
                    .close_button(WidgetState::FOCUSED | WidgetState::FOCUS_VISIBLE),
            ),
            ("check box", theme.checkbox.indicator(REST)),
            ("radio button", theme.radio.indicator(REST)),
            ("slider's handle", theme.slider.thumb(REST)),
            ("list", theme.list.container(ListQuery::new(REST))),
            ("sidebar", theme.sidebar.container(REST)),
            ("card", theme.card.container(REST)),
        ] {
            nothing(name, &part, PartStated::FOCUS);
        }
    }
}

/// Where a part states no ring, another part of the control has it: else the keyboard's focus
/// would show nowhere (windows.md E6, E134, E139).
#[test]
fn every_control_the_keys_reach_has_its_ring() {
    for theme in both_schemes() {
        for (name, part) in [
            ("check box", theme.checkbox.container(REST)),
            ("radio button", theme.radio.container(REST)),
            ("switch", theme.switch.container(REST)),
            ("slider", theme.slider.container(REST)),
            ("list", theme.list.row(ListQuery::new(REST))),
            ("sidebar", theme.sidebar.item(REST)),
            ("combo box", theme.combo_box.field(REST)),
        ] {
            assert!(part.focus.is_some(), "{name}");
        }
        // A part that states none of its own takes the theme's.
        for (name, part) in [
            ("button", theme.button.body(ButtonQuery::new(REST))),
            ("breadcrumb", theme.breadcrumb.item(REST)),
            ("segment", theme.segmented_control.segment(REST)),
            ("tab", theme.tab.tab(REST)),
            ("expander", theme.expander.header(REST)),
        ] {
            assert!(!part.stated.contains(PartStated::FOCUS), "{name}");
        }
    }
}

/// The switch's ring goes round its track and its content alike (windows.md E134): the box of both
/// states it, and the track states that it has none. On the track alone the ring left the On and
/// Off text outside.
#[test]
fn winuis_switch_rings_its_content() {
    for theme in both_schemes() {
        for state in [REST, WidgetState::FOCUS_VISIBLE, WidgetState::CHECKED] {
            let track = theme.switch.track(state);
            assert!(track.stated.contains(PartStated::FOCUS), "{state:?}");
            assert_eq!(track.focus, None, "{state:?}");
            let ring = theme.switch.container(state).focus;
            let ring = ring
                .as_deref()
                .map(|r| (r.offset, r.offset_sides, r.corners));
            let want = (6.0, Some(5.0), Some(Corners::uniform(8.0)));
            assert_eq!(ring, Some(want), "{state:?}");
        }
    }
}

/// The room and the corners of the parts (windows.md E133 to E140; windows-rows.md W-124): none
/// where WinUI has none, which a toolkit's own padding would else fill.
#[test]
fn rooms_and_corners_are_winui_s() {
    for theme in both_schemes() {
        for (name, part) in [
            ("button", theme.button.body(ButtonQuery::new(REST))),
            ("combo box", theme.combo_box.field(REST)),
            ("open list", theme.combo_box.list(REST)),
            ("segment", theme.segmented_control.segment(REST)),
            (
                "selected segment",
                theme.segmented_control.segment(SELECTED),
            ),
            ("tab", theme.tab.tab(REST)),
            ("hovered tab", theme.tab.tab(HOVER)),
        ] {
            assert!(part.stated.contains(PartStated::MARGIN_TOP), "{name}");
            assert_eq!(part.margin, Edges::ZERO, "{name}");
        }
        for (name, part, want) in [
            ("segments", theme.segmented_control.track(REST), Edges::ZERO),
            ("check box", theme.checkbox.container(REST), Edges::ZERO),
            ("box", theme.checkbox.indicator(REST), Edges::ZERO),
            ("radio button", theme.radio.container(REST), Edges::ZERO),
            ("circle", theme.radio.indicator(REST), Edges::ZERO),
            (
                "list",
                theme.list.container(ListQuery::new(REST)),
                Edges::ZERO,
            ),
            (
                "sidebar",
                theme.sidebar.container(REST),
                Edges::new(4.0, 0.0, 4.0, 0.0),
            ),
            (
                "sidebar item",
                theme.sidebar.item(REST),
                Edges::new(0.0, 22.0, 0.0, 12.0),
            ),
            (
                "tab strip",
                theme.tab.bar(REST),
                Edges::new(8.0, 0.0, 0.0, 8.0),
            ),
        ] {
            assert!(part.stated.contains(PartStated::PADDING_TOP), "{name}");
            assert_eq!(part.padding, want, "{name}");
        }
        for (name, part, radius) in [
            ("check box", theme.checkbox.container(REST), 4.0),
            ("radio button", theme.radio.container(REST), 4.0),
            ("filled groove", theme.slider.active_track(REST), 2.0),
            ("slider's handle", theme.slider.thumb(REST), 10.0),
            ("tab's close button", theme.tab.close_button(REST), 4.0),
        ] {
            assert_eq!(part.corners, Corners::uniform(radius), "{name}");
        }
        assert_eq!(theme.splitter.grip(REST).max_size, [Some(4.0), Some(24.0)]);
        assert_eq!(theme.combo_box.list(REST).max_size, [None, Some(504.0)]);
        assert_eq!(theme.dialog.close_button, Some(false));
        assert_eq!(theme.dialog.window_margin, Some(0.0));
    }
}

/// From right to left the room before the first tab and round a side bar's label changes its side.
#[test]
fn the_tab_strip_and_the_sidebar_begin_at_the_right_from_right_to_left() {
    let ctx = ThemeContext::light().with_direction(Direction::Rtl);
    let theme = Theme::preset(Preset::Windows11).resolve(&ctx);
    assert_eq!(theme.tab.bar(REST).padding, Edges::new(8.0, 8.0, 0.0, 0.0));
    assert_eq!(
        theme.sidebar.item(REST).padding,
        Edges::new(0.0, 12.0, 0.0, 22.0)
    );
}

/// A slider's tick marks and the line between tool buttons (windows.md E135, E140): without them a
/// toolkit would draw its own, in its own colour.
#[test]
fn tick_marks_and_the_tool_bar_s_line_have_winui_s_colours() {
    let [light, dark] = both_schemes();
    for (theme, tick, disabled, line) in [
        (light, 0x0000_0072, 0x0000_0051, 0x0000_000f),
        (dark, 0xffff_ff8b, 0xffff_ff3f, 0xffff_ff15),
    ] {
        let at = |state, orientation| {
            let query: StyleQuery = StyleQuery::new(state).orientation(orientation);
            theme.slider.tick(query)
        };
        let across = at(REST, Orientation::Horizontal);
        assert_eq!(solid(&across.fill), Some(srgb8(tick)));
        assert_eq!(across.min_size, [Some(1.0), None]);
        assert_eq!(across.margin, Edges::new(4.0, 0.0, 0.0, 0.0));
        let up = at(REST, Orientation::Vertical);
        assert_eq!(up.min_size, [None, Some(1.0)]);
        assert_eq!(up.margin, Edges::new(0.0, 0.0, 0.0, 4.0));
        let disabled_tick = at(DISABLED, Orientation::Horizontal);
        assert_eq!(solid(&disabled_tick.fill), Some(srgb8(disabled)));
        let separator = theme.toolbar.separator(REST);
        assert_eq!(solid(&separator.fill), Some(srgb8(line)));
        assert_eq!(separator.min_size, [Some(1.0), None]);
        assert_eq!(separator.corners, Corners::uniform(0.5));
        assert_eq!(separator.margin, Edges::new(8.0, 2.0, 8.0, 2.0));
    }
}

/// An icon has the colour of the text beside it in every state, at full strength (windows.md E138,
/// E139, E140); unstated, it would keep the colour it has at rest on a disabled item.
#[test]
fn an_icon_has_the_colour_of_its_text() {
    for theme in both_schemes() {
        for state in [REST, HOVER, PRESSED, DISABLED, WidgetState::OPEN] {
            let (icon, text) = (theme.menu.icon(state), theme.menu.item_label(state));
            assert_eq!(icon.color, text.color, "menu, {state:?}");
            assert_eq!((icon.opacity, icon.size), (1.0, 16.0));
        }
        for state in [
            REST,
            HOVER,
            PRESSED,
            DISABLED,
            SELECTED,
            SELECTED | HOVER,
            SELECTED | PRESSED,
        ] {
            let (icon, text) = (
                theme.sidebar.item_icon(state),
                theme.sidebar.item_label(state),
            );
            assert_eq!(icon.color, text.color, "sidebar, {state:?}");
        }
        for state in [
            REST,
            HOVER,
            PRESSED,
            DISABLED,
            CHECKED,
            CHECKED | HOVER,
            CHECKED | PRESSED,
            CHECKED | DISABLED,
        ] {
            let bar = &theme.toolbar;
            assert_eq!(
                bar.button_icon(state).color,
                bar.button_label(state).color,
                "tool bar, {state:?}"
            );
        }
    }
}

/// The InfoBar's icon is two glyphs of one colour each: a disc in the kind's colour and, on it, the
/// kind's symbol in TextFillColorInverse, both 16 (windows.md E140, windows-rows.md W-64); under high
/// contrast the highlight and its text (W-108). One picture in the kind's colour had no symbol. No
/// other preset lays a picture on a message's icon.
#[test]
fn an_info_bar_has_a_disc_and_a_symbol() {
    let kinds = STATUS_KINDS;
    let inverse = [srgb8(0xffff_ffff), srgb8(0x0000_00e4)];
    for (theme, inverse) in both_schemes().iter().zip(inverse) {
        let colors = &theme.colors;
        let fills = [
            colors.error.fill,
            colors.warning.fill,
            colors.success.fill,
            colors.info.fill,
        ];
        for (kind, fill) in kinds.into_iter().zip(fills) {
            let (icon, symbol) = (theme.message.icon(kind), theme.message.symbol(kind));
            assert_eq!((icon.color, symbol.color), (fill, inverse), "{kind:?}");
            for part in [icon, symbol] {
                assert_eq!(part.size, 16.0, "{kind:?}");
                assert_eq!(part.rendering_mode, IconRenderingMode::Monochrome);
            }
        }
    }
    let [button_text, highlight, highlight_text, gray] =
        [2, 3, 4, 5].map(|b| Color::from_srgb8(0, 0, b, 0xff));
    let high = Theme::preset(Preset::Windows11)
        .with_system_overrides(high_contrast_system(
            button_text,
            Some([highlight, highlight_text]),
            gray,
        ))
        .resolve(&ThemeContext::light().with_contrast(Contrast::High));
    for kind in kinds {
        assert_eq!(high.message.icon(kind).color, highlight, "{kind:?}");
        assert_eq!(high.message.symbol(kind).color, highlight_text, "{kind:?}");
    }
    for &preset in Preset::ALL {
        let symbol = Theme::preset(preset)
            .resolve_current()
            .message
            .symbol(StatusKind::Error);
        assert_eq!(
            symbol.stated.is_empty(),
            preset != Preset::Windows11,
            "{preset:?}"
        );
    }
}

/// A combo box with the keyboard's focus: a ring of 2 in FocusStrokeColorOuter, 2 off the field,
/// the field's fill in between, not the button's ring of 2 and 1 (windows.md E137); and the text
/// of a box with nothing chosen. Pressed with that focus, its texts and its arrow have the colours
/// of FocusedPressed, not of Pressed.
#[test]
fn a_combo_box_has_its_own_ring_and_placeholder() -> TestResult {
    let [light, dark] = both_schemes();
    let focused_pressed = WidgetState::FOCUS_VISIBLE | PRESSED;
    for (theme, outer, inner, text, pressed, disabled, label, arrow) in [
        (
            light,
            0x0000_00e4,
            0xffff_ffb3,
            0x0000_009e,
            0x0000_0072,
            0x0000_005c,
            0x0000_00e4,
            0x0000_00cc,
        ),
        (
            dark,
            0xffff_ffff,
            0xffff_ff0f,
            0xffff_ffc5,
            0xffff_ff87,
            0xffff_ff5d,
            0xffff_ffff,
            0xffff_ffcc,
        ),
    ] {
        let combo = &theme.combo_box;
        let field = combo.field(WidgetState::FOCUS_VISIBLE);
        let ring = field.focus.ok_or("the field has no ring")?;
        assert_eq!(ring.stroke, Stroke::uniform(2.0, srgb8(outer)));
        assert_eq!(ring.inner_stroke, Stroke::uniform(2.0, srgb8(inner)));
        assert_eq!(ring.offset, 2.0);
        assert_eq!(ring.trigger, Some(FocusTrigger::KeyboardOnly));
        for (state, want) in [
            (REST, text),
            (HOVER, text),
            (PRESSED, pressed),
            (focused_pressed, text),
            (DISABLED, disabled),
            (focused_pressed | DISABLED, disabled),
        ] {
            let placeholder = combo.placeholder(state);
            assert_eq!(placeholder.color, srgb8(want), "{state:?}");
            assert_eq!(
                placeholder.centre_baseline,
                theme.typography.body.centre_baseline
            );
        }
        assert_eq!(combo.label(focused_pressed).color, srgb8(label));
        assert_eq!(combo.chevron(focused_pressed).color, srgb8(arrow));
    }
    Ok(())
}

/// An editable combo box's arrow is the plain one's glyph in TextFillColorSecondary, hovered and
/// pressed, with the focus in its text or without, and has no colour of FocusedPressed; disabled it
/// is the plain one's (windows-rows.md W-128).
#[test]
fn an_editable_combo_box_s_arrow_keeps_its_colour_as_it_is_pressed() {
    let focus = WidgetState::FOCUSED | WidgetState::FOCUS_VISIBLE;
    let [light, dark] = both_schemes();
    for (theme, arrow, disabled) in [
        (light, 0x0000_009e, 0x0000_005c),
        (dark, 0xffff_ffc5, 0xffff_ff5d),
    ] {
        let combo = &theme.combo_box;
        for state in [
            REST,
            HOVER,
            PRESSED,
            HOVER | PRESSED,
            WidgetState::FOCUSED,
            WidgetState::FOCUSED | HOVER | PRESSED,
            focus,
            focus | HOVER,
            focus | PRESSED,
            focus | HOVER | PRESSED,
        ] {
            assert_eq!(combo.edit_chevron(state).color, srgb8(arrow), "{state:?}");
        }
        for state in [DISABLED, focus | PRESSED | DISABLED] {
            assert_eq!(
                combo.edit_chevron(state).color,
                srgb8(disabled),
                "{state:?}"
            );
        }
        assert_eq!(combo.edit_chevron(REST), combo.chevron(REST));
    }
}

/// The box behind an editable combo box's arrow (DropDownOverlay) is clear at rest and disabled,
/// SubtleFillColorSecondary hovered, SubtleFillColorTertiary pressed and, with the focus in the
/// text, ControlAltFillColorQuarternary; 30 wide, 4 from the field's edges, its corners 4, without
/// a line; a plain box has none (windows-rows.md W-129). Without the part neither state would fill
/// anything.
#[test]
fn an_editable_combo_box_has_a_box_behind_its_arrow() {
    const FOCUSED: WidgetState = WidgetState::FOCUSED;
    let [light, dark] = both_schemes();
    for (theme, [hovered, pressed, focused_pressed]) in [
        (light, [0x0000_0009, 0x0000_0006, 0x0000_0018]),
        (dark, [0xffff_ff0f, 0xffff_ff0a, 0xffff_ff12]),
    ] {
        let combo = &theme.combo_box;
        for (state, fill) in [
            (REST, None),
            (FOCUSED, None),
            (HOVER, Some(hovered)),
            (HOVER | FOCUSED, Some(hovered)),
            (HOVER | PRESSED, Some(pressed)),
            (HOVER | PRESSED | FOCUSED, Some(focused_pressed)),
            (DISABLED, None),
            (DISABLED | HOVER | PRESSED, None),
        ] {
            let area = combo.edit_arrow_button(state);
            assert_eq!(
                area.fill,
                fill.map_or(Paint::None, |fill| Paint::Solid(srgb8(fill))),
                "{state:?}"
            );
            assert_eq!(area.stroke, Stroke::None, "{state:?}");
            assert_eq!(area.corners, Corners::uniform(4.0), "{state:?}");
            assert_eq!(area.margin, Edges::all(4.0), "{state:?}");
            assert_eq!(area.min_size, [Some(30.0), None], "{state:?}");
            assert_eq!(area.max_size, [Some(30.0), None], "{state:?}");
            assert_eq!(combo.arrow_button(state), PartStyle::default(), "{state:?}");
        }
    }
}

/// The text below a field is SystemBaseMediumColor in every state, in the field's 14 px; the caret
/// is a bar; a field that has lost the focus shows no selection (windows.md E136).
#[test]
fn a_field_has_its_description_and_no_selection_without_the_focus() {
    let [light, dark] = both_schemes();
    for (theme, description, text) in [
        (light, 0x0000_0099, 0x0000_00e4),
        (dark, 0xffff_ff99, 0xffff_ffff),
    ] {
        for state in [REST, WidgetState::FOCUSED, DISABLED] {
            for (name, below) in [
                ("input", theme.input.helper_text(state)),
                ("text area", theme.text_area.helper_text(state)),
            ] {
                assert_eq!(below.color, srgb8(description), "{name}, {state:?}");
                assert_eq!(below.size_px, 14.0, "{name}, {state:?}");
            }
        }
        assert_eq!(theme.caret.shape, Some(CaretShape::Bar));
        let selection = &theme.colors.text_selection;
        assert_eq!(selection.unfocused_background, Some(srgb8(0x0000_0000)));
        assert_eq!(selection.unfocused_foreground, Some(srgb8(text)));
        assert_eq!(theme.colors.view.foreground, Some(srgb8(text)));
        assert_eq!(theme.layout.cursor_size_px, Some(32.0));
        assert_eq!(theme.typography.font_whole_pixels, Some(false));
    }
}

/// The title bar is 31 high at scale 1, without a line to the page, its title after the icon; a
/// maximized window's is 23 high, without a line too, its corners square (windows-rows.md W-105,
/// W-124, W-135; windows.md E99).
#[test]
fn the_title_bar_is_as_measured() {
    let maximized = WindowState {
        maximized: true,
        ..WindowState::default()
    };
    for theme in both_schemes() {
        let window = &theme.window;
        assert_eq!(window.title_bar_height(WindowState::default()), Some(31.0));
        let bar = window.title_bar(WindowState::default());
        assert!(bar.stated.contains(PartStated::STROKE));
        assert_eq!(bar.stroke, Stroke::None);
        assert_eq!(window.title_align, Some(TitleAlign::Start));
        assert_eq!(window.title_bar_height(maximized), Some(23.0));
        let bar = window.title_bar(maximized);
        assert!(
            bar.stated
                .contains(PartStated::CORNERS | PartStated::STROKE)
        );
        assert_eq!((bar.corners, bar.stroke), (Corners::NONE, Stroke::None));
        assert_eq!(bar.fill, window.title_bar(WindowState::default()).fill);
    }
}

/// Under a contrast theme the scroll bar's groove is outlined in the button text while the pointer
/// is on the bar, and not otherwise (windows-rows.md W-123).
#[test]
fn a_contrast_theme_s_groove_is_outlined_under_the_pointer() {
    for t in ContrastTheme::all() {
        let track = |state| t.resolve().scrollbar.track(state).stroke;
        assert_eq!(track(REST), Stroke::None);
        assert_eq!(
            track(WidgetState::HOVER_WITHIN),
            Stroke::uniform(1.0, t.button_text)
        );
    }
}
