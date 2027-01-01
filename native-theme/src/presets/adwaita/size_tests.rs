//! GNOME's sizes, lines, shadows and text, each against the row that gives it: gnome.md,
//! gnome-rows.md (the GN rows) and measured/gnome.md.

use super::*;

use crate::preset::Theme;
use crate::query::{ButtonQuery, ListQuery, MotionPreference};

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

/// A button's and a check box's colours change over 200 ms (measured/gnome.md R2; GN-73); a radio
/// button's transition is not read and a list row's change is at once (GN-30); without motion the
/// change takes no time.
#[test]
fn a_button_s_and_a_check_box_s_colours_change_in_200_ms() {
    let theme = light();
    let button = ButtonQuery::secondary();
    assert_eq!(theme.button.body(button).transition, Some(STATE_TRANSITION));
    let check = |theme: &ResolvedTheme| theme.checkbox.indicator(WidgetState::NONE).transition;
    assert_eq!(check(&theme), Some(STATE_TRANSITION));
    assert_eq!(theme.radio.indicator(WidgetState::NONE).transition, None);
    let row = ListQuery::new(WidgetState::HOVER);
    assert_eq!(theme.list.highlight(row).transition, None);
    let still = at(&ThemeContext::light().with_motion(MotionPreference::None));
    assert_eq!(check(&still).map(|t| t.duration_ms), Some(0));
}
