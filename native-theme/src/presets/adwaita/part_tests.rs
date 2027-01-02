//! What GNOME's dumps say of the parts a toolkit would fill in by itself: where a text's line
//! stands, the parts that draw no line, no fill and no shadow, those with no room of their own,
//! the rings and the changes that take no time (gnome-rows.md GN-91, gnome.md E116 to E119).

use super::*;

use crate::preset::Theme;
use crate::query::{ButtonQuery, StatusQuery};
use crate::roles::StatusKind;
use crate::style::PartStated;
use crate::window::WindowState;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const NONE: WidgetState = WidgetState::NONE;

fn at(ctx: &ThemeContext) -> ResolvedTheme {
    Theme::preset(Preset::Adwaita).resolve(ctx)
}

fn both_schemes() -> [ResolvedTheme; 2] {
    [ThemeContext::light(), ThemeContext::dark()].map(|ctx| at(&ctx))
}

fn high_contrast() -> [ResolvedTheme; 2] {
    [ThemeContext::light(), ThemeContext::dark()].map(|ctx| at(&ctx.with_contrast(Contrast::High)))
}

/// `text`'s line stands `want` below the centre of its part, and a second line follows with
/// nothing between.
fn stands(what: &str, text: &TextStyle, want: f32) -> TestResult {
    let below = text
        .centre_baseline
        .ok_or_else(|| format!("{what}: no baseline"))?;
    assert!((below - want).abs() < 0.01, "{what}: {below}, not {want}");
    assert_eq!(text.line_gap, Some(0.0), "{what}");
    Ok(())
}

/// Every text stands where GTK draws it: 5.209 below the centre of its part at 11 pt, in the
/// other sizes as the font's ascent and the whole pixels of its box give it (GN-91.1, GN-91.3).
/// Without it each toolkit centres the line by its own rule.
#[test]
fn a_text_stands_where_gtk_draws_it() -> TestResult {
    let theme = at(&ThemeContext::light());
    let parts = theme.calendar.parts(NONE);
    for (what, text) in [
        ("body", &theme.typography.body),
        ("button", &theme.button.label(ButtonQuery::secondary())),
        ("check box", &theme.checkbox.label(NONE)),
        ("radio button", &theme.radio.label(NONE)),
        ("entry", &theme.input.text(NONE)),
        ("placeholder", &theme.input.placeholder(NONE)),
        ("text view", &theme.text_area.text(NONE)),
        ("tab", &theme.tab.label(NONE)),
        ("toggle", &theme.segmented_control.label(NONE)),
        ("side bar row", &theme.sidebar.item_label(NONE)),
        ("menu item", &theme.menu.item_label(NONE)),
        ("menu bar title", &theme.menu_bar.item_label(NONE)),
        ("list row", &theme.list.item_label(NONE)),
        ("drop-down", &theme.combo_box.label(NONE)),
        ("calendar day", &parts.day_label),
        ("tooltip", &theme.tooltip.text),
        ("popover", &theme.popover.text),
    ] {
        stands(what, text, 5.209)?;
    }
    stands("dialog title", &theme.dialog.title, 6.823)?;
    stands("progress", &theme.progress_bar.label(NONE), 4.341)?;
    let badge = StatusQuery::from(StatusKind::Information);
    stands("badge", &theme.badge.label(badge), 3.024)?;
    stands("column title", &theme.list.header_label(NONE), 3.707)?;
    Ok(())
}

/// At text scale 1.5 a line stands half a pixel higher in a part of an even height than in one
/// that grows with its text, as GTK puts a line's box on a whole pixel (GN-91.1, GN-91.3). A
/// baseline taken from the font alone would give one value.
#[test]
fn a_line_s_box_stands_on_a_whole_pixel() -> TestResult {
    let theme = at(&ThemeContext::light().with_text_scale(1.5));
    let button = theme.button.label(ButtonQuery::secondary());
    stands("button", &button, 7.812)?;
    stands("calendar title", &theme.calendar.title, 7.312)?;
    stands("entry", &theme.input.text(NONE), 7.312)?;
    stands("toggle", &theme.segmented_control.label(NONE), 7.312)?;
    stands("side bar row", &theme.sidebar.item_label(NONE), 7.312)?;
    stands("menu item", &theme.menu.item_label(NONE), 7.312)?;
    stands("column title", &theme.list.header_label(NONE), 6.562)?;
    Ok(())
}

/// A dialog's body has a line of 1.4 times its size, 20.533 at 11 pt, its text 5.102 below the
/// centre of its 21 (GN-91.1, GN-91.2), and a column's title one as high as the body's size
/// (GN-91.3). Without them a second line of the body began at the font's own 17.747.
#[test]
fn a_dialog_s_body_and_a_column_s_title_have_their_own_lines() -> TestResult {
    for (scale, line) in [(1.0, 20.533), (1.5, 30.8), (2.0, 41.067)] {
        let theme = at(&ThemeContext::light().with_text_scale(scale));
        let body = &theme.dialog.body;
        assert!((body.line_height - line).abs() < 0.01, "{scale}");
        let title = theme.list.header_label(NONE);
        assert_eq!(title.line_height, theme.typography.body.size_px);
    }
    stands("body", &at(&ThemeContext::light()).dialog.body, 5.102)
}

/// Another font than the preset's own has no baseline stated: its metrics are not known here, and
/// Adwaita Sans's would put its line wrong.
#[test]
fn another_font_has_no_baseline() {
    assert_eq!(centre_baseline("Cantarell", 14.0, None, 0.0), None);
    assert!(centre_baseline(FONT_FAMILY, 14.0, None, 0.0).is_some());
    assert!(centre_baseline(MONO_FAMILY, 14.0, None, 0.0).is_some());
}

/// The parts GNOME draws no line round say so, at rest (GN-91.3, .4, .6 to .8, .10, .11, .14,
/// .17, GN-92.17), under high contrast too but for those that have one there (gnome.md E29). A part
/// that said nothing got a toolkit's own line.
#[test]
fn the_parts_with_no_line_say_so() {
    let badge = StatusQuery::from(StatusKind::Information);
    for theme in both_schemes().into_iter().chain(high_contrast()) {
        for (what, part) in [
            ("badge", theme.badge.container(badge)),
            ("drop-down row", theme.combo_box.item(NONE)),
            ("column title", theme.list.header(NONE)),
            ("row fill", theme.list.highlight(NONE)),
            (
                "row fill, hovered",
                theme.list.highlight(WidgetState::HOVER),
            ),
            ("progress", theme.progress_bar.fill(NONE)),
            ("slider, filled", theme.slider.active_track(NONE)),
            ("divider", theme.segmented_control.separator(NONE)),
            ("calendar day", theme.calendar.parts(NONE).day),
        ] {
            assert!(part.stated.contains(PartStated::STROKE), "{what}");
            assert_eq!(part.stroke, Stroke::None, "{what}");
        }
    }
    for theme in both_schemes() {
        for (what, part) in [
            ("menu item", theme.menu.item(NONE)),
            ("menu bar title", theme.menu_bar.item(NONE)),
            ("slider", theme.slider.track(NONE)),
            ("scroll bar", theme.scrollbar.track(NONE)),
            ("scroll bar's handle", theme.scrollbar.thumb(NONE)),
            ("side bar row", theme.sidebar.item(NONE)),
            ("tool button", theme.toolbar.button(NONE)),
            ("toggle", theme.segmented_control.segment(NONE)),
            ("tab's close button", theme.tab.close_button(NONE)),
            (
                "tab's close button, hovered",
                theme.tab.close_button(WidgetState::HOVER),
            ),
        ] {
            assert!(part.stated.contains(PartStated::STROKE), "{what}");
            assert_eq!(part.stroke, Stroke::None, "{what}");
        }
    }
}

/// What draws no fill and no shadow at rest says so (GN-91.3, .9, .11, .14, .17): without it a
/// toolkit's own fill or shadow stood under the part.
#[test]
fn the_parts_with_no_fill_or_shadow_say_so() {
    for theme in both_schemes() {
        for (what, part) in [
            ("tool button", theme.toolbar.button(NONE)),
            ("toggle", theme.segmented_control.segment(NONE)),
            ("expander header", theme.expander.header(NONE)),
            ("calendar day", theme.calendar.parts(NONE).day),
            ("column's edge", theme.list.header_separator(NONE)),
        ] {
            assert!(part.stated.contains(PartStated::FILL), "{what}");
            assert_eq!(part.fill, Paint::None, "{what}");
        }
        for (what, part) in [
            ("button", theme.button.body(ButtonQuery::secondary())),
            ("toggle", theme.segmented_control.segment(NONE)),
            ("drop-down row", theme.combo_box.item(NONE)),
            ("frame", theme.group_box.container(NONE)),
            ("tab", theme.tab.tab(NONE)),
            ("tab's close button", theme.tab.close_button(NONE)),
        ] {
            assert!(part.stated.contains(PartStated::SHADOWS), "{what}");
            assert_eq!(part.shadows, None, "{what}");
        }
    }
}

/// The parts with no room of their own and the rooms the sheets show: a banner's 6, a column
/// title's 3 and 6, a side bar row's sides alone, a frame's 4 round a text (GN-91.3, .7 to .11,
/// .14, .18, .19; GN-92.13). A toolkit's own margin would push the parts apart.
#[test]
fn the_parts_have_gnome_s_rooms() {
    let margin = PartStated::MARGIN_TOP
        | PartStated::MARGIN_RIGHT
        | PartStated::MARGIN_BOTTOM
        | PartStated::MARGIN_LEFT;
    let padding = PartStated::PADDING_TOP
        | PartStated::PADDING_RIGHT
        | PartStated::PADDING_BOTTOM
        | PartStated::PADDING_LEFT;
    let status = StatusQuery::from(StatusKind::Information);
    for theme in both_schemes() {
        for (what, part) in [
            ("button", theme.button.body(ButtonQuery::secondary())),
            ("drop-down", theme.combo_box.field(NONE)),
            ("drop-down row", theme.combo_box.item(NONE)),
            ("drop-down list", theme.combo_box.list(NONE)),
            ("row fill", theme.list.highlight(NONE)),
            ("menu item", theme.menu.item(NONE)),
            ("toggle", theme.segmented_control.segment(NONE)),
            ("side bar row", theme.sidebar.item(NONE)),
            ("slider's knob", theme.slider.thumb(NONE)),
            ("slider's mark", theme.slider.tick(NONE)),
            ("tab", theme.tab.tab(NONE)),
            ("tab's close button", theme.tab.close_button(NONE)),
            ("tool bar's line", theme.toolbar.separator(NONE)),
        ] {
            assert!(part.stated.contains(margin), "{what}");
            assert_eq!(part.margin, Edges::ZERO, "{what}");
        }
        for (what, part, want) in [
            ("card", theme.card.container(NONE), Edges::ZERO),
            ("list", theme.list.container(NONE), Edges::ZERO),
            ("banner", theme.message.container(status), Edges::all(6.0)),
            (
                "column title",
                theme.list.header(NONE),
                Edges::symmetric(3.0, 6.0),
            ),
            (
                "side bar row",
                theme.sidebar.item(NONE),
                Edges::symmetric(0.0, 14.0),
            ),
            ("frame", theme.group_box.container(NONE), Edges::all(4.0)),
        ] {
            assert!(part.stated.contains(padding), "{what}");
            assert_eq!(part.padding, want, "{what}");
        }
        assert_eq!(theme.separator.inset, Some(0.0));
        assert_eq!(theme.separator.margin, Some(0.0));
        assert_eq!(theme.progress_bar.label_gap, Some(0.0));
        assert_eq!(theme.slider.tick_length_above_only, Some(6.0));
        assert_eq!(theme.button.icon(ButtonQuery::secondary()).size, 16.0);
    }
}

/// The square parts and the round ones (GN-91.4 to .9; gnome.md E3): a maximized window's header
/// bar is square as its window is, a tool bar's button and a menu bar's title round at 9. Before,
/// the maximized bar kept the window's corners of 15.
#[test]
fn the_square_parts_are_square() {
    let maximized = WindowState {
        maximized: true,
        ..WindowState::default()
    };
    for theme in both_schemes() {
        for (what, part) in [
            ("calendar", theme.calendar.container.clone()),
            ("row fill", theme.list.highlight(NONE)),
            ("tab", theme.tab.tab(NONE)),
            ("tab's line", theme.tab.indicator(NONE)),
            ("tool bar", theme.toolbar.bar(NONE)),
            ("header bar, maximized", theme.window.title_bar(maximized)),
        ] {
            assert!(part.stated.contains(PartStated::CORNERS), "{what}");
            assert_eq!(part.corners, Corners::NONE, "{what}");
        }
        let round = Corners::uniform(9.0);
        assert_eq!(theme.menu_bar.item(NONE).corners, round);
        assert_eq!(theme.toolbar.button(NONE).corners, round);
    }
}

/// The ring is 2 inside a drop-down, a list's row, a side bar's and a tab, and on no box of a check
/// box, no list, no side bar and no tab's close button, which the keys pass over (GN-15, GN-91.7,
/// .8, .11, GN-92.10, .15, .17). A container that said
/// nothing got a ring beside its row's; a side bar whose row said nothing showed no focus at all.
/// Its outer edge lies on the part's, with the part's corners: 9 on a side bar's row, 0 on a tab.
#[test]
fn the_ring_is_on_the_part_gtk_draws_it_on() -> TestResult {
    for theme in both_schemes() {
        for (what, part) in [
            ("check", theme.checkbox.indicator(NONE)),
            ("radio", theme.radio.indicator(NONE)),
            ("list", theme.list.container(NONE)),
            ("side bar", theme.sidebar.container(NONE)),
            ("tab's close button", theme.tab.close_button(NONE)),
        ] {
            assert!(part.stated.contains(PartStated::FOCUS), "{what}");
            assert!(part.focus.is_none(), "{what}");
        }
        for (what, part) in [
            ("drop-down", theme.combo_box.field(NONE)),
            ("row", theme.list.row(NONE)),
            ("side bar row", theme.sidebar.item(NONE)),
            ("tab", theme.tab.tab(NONE)),
        ] {
            let ring = part.focus.ok_or(what)?;
            assert_eq!(ring.offset, -2.0, "{what}");
        }
        for (what, part, corners) in [
            (
                "side bar row",
                theme.sidebar.item(NONE),
                Corners::uniform(9.0),
            ),
            ("tab", theme.tab.tab(NONE), Corners::NONE),
        ] {
            let ring = part.focus.ok_or(what)?;
            let line = Stroke::uniform(2.0, theme.colors.focus_ring);
            assert_eq!(ring.stroke, line, "{what}");
            // Concentric with the part, whose corners its outer edge so has.
            assert_eq!(ring.corners, None, "{what}");
            assert_eq!(part.corners, corners, "{what}");
        }
    }
    Ok(())
}

/// What GNOME shows at once says that it takes no time (GN-30, GN-73, GN-84.1, GN-84.2; gnome.md
/// E60; a menu's item and a menu bar's title, a tab and its line, the slider's knob, the
/// progress's length and the radio button's dot, GN-92.1, .2, .4, .6 to .8), and the other controls
/// with a button's look change over its 200 ms, on the curve of the recordings, a scroll bar evenly
/// (GN-92.16, gnome.md E118). Without the first a toolkit faded them by its own time; on the
/// ease-out quadratic a frame stood up to 0.017 of the way off, and a scroll bar on the others'
/// curve 0.13. A mark and a dot are there at once (GN-92.8, .9), so nothing is revealed.
#[test]
fn what_gnome_shows_at_once_takes_no_time() {
    for theme in both_schemes() {
        for (what, part) in [
            ("row fill", theme.list.highlight(NONE)),
            ("side bar row", theme.sidebar.item(NONE)),
            ("switch's knob", theme.switch.thumb(NONE)),
            ("menu", theme.menu.panel(NONE)),
            ("popover", theme.popover.panel.clone()),
            ("tooltip", theme.tooltip.panel.clone()),
            ("drop-down list", theme.combo_box.list(NONE)),
            ("calendar's popup", theme.calendar.popup.clone()),
            ("menu item", theme.menu.item(NONE)),
            ("menu bar title", theme.menu_bar.item(NONE)),
            ("tab", theme.tab.tab(NONE)),
            ("tab's line", theme.tab.indicator(WidgetState::SELECTED)),
            ("slider's knob", theme.slider.thumb(NONE)),
            ("progress", theme.progress_bar.fill(NONE)),
            ("radio's dot", theme.radio.dot(WidgetState::CHECKED)),
        ] {
            assert!(part.stated.contains(PartStated::TRANSITION), "{what}");
            assert_eq!(part.transition, Some(NO_TRANSITION), "{what}");
        }
        for (what, part) in [
            ("drop-down", theme.combo_box.field(NONE)),
            ("toggle", theme.segmented_control.segment(NONE)),
            ("radio", theme.radio.indicator(NONE)),
            ("slider", theme.slider.track(NONE)),
            ("slider, filled", theme.slider.active_track(NONE)),
        ] {
            assert_eq!(part.transition, Some(STATE_TRANSITION), "{what}");
        }
        assert_eq!(
            [STATE_TRANSITION, SCROLLBAR_TRANSITION].map(|t| (t.duration_ms, t.delay_ms, t.timing)),
            [
                (200, 0, Timing::CubicBezier(0.25, 0.46, 0.45, 0.94)),
                (200, 0, Timing::Linear),
            ]
        );
        for (what, part) in [
            ("scroll bar", theme.scrollbar.track(NONE)),
            ("scroll bar's handle", theme.scrollbar.thumb(NONE)),
        ] {
            assert_eq!(part.transition, Some(SCROLLBAR_TRANSITION), "{what}");
        }
        assert_eq!(theme.dialog.entrance_distance, Some(0.0));
        assert_eq!(theme.checkbox.check_reveal, None);
        assert_eq!(theme.radio.dot_reveal, None);
    }
}

/// A column's title is filled under the pointer with the text at 15 %, pressed 30 %, over the
/// view, and its fill comes and goes in 200 ms on the row's curve (GN-92.5). Before, the title
/// showed the pointer in its text alone.
#[test]
fn a_column_s_title_is_filled_under_the_pointer() {
    let want = [
        (0xffff_ffff, 0x0000_061f, 0x0000_063d),
        (0x1d1d_20ff, 0xffff_ff26, 0xffff_ff4d),
    ];
    for (theme, (view, hovered, pressed)) in both_schemes().into_iter().zip(want) {
        let over = |layer| Paint::Solid(srgb8(layer).composite_over(srgb8(view)));
        for (state, fill) in [
            (NONE, Paint::Solid(srgb8(view))),
            (WidgetState::HOVER, over(hovered)),
            (WidgetState::HOVER | WidgetState::PRESSED, over(pressed)),
            (
                WidgetState::HOVER | WidgetState::DISABLED,
                Paint::Solid(srgb8(view)),
            ),
        ] {
            let header = theme.list.header(state);
            assert_eq!(header.fill, fill, "{state:?}");
            assert_eq!(header.corners, Corners::NONE, "{state:?}");
            assert_eq!(header.transition, Some(STATE_TRANSITION), "{state:?}");
        }
    }
}

/// An alert's title, text and buttons have their own room (GN-92.18): the title 32 from the
/// panel's upper edge and 10 over the text, the text 9 over the buttons' area, the buttons 12 in it
/// and 24 from the panel's other edges. With one padding round the whole, the room between the
/// three was the toolkit's.
#[test]
fn an_alert_s_areas_have_their_own_room() {
    for theme in both_schemes() {
        let dialog = &theme.dialog;
        assert_eq!(
            dialog.header_padding,
            Some(Edges::new(32.0, 24.0, 10.0, 24.0))
        );
        assert_eq!(dialog.panel.padding, Edges::new(0.0, 24.0, 9.0, 24.0));
        assert_eq!(
            dialog.footer_padding,
            Some(Edges::new(12.0, 24.0, 24.0, 24.0))
        );
        assert_eq!(dialog.header_footer_from_outer_edge, Some(true));
    }
}

/// An alert's line: 1 high, above its buttons while more of its text lies below, none under its
/// title (GN-92.11).
#[test]
fn a_dialog_s_line_stands_above_its_buttons() {
    for (theme, line) in both_schemes().into_iter().zip([0x0000_060d, 0x0000_0630]) {
        let dialog = &theme.dialog;
        assert_eq!(dialog.area_line, Some(Stroke::uniform(1.0, srgb8(line))));
        assert_eq!(
            dialog.area_line_placement,
            Some(DialogAreaLinePlacement::FooterOverMore)
        );
    }
}

/// The next tooltip comes sooner for 500 ms, counted from the last one's closing, and then 61 ms
/// after the pointer's last move (GN-92.12); it closes as the pointer leaves its control (GN-84.2,
/// GN-84.3). With the last unstated gpui-base's own grace kept it 300 ms more.
#[test]
fn the_next_tooltip_comes_sooner_after_a_closing() {
    let timings = at(&ThemeContext::light()).timings;
    assert_eq!(timings.tooltip_linger_ms, Some(0));
    assert_eq!(timings.tooltip_reshow_ms, Some(500));
    assert_eq!(timings.tooltip_reshow_from, Some(TooltipReshowFrom::Closed));
    assert_eq!(timings.tooltip_reshow_delay_ms, Some(61));
}

/// A press, any key and the wheel close a tooltip, the window's loss of the focus does not (GN-92.19
/// to GN-92.21). Unstated, each connector closed it by a rule of its own.
#[test]
fn a_tooltip_closes_by_gtk_s_rule() {
    for theme in both_schemes().into_iter().chain(high_contrast()) {
        assert_eq!(
            theme.tooltip.dismissal,
            Some(crate::widgets::TooltipDismissal::GtkTooltip)
        );
    }
}

/// A drop-down with nothing chosen shows the field's own text colour, not a paler one (GN-92.14).
#[test]
fn a_drop_down_s_placeholder_is_its_own_text() {
    for theme in both_schemes().into_iter().chain(high_contrast()) {
        for state in [NONE, WidgetState::HOVER, WidgetState::DISABLED] {
            let placeholder = theme.combo_box.placeholder(state);
            assert!(placeholder.stated.contains(TextStated::COLOR), "{state:?}");
            assert_eq!(
                placeholder.color,
                theme.combo_box.label(state).color,
                "{state:?}"
            );
        }
    }
}

/// Each status has a colour for text on the window, its own through libadwaita's standalone rule,
/// the information colour the accent's (gnome.md E116, E11); the view's texts are the window's
/// (gnome.md 1.1, 1.2). Without them a warning's text was drawn in the fill of its banner.
#[test]
fn the_statuses_have_a_colour_for_text() {
    let want = [(Scheme::Light, 0xc300_00ff), (Scheme::Dark, 0xff93_8cff)];
    for (theme, (scheme, error)) in both_schemes().into_iter().zip(want) {
        let colors = &theme.colors;
        assert_eq!(colors.error.standalone, Some(srgb8(error)));
        for role in [colors.warning, colors.success] {
            assert_eq!(role.standalone, Some(standalone(role.fill, scheme)));
        }
        assert_eq!(colors.info.standalone, Some(colors.link));
        assert_eq!(colors.view.foreground, colors.window.foreground);
        assert_eq!(colors.view.foreground_muted, colors.window.foreground_muted);
    }
}

/// The caret is a bar (GN-34). Unstated, each toolkit chose.
#[test]
fn the_caret_is_a_bar() {
    let theme = at(&ThemeContext::light());
    assert_eq!(theme.caret.shape, Some(CaretShape::Bar));
}
