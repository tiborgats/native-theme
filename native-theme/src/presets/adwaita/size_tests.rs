//! GNOME's sizes, lines, shadows and text, each against the row that gives it: gnome.md,
//! gnome-rows.md (the GN rows) and measured/gnome.md.

use super::*;

use crate::preset::Theme;
use crate::query::{ButtonQuery, ListKind, ListQuery, MotionPreference, StyleQuery};
use crate::style::{IconStated, PartStated};
use crate::window::{CaptionButtonKind, EdgeFlags, WindowState};

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn at(ctx: &ThemeContext) -> ResolvedTheme {
    Theme::preset(Preset::Adwaita).resolve(ctx)
}

fn both_schemes() -> [ResolvedTheme; 2] {
    [ThemeContext::light(), ThemeContext::dark()].map(|ctx| at(&ctx))
}

fn light() -> ResolvedTheme {
    at(&ThemeContext::light())
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.01
}

/// The type scale is libadwaita's 82, 136 and 181 % of the UI font's 11 pt, 9.02, 14.96 and
/// 19.91 pt, the caption's line 140 % of its size and the monospace font's its own box, 1.25 of 11
/// pt, and the theme states no dialog and no panel icon size (gnome.md 1.12, 1.13, 3.20), here in
/// logical pixels. Before, the preset's own font took rounded sizes, 9, 15 and 20 pt.
#[test]
fn the_type_scale_is_libadwaita_s() -> TestResult {
    let theme = light();
    let caption = theme.typography.caption.as_ref().ok_or("no caption")?;
    assert!(close(caption.size_px, 12.027));
    assert!(close(caption.line_height, 16.837));
    let title = theme.typography.title1.as_ref().ok_or("no title1")?;
    assert!(close(title.size_px, 19.947));
    let display = theme.typography.display.as_ref().ok_or("no display")?;
    assert!(close(display.size_px, 26.547));
    assert!(close(theme.dialog.title.size_px, 19.947));
    assert!(close(theme.typography.monospace.line_height, 18.333));
    assert_eq!(theme.icons.sizes.dialog, None);
    assert_eq!(theme.icons.sizes.panel, None);
    Ok(())
}

/// A push button is at least 50 wide, its icon 6 from its label; a pill is 44 high and round with
/// 32 at each side, an image button 34 x 34 with 5 round its content, a circular one round
/// (gnome.md 1.14, 1.15, E73; GN-38). Without the shape rules every shape was the push button.
#[test]
fn a_button_has_libadwaita_s_shapes() {
    for theme in both_schemes() {
        let push = theme.button.body(ButtonQuery::secondary());
        assert_eq!(push.min_size, [Some(50.0), Some(34.0)]);
        assert_eq!(theme.button.icon_text_gap, 6.0);
        for query in [
            ButtonQuery::secondary(),
            ButtonQuery::primary(),
            ButtonQuery::flat(),
        ] {
            let pill = theme.button.body(query.pill());
            assert_eq!(pill.min_size[1], Some(44.0));
            assert_eq!(pill.corners, Corners::uniform(22.0));
            assert_eq!(pill.padding, Edges::symmetric(5.0, 32.0));
            let square = theme.button.body(query.square());
            assert_eq!(square.min_size, [Some(34.0); 2]);
            assert_eq!(square.corners, Corners::uniform(9.0));
            assert_eq!(square.padding, Edges::all(5.0));
            let circle = theme.button.body(query.circle());
            assert_eq!(circle.min_size, [Some(34.0); 2]);
            assert_eq!(circle.corners, Corners::pill());
            assert_eq!(theme.button.label(query.pill()).weight, 700);
        }
    }
}

/// The box stands 4 inside a row at least 28 high and 4 before its label; the ring goes round the
/// whole control, inside its edge, its corners 9 round a check box and 14 round a radio button
/// (gnome.md 1.28; GN-15, GN-41). Without a container the ring was round the box alone.
#[test]
fn a_check_box_s_ring_is_round_the_box_and_its_label() -> TestResult {
    for theme in both_schemes() {
        let check = theme.checkbox.container(WidgetState::NONE);
        let radio = theme.radio.container(WidgetState::NONE);
        assert_eq!(check.corners, Corners::uniform(9.0));
        assert_eq!(radio.corners, Corners::uniform(14.0));
        for container in [check, radio] {
            assert_eq!(container.padding, Edges::all(4.0));
            assert_eq!(container.min_size, [None, Some(28.0)]);
            let ring = container.focus.ok_or("no ring")?;
            assert_eq!(ring.offset, -2.0);
        }
        assert_eq!(theme.checkbox.label_gap, 4.0);
        assert_eq!(theme.radio.label_gap, 4.0);
    }
    Ok(())
}

/// A button's, a check box's and a radio button's colours change over 200 ms (measured/gnome.md R2;
/// GN-73; gnome.md E118); a list row's change is at once (GN-30); without motion the change takes
/// no time.
#[test]
fn a_button_s_and_a_check_box_s_colours_change_in_200_ms() {
    let theme = light();
    let button = ButtonQuery::secondary();
    assert_eq!(theme.button.body(button).transition, Some(STATE_TRANSITION));
    let check = |theme: &ResolvedTheme| theme.checkbox.indicator(WidgetState::NONE).transition;
    assert_eq!(check(&theme), Some(STATE_TRANSITION));
    let radio = theme.radio.indicator(WidgetState::NONE);
    assert_eq!(radio.transition, Some(STATE_TRANSITION));
    let row = ListQuery::new(WidgetState::HOVER);
    assert_eq!(theme.list.highlight(row).transition, Some(NO_TRANSITION));
    let still = at(&ThemeContext::light().with_motion(MotionPreference::None));
    assert_eq!(check(&still).map(|t| t.duration_ms), Some(0));
}

/// A list's row keeps 2 on all four sides, a table's cell 8 above and below and 6 at its sides, as
/// its title does (gnome-rows.md GN-95.1, GN-91.3, GN-49). The cell had the list's 2 there, so its
/// text stood 4 before its column's title.
#[test]
fn a_table_s_cell_keeps_6_at_its_sides() {
    for theme in both_schemes() {
        let list = ListQuery::new(WidgetState::NONE);
        let table = list.variant(ListKind {
            variant: ListVariant::Table,
            alternate: false,
        });
        assert_eq!(theme.list.row(list).padding, Edges::all(2.0));
        assert_eq!(theme.list.row(table).padding, Edges::symmetric(8.0, 6.0));
        let title = theme.list.header(table).padding;
        assert_eq!((title.left, title.right), (6.0, 6.0));
    }
}

/// The caret is int(line height x 0.04 + 1) wide, 1 on a line of 18 and 2 on one of 27, the text
/// scale in the line (measured/gnome.md R12; GN-34, GN-74); a width of its own per font size would
/// not follow the scale. At 1.4 the line of 24.85 is 25 in GTK, which the caret is 2 wide on: taken
/// unrounded it was 1. It fades 300 ms of each 600, and typing leaves it alone.
#[test]
fn the_caret_is_1_wide_on_a_line_of_18_and_2_on_one_of_27() {
    assert_eq!(caret_width(18.0), 1.0);
    assert_eq!(caret_width(27.0), 2.0);
    for (scale, width) in [(1.0, 1.0), (1.4, 2.0), (1.5, 2.0)] {
        let theme = at(&ThemeContext::light().with_text_scale(scale));
        assert_eq!(theme.caret.width, Some(width), "{scale}");
    }
    let theme = light();
    assert_eq!(
        (
            theme.caret.blink_on_ms,
            theme.caret.blink_off_ms,
            theme.caret.fade_ms
        ),
        (Some(600), Some(600), Some(300))
    );
    assert_eq!(theme.input.caret_typing, Some(CaretTyping::Unaffected));
    // A letter starts a text view's blink anew, an entry's not (GN-86.7).
    assert_eq!(
        theme.text_area.caret_typing,
        Some(CaretTyping::RestartsAtKey)
    );
}

/// An entry's ring is shown after a click too and has no time of its own (GN-32), a button's only
/// after a key and goes 3 s after the last; each takes 200 ms to come and to go (GN-84.13,
/// GN-92.16), and none without motion. With the button's ring on it, an entry clicked into would
/// show none; with no time of its going, a ring would vanish in one frame.
#[test]
fn an_entry_s_ring_comes_with_a_click_too() -> TestResult {
    let theme = light();
    let field = theme.input.field(WidgetState::NONE);
    let ring = field.focus.ok_or("no ring")?;
    assert_eq!(ring.trigger, Some(FocusTrigger::Always));
    assert_eq!(ring.timeout_ms, None);
    assert_eq!(ring.transition, Some(STATE_TRANSITION));
    assert_eq!(ring.exit_transition, Some(STATE_TRANSITION));
    assert_eq!(theme.focus_ring.trigger, Some(FocusTrigger::KeyboardOnly));
    assert_eq!(theme.focus_ring.timeout_ms, Some(3000));
    assert_eq!(theme.focus_ring.exit_transition, Some(STATE_TRANSITION));
    let still = at(&ThemeContext::light().with_motion(MotionPreference::None)).focus_ring;
    let durations = [still.transition, still.exit_transition].map(|t| t.map(|t| t.duration_ms));
    assert_eq!(durations, [Some(0); 2]);
    Ok(())
}

/// A number field's step buttons stand in a row, 33 x 34, each with a line at its start, filled
/// under the pointer (gnome.md E22; GN-39). At its bound, where it answers no pointer, the button
/// is at 0.3, its line in the resting colour, and the field's own half is not in it (GN-89.31): a
/// line faded by both would be at 0.15 in a field that is enabled.
#[test]
fn a_number_field_s_buttons_are_gn_39_s() {
    for (theme, layer) in both_schemes().into_iter().zip([0x0000_0614, 0xffff_ff1a]) {
        let input = &theme.input;
        assert_eq!(
            input.step_buttons,
            Some(StepButtons::Row {
                inset: 0.0,
                button_width: 33.0,
                button_height: 34.0,
            })
        );
        let line = |color: Color| left_line(1.0, color);
        let stated = |state: WidgetState| PartProp::Stroke(input.step_button(state).stroke);
        assert_eq!(stated(WidgetState::NONE), line(srgb8(layer)));
        assert_eq!(input.step_button(WidgetState::NONE).fill, Paint::None);
        assert_eq!(
            input.step_button(WidgetState::HOVER).fill,
            Paint::Solid(srgb8(layer))
        );
        let off = WidgetState::DISABLED;
        assert_eq!(stated(off), line(srgb8(layer)));
        assert!(input.step_button(off).stated.contains(PartStated::OPACITY));
        assert_eq!(input.step_button(off).opacity, 0.3);
        assert_eq!(input.step_button(WidgetState::NONE).opacity, 1.0);
        assert_eq!(input.disabled_opacity, Some(0.5));
        assert_eq!(
            input.step_button(off | WidgetState::HOVER),
            input.step_button(off)
        );
        assert_eq!(input.step_arrow(off).opacity, 0.3);
    }
}

/// The scroll bar over the content is 11 wide with a handle of 3 until the pointer is on it, then
/// 24 and 8 with a groove painted 8 wide; a classic bar is 24 and 8 always (gnome.md 2.19, 2.20,
/// E38; GN-45, GN-84.19), and the handle widens with the pointer on the groove beside it, its fill
/// as at rest: asked with `HOVER` alone it stayed 3 wide in a groove of 24. Disabled it stays
/// narrow.
#[test]
fn a_scroll_bar_widens_under_the_pointer() {
    let with = |overlay: bool| {
        Theme::preset(Preset::Adwaita)
            .with_system_overrides(SystemOverrides {
                overlay_scrollbars: Some(overlay),
                ..SystemOverrides::default()
            })
            .resolve(&ThemeContext::light())
    };
    let widths = |theme: &ResolvedTheme, state: WidgetState| {
        [Orientation::Vertical, Orientation::Horizontal].map(|orientation| {
            let axis = usize::from(orientation == Orientation::Horizontal);
            let query: StyleQuery = StyleQuery::new(state).orientation(orientation);
            [
                theme.scrollbar.track(query).min_size.get(axis).copied(),
                theme.scrollbar.thumb(query).min_size.get(axis).copied(),
            ]
        })
    };
    let (wide, narrow) = (
        [[Some(Some(24.0)), Some(Some(8.0))]; 2],
        [[Some(Some(11.0)), Some(Some(3.0))]; 2],
    );
    let (overlay, classic) = (with(true), with(false));
    let bar = overlay.scrollbar.thumb(WidgetState::HOVER_WITHIN);
    assert_eq!(bar.fill, overlay.scrollbar.thumb(WidgetState::NONE).fill);
    assert_eq!(
        overlay.scrollbar.track(WidgetState::HOVER_WITHIN).fill,
        Paint::Solid(srgb8(0x0000_0614))
    );
    for state in [
        WidgetState::HOVER_WITHIN,
        WidgetState::HOVER,
        WidgetState::HOVER | WidgetState::HOVER_WITHIN,
        WidgetState::PRESSED,
        WidgetState::HOVER | WidgetState::PRESSED,
    ] {
        assert_eq!(widths(&overlay, state), wide, "{state:?}");
        assert_eq!(
            widths(&overlay, state | WidgetState::DISABLED),
            narrow,
            "{state:?}"
        );
    }
    assert_eq!(widths(&overlay, WidgetState::NONE), narrow);
    assert_eq!(widths(&classic, WidgetState::NONE), wide);
    assert_eq!(widths(&classic, WidgetState::HOVER), wide);
    for theme in [&overlay, &classic] {
        assert_eq!(theme.scrollbar.track_painted_width, Some(8.0));
    }
}

/// The spinner's arc laid over its ring is the text's colour at its own alpha, 0.8 light and 1
/// dark (gnome.md E61; GN-84.15), within one step of 8 bits. At the text's own alpha the arc over
/// the ring came to 0.82.
#[test]
fn the_spinner_s_arc_over_its_ring_is_the_text_s_colour() -> TestResult {
    for theme in both_schemes() {
        let text = theme.colors.window.foreground.ok_or("no text")?;
        let ring = theme.spinner.ring_color.ok_or("no ring")?;
        let arc = theme.spinner.color;
        assert_eq!([arc.r, arc.g, arc.b], [text.r, text.g, text.b]);
        let over = arc.a + ring.a * (1.0 - arc.a);
        assert!((over - text.a).abs() <= 1.0 / 255.0, "{over}");
    }
    Ok(())
}

/// The side bar is a quarter of its window wide, between 180 and 280, which grow with the text
/// (measured/gnome.md R10; GN-83.10); a fixed width would not follow the window.
#[test]
fn a_side_bar_s_width_follows_its_window_and_the_text() -> TestResult {
    for (scale, window, width) in [
        (1.0, 600.0, 180.0),
        (1.0, 1000.0, 250.0),
        (1.0, 2000.0, 280.0),
        (1.5, 1000.0, 270.0),
        (1.5, 2000.0, 420.0),
    ] {
        let theme = at(&ThemeContext::light().with_text_scale(scale));
        let stated = theme.sidebar.width.ok_or("no width")?;
        assert!(close(stated.in_window(window), width), "{scale} {window}");
    }
    Ok(())
}

/// A side bar's item is AdwSidebar's in everything: 42 high, its corners 9, 6 from the sides, 6
/// from the top and 2 from the next, hovered fg 7 % (gnome.md E20; GN-50; the sheet's
/// `adw_sidebar__rest`, a list of the class `.navigation-sidebar`).
#[test]
fn a_side_bar_s_item_is_adw_sidebar_s() {
    for (theme, hover) in both_schemes().into_iter().zip([0x0000_060e, 0xffff_ff12]) {
        let sidebar = &theme.sidebar;
        let item = sidebar.item(WidgetState::NONE);
        assert_eq!(item.min_size, [None, Some(42.0)]);
        assert_eq!(item.corners, Corners::uniform(9.0));
        assert_eq!(sidebar.item_gap, Some(2.0));
        assert_eq!(
            sidebar.container(WidgetState::NONE).padding,
            Edges::new(6.0, 6.0, 4.0, 6.0)
        );
        assert_eq!(
            sidebar.item(WidgetState::HOVER).fill,
            Paint::Solid(srgb8(hover))
        );
    }
}

/// A tooltip is at most 50 digits of the font and its padding wide, 470 at 11 pt and 720 at 1.5
/// (gnome.md E55); in another font, whose digits no source gives, it states no width.
#[test]
fn a_tooltip_in_another_font_states_no_greatest_width() {
    let width = |family: &str, scale: f32| {
        let system = SystemOverrides {
            ui_font: Some(OsFont::new(
                Some(Arc::from(family)),
                Some(FontSize::Pt(11.0)),
                None,
                None,
                None,
            )),
            ..SystemOverrides::default()
        };
        let theme = Theme::preset(Preset::Adwaita)
            .with_system_overrides(system)
            .resolve(&ThemeContext::light().with_text_scale(scale));
        theme.tooltip.panel.max_size
    };
    assert_eq!(width("Adwaita Sans", 1.0), [Some(470.0), None]);
    assert_eq!(width("Adwaita Sans", 1.5), [Some(720.0), None]);
    assert_eq!(width("Cantarell", 1.0), [None, None]);
}

/// A dialog is at most 372 wide, growing with the text to 600 (gnome.md 2.43, E40); it comes from
/// 0.8 of its size on a spring over 333 ms and leaves on it, cut at 133 ms (fits.md T2; GN-84.4),
/// centred, with no icon on its buttons. Without motion it is there and gone at once.
#[test]
fn a_dialog_comes_and_goes_on_a_spring() {
    for (scale, width) in [(1.0, 372.0), (1.5, 558.0), (2.0, 600.0)] {
        let theme = at(&ThemeContext::light().with_text_scale(scale));
        assert_eq!(theme.dialog.panel.max_size, [Some(width), None], "{scale}");
        assert_eq!(theme.dialog.panel.min_size, [Some(300.0), None], "{scale}");
    }
    let dialog = light().dialog;
    let spring = |duration_ms| Transition {
        duration_ms,
        delay_ms: 0,
        timing: Timing::Spring {
            mass: 1.0,
            stiffness: 505.0,
            damping: 28.0,
        },
    };
    assert_eq!(dialog.entrance_scale, Some(0.8));
    assert_eq!(dialog.entrance_transition, Some(spring(333)));
    assert_eq!(dialog.exit_transition, Some(spring(133)));
    assert_eq!(dialog.placement, Some(DialogPlacement::Centered));
    assert_eq!(dialog.button_icons, Some(false));
    // Its responses are higher and rounder than a button, and its texts centred (E17, GN-56).
    assert_eq!(dialog.button.min_size, [None, Some(44.0)]);
    assert_eq!(dialog.button.corners, Corners::uniform(12.0));
    assert_eq!(dialog.button.stated, PartStated::CORNERS);
    assert_eq!(
        dialog.button_row_shares,
        Some(DialogButtonShares::Equal { min_shares: 1 })
    );
    assert_eq!(dialog.button_row_max, None);
    assert_eq!(dialog.text_align, Some(DialogTextAlign::Center));
    let still = at(&ThemeContext::light().with_motion(MotionPreference::None)).dialog;
    assert_eq!(still.entrance_transition, Some(spring(0)));
    assert_eq!(still.exit_transition, Some(spring(0)));
}

/// A popover is at its full size from its first frame on (GN-84.1). Unstated, a connector could
/// not tell it from one whose growth was not read.
#[test]
fn a_popover_keeps_its_size_as_it_opens() {
    assert_eq!(light().popover.entrance_scale, Some(1.0));
}

/// The popover, the menu, the drop-down's list and the calendar's popup are one panel: the
/// popover's fill, corners of 15 and its three shadows, the first a line round it, with no outline
/// (gnome.md 3.21, E5, E60; GN-83.6); the menu's and the list's padding is 6 and the calendar's 8.
#[test]
fn every_popup_is_the_popover_s_panel() {
    for theme in both_schemes() {
        let rest = WidgetState::NONE;
        for (name, panel, padding) in [
            ("popover", theme.popover.panel.clone(), 8.0),
            ("menu", theme.menu.panel(rest), 6.0),
            ("list", theme.combo_box.list(rest), 6.0),
            ("calendar", theme.calendar.popup.clone(), 8.0),
        ] {
            assert_eq!(panel.fill, theme.popover.panel.fill, "{name}");
            assert_eq!(panel.corners, Corners::uniform(15.0), "{name}");
            assert_eq!(panel.stroke, Stroke::None, "{name}");
            assert_eq!(
                panel.shadows.as_deref(),
                Some(POPOVER_SHADOWS.as_slice()),
                "{name}"
            );
            assert_eq!(panel.padding, Edges::all(padding), "{name}");
        }
        assert_eq!(theme.popover.arrow.fill, theme.popover.panel.fill);
        assert_eq!(theme.popover.arrow.min_size, [Some(24.0), Some(12.0)]);
    }
}

/// A row of a drop-down's list is 36 high with its text 12 in, its corners 9, filled under the
/// pointer alone (GN-28, GN-83.6): the chosen row is marked and has no fill.
#[test]
fn a_drop_down_s_chosen_row_has_no_fill() {
    for (theme, hover) in both_schemes().into_iter().zip([0x0000_0614, 0xffff_ff1a]) {
        let item = |state: WidgetState| theme.combo_box.item(state);
        assert_eq!(item(WidgetState::NONE).min_size, [None, Some(36.0)]);
        assert_eq!(item(WidgetState::NONE).corners, Corners::uniform(9.0));
        assert_eq!(item(WidgetState::SELECTED).fill, Paint::None);
        assert_eq!(item(WidgetState::HOVER).fill, Paint::Solid(srgb8(hover)));
        assert_eq!(
            theme.combo_box.row_padding,
            Some(Edges::symmetric(9.0, 12.0))
        );
    }
}

/// An editable drop-down's arrow is a button of 36 beside the entry (GN-92.28): over the window and
/// the entry's fill it comes to the colours read there, hovered, and pressed or with the list open,
/// each within the step of 8 bits the two layers round by. Without the part the arrow kept the
/// entry's fill in each state.
#[test]
fn an_editable_drop_down_s_arrow_has_a_button_s_fills() -> TestResult {
    const HOVER: WidgetState = WidgetState::HOVER;
    const PRESSED: WidgetState = WidgetState::PRESSED;
    const OPEN: WidgetState = WidgetState::OPEN;
    for (theme, [hovered, pressed]) in both_schemes()
        .into_iter()
        .zip([[0xdddd_ddff, 0xbebe_c0ff], [0x4343_46ff, 0x6464_67ff]])
    {
        let area = |state: WidgetState| theme.combo_box.edit_arrow_button(state);
        let window = theme.colors.window.background.ok_or("no window")?;
        let Paint::Solid(entry) = theme.input.field(WidgetState::NONE).fill else {
            return Err("the entry has no fill".into());
        };
        let below = entry.composite_over(window);
        for (state, want) in [
            (HOVER, hovered),
            (HOVER | PRESSED, pressed),
            (OPEN, pressed),
            (OPEN | HOVER, pressed),
        ] {
            let Paint::Solid(layer) = area(state).fill else {
                return Err(format!("no fill at {state:?}").into());
            };
            let got = layer.composite_over(below).to_srgb8();
            let want = srgb8(want).to_srgb8();
            let near = got
                .iter()
                .zip(want)
                .all(|(got, want)| got.abs_diff(want) <= 1);
            assert!(near, "{state:?}: {got:?}, not {want:?}");
        }
        for state in [WidgetState::NONE, WidgetState::DISABLED | HOVER] {
            assert_eq!(area(state).fill, Paint::None, "{state:?}");
        }
        let rest = area(WidgetState::NONE);
        assert_eq!(rest.min_size, [Some(36.0), None]);
        assert_eq!(rest.max_size, rest.min_size);
        assert_eq!(rest.margin, Edges::ZERO);
    }
    Ok(())
}

/// Between an editable drop-down's entry and its arrow lies the column the two share, 1 wide, at
/// the arrow's side toward the entry (GN-94.1, GN-93.6): over the window and the field's fill it
/// comes to the colours read there, at rest and with the arrow hovered and pressed, at normal and at
/// high contrast. Without it the two would be one box until the pointer comes.
#[test]
fn an_editable_drop_down_s_two_parts_share_a_column() -> TestResult {
    const STATES: [WidgetState; 3] = [WidgetState::NONE, WidgetState::HOVER, WidgetState::PRESSED];
    let cases = [
        (
            ThemeContext::light(),
            [0xd4d4_d5ff, 0xcbcb_ccff, 0xafaf_b1ff],
        ),
        (
            ThemeContext::dark(),
            [0x4c4c_4eff, 0x5656_58ff, 0x7373_75ff],
        ),
        (
            ThemeContext::light().with_contrast(Contrast::High),
            [0x4c4c_50ff, 0x4949_4cff, 0x3f3f_43ff],
        ),
        (
            ThemeContext::dark().with_contrast(Contrast::High),
            [0xd3d3_d3ff, 0xd5d5_d6ff, 0xdddd_ddff],
        ),
    ];
    for (ctx, wanted) in cases {
        let theme = at(&ctx);
        let rtl = at(&ctx.clone().with_direction(Direction::Rtl));
        let window = theme.colors.window.background.ok_or("no window")?;
        let Paint::Solid(field) = theme.combo_box.field(WidgetState::NONE).fill else {
            return Err("the field has no fill".into());
        };
        for (state, want) in STATES.into_iter().zip(wanted) {
            let arrow = theme.combo_box.edit_arrow_button(state);
            let Stroke::Complex(line) = &arrow.stroke else {
                return Err(format!("no line at {state:?}").into());
            };
            assert_eq!((line.left.width, line.align), (1.0, StrokeAlign::Inside));
            for side in [&line.top, &line.right, &line.bottom] {
                assert_eq!(*side, StrokeSide::default());
            }
            let Paint::Solid(color) = line.left.paint else {
                return Err("the line has no colour".into());
            };
            let mut below = field.composite_over(window);
            if let Paint::Solid(layer) = arrow.fill {
                below = layer.composite_over(below);
            }
            let got = color.composite_over(below).to_srgb8();
            let want = srgb8(want).to_srgb8();
            let near = got
                .iter()
                .zip(want)
                .all(|(got, want)| got.abs_diff(want) <= 2);
            assert!(near, "{ctx:?} {state:?}: {got:?}, not {want:?}");
            let Stroke::Complex(mirrored) = rtl.combo_box.edit_arrow_button(state).stroke else {
                return Err(format!("no line from right to left at {state:?}").into());
            };
            assert_eq!(mirrored.right, line.left);
            assert_eq!(mirrored.left, StrokeSide::default());
        }
    }
    Ok(())
}

/// The chosen row's check is the check box's path in the text's colour at the row's end, and the
/// list is at most 400 high (GN-83.6); a menu's check is that path too and states no colour
/// (fits.md M1). Without the mark's place no row of the list would show which one is chosen.
#[test]
fn a_drop_down_s_chosen_row_and_a_menu_s_checked_item_have_a_check() {
    for theme in both_schemes() {
        let text = theme.combo_box.item_label(WidgetState::NONE).color;
        let mark = theme.combo_box.item_check(WidgetState::SELECTED);
        assert_eq!(mark.color, text);
        let menu = theme.menu.check(WidgetState::CHECKED);
        for icon in [&mark, &menu] {
            assert_eq!((icon.size, icon.stroke_width), (20.0, Some(2.0)));
        }
        assert!(!menu.stated.contains(IconStated::COLOR));
        // the mark's path at 12.9, labels at 34 (GN-47)
        assert_eq!(theme.menu.check_column, Some([9.0, 22.0]));
        assert_eq!(
            theme.combo_box.item_check_placement,
            Some(RowCheckPlacement::Trailing)
        );
        let list = theme.combo_box.list(WidgetState::NONE);
        assert_eq!(list.max_size, [None, Some(400.0)]);
    }
}

/// A calendar stands in a frame on the view's background, in a popover in neither; the chosen day
/// is the accent in a box 37 x 24, today a line under a number in the text's colour, a day of
/// another month at 30 % (gnome.md E31, E60; GN-61, GN-83.15). Before, the preset stated no day
/// and a connector drew a list's selection.
#[test]
fn a_calendar_s_days_are_marked() {
    for (theme, line, faint) in [
        (light(), 0x0000_061f, 0x0000_063d),
        (at(&ThemeContext::dark()), 0xffff_ff26, 0xffff_ff4d),
    ] {
        let calendar = &theme.calendar;
        assert_eq!(
            calendar.container.fill,
            theme.list.container(WidgetState::NONE).fill
        );
        assert_eq!(calendar.container.stroke, Stroke::uniform(1.0, srgb8(line)));
        assert_eq!(calendar.popup.stroke, Stroke::None);

        let chosen = calendar.parts(WidgetState::SELECTED);
        assert_eq!(chosen.day.fill, Paint::Solid(theme.colors.accent.fill));
        // a least size: at a larger text a greatest one would cut the accent under the number
        assert_eq!(chosen.day.min_size, [Some(37.0), Some(24.0)]);
        assert_eq!(chosen.day.max_size, [None; 2]);
        assert_eq!(chosen.day.corners, Corners::uniform(9.0));
        assert_eq!(chosen.day_label.color, theme.colors.accent.foreground);

        let today = calendar.parts(CalendarDay::Today);
        assert_eq!(today.day.fill, Paint::None);
        assert_eq!(
            PartProp::Stroke(today.day.stroke),
            bottom_line(2.0, srgb8(line))
        );
        assert_eq!(today.day.corners, Corners::NONE);
        let plain = calendar.parts(WidgetState::NONE);
        assert_eq!(today.day_label.color, plain.day_label.color);
        assert_eq!(plain.day.stroke, Stroke::None);
        assert_eq!(
            calendar.day_label(CalendarDay::OtherMonth).color,
            srgb8(faint)
        );
    }
}

/// A spinner's stroke is an eighth of its diameter up to 64 (gnome.md E36; GN-57, GN-83.8), and a
/// hidden scroll bar comes with a move of the pointer as with a scroll (GN-84.19).
#[test]
fn a_spinner_grows_to_64_and_a_motion_shows_the_scroll_bar() {
    let theme = light();
    assert_eq!(
        [16.0, 32.0, 64.0].map(|diameter| theme.spinner.stroke_at(diameter)),
        [2.0, 4.0, 8.0]
    );
    assert_eq!(theme.spinner.max_diameter, Some(64.0));
    assert_eq!(
        theme.scrollbar.reveal,
        Some(ScrollbarReveal::ScrollOrPointer)
    );
}

/// A selected toggle has its two shadows, a disabled one none; the toggles stand 3 apart round a
/// line of 1 x 22, which is not drawn beside a selected, a hovered or a pressed toggle
/// (gnome.md E6 to E8; GN-83.7), nor beside a disabled selected one (the sheet's
/// `toggle_group__disabled`): stated alike in every state it stood at a selected toggle's sides.
#[test]
fn a_disabled_toggle_has_no_shadow() {
    for theme in both_schemes() {
        let segment = |state: WidgetState| theme.segmented_control.segment(state);
        let selected = WidgetState::SELECTED;
        assert_eq!(
            segment(selected).shadows.as_deref(),
            Some(SEGMENT_SELECTED_SHADOWS.as_slice())
        );
        assert_eq!(segment(selected | WidgetState::DISABLED).shadows, None);
        assert_eq!(segment(WidgetState::NONE).shadows, None);
        let separator = |state: WidgetState| theme.segmented_control.separator(state);
        let line = separator(WidgetState::NONE);
        assert_eq!(line.min_size, [Some(1.0), Some(22.0)]);
        assert_ne!(line.fill, Paint::None);
        assert_eq!(separator(WidgetState::DISABLED), line);
        for beside in [
            selected,
            selected | WidgetState::DISABLED,
            WidgetState::HOVER,
            WidgetState::HOVER | WidgetState::PRESSED,
        ] {
            assert_eq!(separator(beside).fill, Paint::None, "{beside:?}");
        }
        assert_eq!(theme.segmented_control.segment_gap, Some(3.0));
    }
}

/// The window's frame has its three shadows and the line inside its edge, an inactive window's two
/// of its own; maximized, full screen and tiled it is square with no shadow (gnome.md 3.13, E3, E4,
/// E16; GN-64, GN-67).
#[test]
fn a_window_s_frame_follows_its_state() {
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let active = at(&ctx).window;
        let inactive = at(&ctx.with_window_active(false)).window;
        let normal = WindowState::default();
        assert_eq!(
            active.frame(normal).shadows.as_deref(),
            Some(WINDOW_SHADOWS.as_slice())
        );
        assert_eq!(
            inactive.frame(normal).shadows.as_deref(),
            Some(WINDOW_INACTIVE_SHADOWS.as_slice())
        );
        let maximized = WindowState {
            maximized: true,
            ..normal
        };
        let tiled = WindowState {
            tiled: EdgeFlags::LEFT,
            ..normal
        };
        for state in [maximized, tiled] {
            let frame = active.frame(state);
            assert_eq!(frame.corners, Corners::NONE, "{state:?}");
            assert!(
                frame.shadows.is_none_or(|layers| layers.is_empty()),
                "{state:?}"
            );
        }
        assert_eq!(active.frame(maximized).stroke, Stroke::None);
        // The tiled window's one line lies round the frame; the inner line goes (GN-67).
        let frame = active.frame(tiled);
        assert_eq!(frame.stroke, Stroke::uniform(1.0, srgb8(0x0000_061f)));
        assert_eq!(frame.stroke_inset, Some(-0.5));
        for window in [active, inactive] {
            assert_eq!(window.inactive_content_opacity, Some(0.5));
        }
    }
}

/// Every caption button is a circle of 24 in a box of 34, filled with fg 10, 15 and 30 %, at half
/// of it in an inactive window (gnome.md E15; GN-19, GN-65, GN-84.9).
#[test]
fn a_caption_button_is_a_circle_in_the_text_s_colour() {
    let kinds = [
        CaptionButtonKind::Close,
        CaptionButtonKind::Minimize,
        CaptionButtonKind::Maximize,
        CaptionButtonKind::Restore,
    ];
    for (ctx, text) in [
        (ThemeContext::light(), LIGHT.window_foreground),
        (ThemeContext::dark(), DARK.window_foreground),
    ] {
        let active = at(&ctx).window;
        let inactive = at(&ctx.with_window_active(false)).window;
        for kind in kinds {
            for (window, share) in [(&active, 1.0), (&inactive, 0.5)] {
                for (state, alpha) in [
                    (WidgetState::NONE, 0.1),
                    (WidgetState::HOVER, 0.15),
                    (WidgetState::PRESSED, 0.3),
                    (WidgetState::PRESSED | WidgetState::HOVER, 0.3),
                ] {
                    let button = window.caption_button(kind, state);
                    assert_eq!(
                        button.fill,
                        Paint::Solid(layer_of(text, alpha * share)),
                        "{kind:?} {state:?}"
                    );
                    assert_eq!(button.corners, Corners::pill());
                    assert_eq!(button.min_size, [Some(24.0); 2]);
                    assert_eq!(button.margin, Edges::all(5.0));
                }
                let icon = window.caption_icon(kind, WidgetState::NONE);
                assert_eq!(icon.color, layer_of(text, share));
                assert_eq!(icon.size, 16.0);
            }
        }
    }
}

/// The marks are the lines fitted to GNOME's pictures (fits.md M1 to M4), round; the drop-down's
/// arrow, whose path is GtkExpander's, is narrower than a row's.
#[test]
fn the_marks_are_the_fitted_ones() {
    let theme = light();
    let lines = |points: [[f32; 2]; 3]| {
        Some(MarkShape::Lines {
            lines: Arc::from([Arc::from(points)]),
            round: true,
        })
    };
    assert_eq!(
        theme.marks.check,
        lines([[0.25, 0.501], [0.451, 0.699], [0.75, 0.301]])
    );
    assert_eq!(
        theme.marks.arrow,
        lines([[0.188, 0.376], [0.5, 0.687], [0.811, 0.376]])
    );
    assert_eq!(
        theme.combo_box.chevron_shape,
        lines([[0.251, 0.376], [0.5, 0.625], [0.749, 0.376]])
    );
    assert_eq!(theme.expander.arrow_shape, None);
    assert_eq!(
        theme.marks.mixed,
        Some(MarkShape::Boxes {
            boxes: Arc::from([[0.201, 0.4, 0.597, 0.2]]),
            corner_radius: 0.1,
        })
    );
}

/// Text an input method is composing has no line, and the preset says so (gnome.md E70; GN-75):
/// unstated, a connector kept its toolkit's own underline.
#[test]
fn text_being_composed_is_plain() {
    for theme in both_schemes() {
        let line = theme.typography.composition_underline;
        assert_eq!(line.map(|line| line.kind), Some(DecorationKind::None));
    }
}

/// GNOME's keys and presses are GTK's own widgets' (gnome.md E35; the entry's GN-23, GN-83.21),
/// and a dialog and a calendar state none; with the gaps, the bar's text and the document's blocks (GN-83.2, GN-83.13,
/// GN-83.16, GN-44), and a tool bar's buttons that take the focus by Tab and by a click
/// (GN-83.18). Unstated, a connector kept its own toolkit's.
#[test]
fn the_widgets_answer_as_gtk_s() {
    let theme = light();
    assert_eq!(
        theme.button.interaction,
        Some(ButtonInteraction::GtkButton),
        "GN-89.25, GN-89.26"
    );
    assert_eq!(theme.list.interaction, Some(ListInteraction::GtkListBox));
    assert_eq!(
        theme.sidebar.interaction,
        Some(SidebarInteraction::GtkListBox)
    );
    assert_eq!(
        theme.menu.interaction,
        Some(MenuInteraction::GtkPopoverMenu)
    );
    assert_eq!(
        theme.combo_box.interaction,
        Some(ComboBoxInteraction::GtkDropDown)
    );
    assert_eq!(theme.input.interaction, Some(InputInteraction::GtkEntry));
    assert_eq!(theme.dialog.interaction, None);
    assert_eq!(theme.calendar.interaction, None);
    assert_eq!(
        theme.toolbar.button_focus,
        Some(ToolbarButtonFocus::TabAndClick)
    );
    assert_eq!(theme.menu.shortcut_gap, Some(12.0));
    assert_eq!(theme.dialog.title_close_gap, Some(6.0));
    assert_eq!(
        theme.progress_bar.label_layout,
        Some(ProgressLabelLayout::GtkProgressBar)
    );
    assert_eq!(theme.rich_text.block_spacing, Some(0.0));
}

/// Under a palette a message states no fill: no row says what libadwaita derives its banner's from,
/// and the palette's surface, stated before, had no source.
#[cfg(feature = "palettes")]
#[test]
fn a_message_under_a_palette_states_no_fill() {
    use crate::query::StatusQuery;
    use crate::roles::StatusKind;
    use crate::style::PartStated;
    let query = StatusQuery::from(StatusKind::Error);
    let own = light().message.container(query);
    assert_eq!(own.fill, Paint::Solid(srgb8(0xd4d4_d7ff)));
    let laid = Theme::preset(Preset::Adwaita)
        .with_palette(Palette::nord())
        .resolve(&ThemeContext::dark());
    let container = laid.message.container(query);
    assert!(!container.stated.contains(PartStated::FILL));
}

/// The group box, the message and the badge, which stated nothing: a round 1 px frame with its
/// title inside at the start; a bar at least 46 high with neither line nor corners, alike for each
/// kind; the accent, 13 high and fully round, its text 0.6 of the UI font's (gnome.md E67; the
/// sheet's `frame__rest`; GN-60).
#[test]
fn the_group_box_the_message_and_the_badge_are_gnome_s() {
    use crate::query::StatusQuery;
    use crate::roles::StatusKind;
    for theme in both_schemes() {
        let rest = WidgetState::NONE;
        let frame = theme.group_box.container(rest);
        assert_eq!(frame.fill, Paint::None);
        assert_eq!(frame.stroke, Stroke::uniform(1.0, theme.separator.color));
        assert_eq!(frame.corners, Corners::uniform(12.0));
        assert_eq!(theme.group_box.title_align, Some(TitleAlign::Start));
        assert_eq!(theme.message.label_align, Some(TitleAlign::Center));
        for kind in [
            StatusKind::Error,
            StatusKind::Warning,
            StatusKind::Success,
            StatusKind::Information,
        ] {
            let query = StatusQuery::from(kind);
            let message = theme.message.container(query);
            assert_eq!(message.stroke, Stroke::None);
            assert_eq!(message.corners, Corners::NONE);
            assert_eq!(message.min_size, [None, Some(46.0)]);
            let badge = theme.badge.container(query);
            assert_eq!(badge.fill, Paint::Solid(theme.colors.accent.fill));
            assert_eq!(badge.corners, Corners::uniform(6.5));
            assert_eq!(badge.min_size, [None, Some(13.0)]);
            let text = theme.badge.label(query);
            assert!(close(text.size_px, 8.8));
        }
    }
}
