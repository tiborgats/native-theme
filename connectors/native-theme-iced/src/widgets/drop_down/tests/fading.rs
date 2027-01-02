//! The field's and the rows' changes of look.

use native_theme::{Paint, Timing, Transition};

use super::*;
use crate::widgets::text_field::tests::assert_between;

const WHITE: native_theme::Color = native_theme::Color::rgb(1.0, 1.0, 1.0);
const RED: native_theme::Color = native_theme::Color::rgb(1.0, 0.0, 0.0);

/// The theme of `preset` with the part `of` sets filled white, and red under
/// the pointer, its transition 100 ms, evenly; stated to have no fades where
/// `still`.
fn red_under_the_pointer(
    preset: Preset,
    of: impl Fn(ComboBoxRule, PartPatch) -> ComboBoxRule,
    still: bool,
) -> ResolvedTheme {
    let rule = |states: WidgetState, color| {
        let part = PartPatch::new()
            .fill(Paint::Solid(color))
            .transition(Some(Transition {
                duration_ms: 100,
                delay_ms: 0,
                timing: Timing::Linear,
            }));
        let part = if still { part.fades(None) } else { part };
        of(ComboBoxRule::new().states(states), part)
    };
    let patch = ThemePatch::new()
        .combo_box(rule(WidgetState::NONE, WHITE))
        .combo_box(rule(WidgetState::HOVER, RED));
    native_theme::Theme::preset(preset)
        .with_patch(patch)
        .resolve(&ThemeContext::light())
}

/// A closed combo box's field goes along its transition to its look under
/// the pointer and back (adwaita states 200 ms), asking for frames until it
/// stands; one that states that it has no fades changes at once. Without the
/// code both do.
#[test]
fn the_field_goes_along_its_transition() -> TestResult {
    let all = options(3);
    let (white, red) = ([255; 3], [255, 0, 0]);
    for still in [false, true] {
        let r = red_under_the_pointer(Preset::Adwaita, |rule, part| rule.field(part), still);
        let element = framed(drop_down(&r, &all, None, &Rc::default())?, None);
        let mut t = Timed::new(element, SIZE)?;
        let at = drawn_field(&t.window, &r).ok_or("no field")?;
        let inside = (at.center_x() as u32, at.y as u32 + 4);
        let over = mouse::Cursor::Available(at.center());
        let none = mouse::Cursor::Unavailable;
        assert_between(t.at(0, none).px(inside), white, red, 0.0, "at rest");
        if still {
            assert_between(t.at(100, over).px(inside), white, red, 1.0, "at once");
            assert!(!t.redraw);
            continue;
        }
        let _ = t.at(100, over);
        assert!(t.redraw, "on its way");
        assert_between(t.at(150, over).px(inside), white, red, 0.5, "half-way");
        assert_between(t.at(200, over).px(inside), white, red, 1.0, "there");
        assert!(!t.redraw, "there");
        let _ = t.at(300, none);
        assert_between(t.at(375, none).px(inside), white, red, 0.25, "back");
    }
    Ok(())
}

/// The open list's rows go along their item's transition: the one the
/// pointer comes to in, the one it leaves out. Without the code both change
/// in the frame of the pointer's move.
#[test]
fn the_rows_go_along_their_transition() -> TestResult {
    let r = red_under_the_pointer(Preset::KdeBreeze, |rule, part| rule.item(part), false);
    let all = options(4);
    let element = framed(drop_down(&r, &all, None, &Rc::default())?, None);
    let mut window = Window::new(element, SIZE)?;
    let at = field(&window).ok_or("no field")?;
    assert!(press(&mut window, at.center()));
    let (panel, _) = list(&mut window).ok_or("the list is closed")?;
    let pad = drop_down_look(&r)?.list.inset();
    let row = (panel.height - pad.top - pad.bottom) / 4.0;
    // Near the rows' end, off their texts.
    let of_row = |n: f32| Point::new(panel.x + panel.width - 12.0, panel.y + pad.top + row * n);
    let (second, third) = (of_row(1.5), of_row(2.5));
    let start = Instant::now();
    let mut frame = |ms: u64, at: Point| {
        let cursor = mouse::Cursor::Available(at);
        let moved = mouse::Event::CursorMoved { position: at };
        let _ = send(&mut window, Event::Mouse(moved), cursor);
        let redraw = window::Event::RedrawRequested(start + Duration::from_millis(ms));
        let _ = send(&mut window, Event::Window(redraw), cursor);
        drawn(&mut window, cursor)
    };
    let (white, red) = ([255; 3], [255, 0, 0]);
    let is = |shot: &[u8], at: Point, part: f32, what: &str| {
        let got = px(shot, at.x, at.y).unwrap_or_default();
        assert_between(got, white, red, part, what);
    };
    // The list is whole, the field under the pointer.
    for ms in [0, 1000] {
        let _ = frame(ms, at.center());
    }
    let first = frame(1100, second);
    is(&first, second, 0.0, "the second as the pointer comes");
    let half = frame(1150, second);
    is(&half, second, 0.5, "the second half-way");
    let there = frame(1300, second);
    is(&there, second, 1.0, "the second there");
    let _ = frame(1400, third);
    let passing = frame(1425, third);
    is(&passing, second, 0.75, "the second as it goes");
    is(&passing, third, 0.25, "the third as it comes");
    Ok(())
}
