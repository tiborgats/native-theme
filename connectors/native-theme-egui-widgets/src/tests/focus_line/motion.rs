//! A focus line that comes and goes along the transitions the focus states
//! (`FocusIndicator::transition`, its `exit_transition`).

use super::*;

use native_theme_egui::Note;
use native_theme_egui::native_theme::{
    CheckboxRule, Color, FocusIndicator, FocusKind, FocusTrigger, PartPatch, Stroke, ThemePatch,
    Timing, Transition,
};

/// kde-breeze whose check boxes have a magenta focus line that comes by `timing` in 200 ms and
/// goes so in `goes`.
fn lined(timing: Timing, goes: Option<u32>) -> NtTheme {
    let mut line = FocusIndicator::new(
        FocusKind::Underline,
        Stroke::uniform(1.0, Color::new(1.0, 0.0, 1.0, 1.0)),
        Stroke::None,
        2.0,
        None,
        Some(FocusTrigger::Always),
    );
    let over = |duration_ms| Transition {
        duration_ms,
        delay_ms: 0,
        timing,
    };
    line.transition = Some(over(200));
    line.exit_transition = goes.map(over);
    let part = PartPatch::new().focus(Some(std::sync::Arc::new(line)));
    NtTheme::preset(Preset::KdeBreeze).with_patch(
        ThemePatch::new().checkbox(CheckboxRule::new().states(S::FOCUSED).container(part)),
    )
}

/// The line comes in the focus' own 200 ms, past the 100 ms of the container's fade, and goes in
/// the 400 ms it states for that, at once where it states 0 ms or none. Without the code it is
/// whole at 100 ms, and goes in the 200 ms it came in.
#[test]
fn a_focus_line_goes_by_the_transitions_of_the_focus() -> TestResult {
    let colour = egui::Color32::from_rgb(255, 0, 255);
    for (goes, left) in [
        (Some(400), [223, 191, 159, 128]),
        (Some(0), [0; 4]),
        (None, [0; 4]),
    ] {
        let mut scene = Scene::new(&lined(Timing::Linear, goes), labelled(false));
        scene.ctx.set_pixels_per_point(2.0);
        let _ = scene.at(-500.0, vec![]);
        let mut alpha = |ms: f64, events| {
            let (out, _) = scene.at(ms, events);
            lines(&out, colour).first().map_or(0, |(_, fill)| fill.a())
        };
        for (at, event, ends) in [
            (0.0, egui::Key::Tab, [64, 128, 191, 255]),
            (1000.0, egui::Key::Escape, left),
        ] {
            let _ = alpha(at, key(event));
            for (ms, want) in [50.0, 100.0, 150.0, 200.0].into_iter().zip(ends) {
                let drawn = alpha(at + ms, vec![]);
                assert!(
                    drawn.abs_diff(want) <= 2,
                    "{goes:?}, {event:?} {ms}: {drawn}"
                );
            }
        }
    }
    Ok(())
}

/// A line's transition of which no curve can be drawn is noted at its home, and the line goes by
/// the container's fades. Without the note nothing says so.
#[test]
fn a_focus_lines_undrawable_transition_is_noted() {
    let r = light(&lined(Timing::CubicBezier(1.5, 0.0, 0.5, 1.0), Some(200)));
    let notes = crate::fills_unmapped(&r);
    for home in [
        "checkbox.container(FOCUSED).focus.transition",
        "checkbox.container(FOCUSED).focus.exit_transition",
        "checkbox.container(FOCUS_VISIBLE).focus.transition",
        "checkbox.container(FOCUS_VISIBLE).focus.exit_transition",
    ] {
        assert!(notes.contains(&Note::unmapped(home)), "{home}: {notes:?}");
    }
    let mut stock = Vec::new();
    crate::focus_line::noted(&light(&NtTheme::preset(Preset::KdeBreeze)), &mut stock);
    assert_eq!(stock, vec![], "kde-breeze states none");
}
