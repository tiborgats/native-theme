//! How a dialog comes and goes: one that grows from a stated start scale,
//! which gpui cannot draw with its text (README, Limits), by its fade, with
//! the facts' values (fits.md T1 to T3) on GNOME's preset, its own scale
//! taken out, and without one; and an opacity of its own transition.

use native_theme::{
    DialogEntranceStyle, DialogPatch, ResolvedTheme, ThemePatch, Timing, Transition, WidgetPatchMap,
};

use super::overlay::{fills, later, open, sample, settle, themed};
use super::*;

fn over(duration_ms: u32, timing: Timing) -> Transition {
    Transition {
        duration_ms,
        delay_ms: 0,
        timing,
    }
}

/// GNOME's dialog (fits.md T2): a spring from 0.8 of its size.
fn gnome() -> DialogPatch {
    DialogPatch::new()
        .entrance(DialogEntranceStyle::ScaleFade)
        .entrance_scale(0.8)
        .entrance_transition(over(
            333,
            Timing::Spring {
                mass: 1.,
                stiffness: 505.,
                damping: 28.,
            },
        ))
}

fn theme(patch: DialogPatch) -> ResolvedTheme {
    let patch = ThemePatch::new().widget_rules(WidgetPatchMap::new().dialog(patch));
    let mut r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    r.dialog.entrance_scale = None;
    r.apply_patch(&patch);
    r
}

/// The alpha of the panel's fill painted on `b` at `size` about its middle,
/// as a part of its own alpha, `None` where none is painted there.
fn panel_at(
    cx: &mut VisualTestContext,
    r: &ResolvedTheme,
    b: Bounds<Pixels>,
    size: f32,
) -> Option<f32> {
    let fill = crate::fill(&r.dialog.panel, "dialog.panel.fill").ok()?;
    let want = [b.size.width, b.size.height].map(|side| f32::from(side) * size);
    fills(cx)
        .into_iter()
        .rfind(|(q, colour)| {
            let off = [q.center().x - b.center().x, q.center().y - b.center().y].map(f32::from);
            let sides = [q.size.width, q.size.height].map(f32::from);
            (colour.l - fill.l).abs() < 0.01
                && off.iter().all(|d| d.abs() <= 0.6)
                && sides.iter().zip(want).all(|(s, w)| (s - w).abs() <= 1.1)
        })
        .map(|(_, colour)| colour.a / fill.a)
}

/// How far a spring let go at 0 has come after `seconds`, worked out here
/// from its equation.
fn sprung(stiffness: f32, damping: f32, seconds: f32) -> f32 {
    let decay = damping / 2.;
    let turn = (stiffness - decay * decay).sqrt();
    let t = turn * seconds;
    1. - (-decay * seconds).exp() * (t.cos() + decay / turn * t.sin())
}

/// A dialog that grows from a stated scale keeps its full size, as gpui
/// cannot scale it with its text, and fades along the growth's spring, held
/// at 1 where that passes it. Painted at its scale it cut its own text off at
/// the smaller box.
#[gpui::test]
fn a_dialog_that_grows_fades_at_its_full_size(cx: &mut TestAppContext) {
    let r = theme(gnome());
    let (mut cx, _) = themed(cx, &r);
    let cx = &mut cx;
    open(cx, |dialog| sample(dialog, 40.));
    let laid = bounds(cx, "native-dialog-0");
    let mut at = 0;
    for moment in [50, 100, 180] {
        later(cx, moment - at);
        at = moment;
        let share = sprung(505., 28., moment as f32 / 1000.);
        assert_eq!(bounds(cx, "native-dialog-0"), laid, "{moment} ms: its box");
        let alpha = panel_at(cx, &r, laid, 1.);
        assert!(
            alpha.is_some_and(|a| (a - share.min(1.)).abs() < 0.02),
            "{moment} ms: {alpha:?} at the share {share}"
        );
    }
    settle(cx);
    assert!(panel_at(cx, &r, laid, 1.).is_some_and(|a| (a - 1.).abs() < 0.01));
    let asked = next_frame(cx);
    assert_eq!(asked, 0, "nothing moves any more");
}

/// The pointer is over the dialog where it is at rest from its first frame
/// on: a press just inside that box keeps it, one just outside closes it.
/// Were it over a smaller one on the way in, the first closed it too.
#[gpui::test]
fn a_dialog_on_its_way_in_is_pressed_where_it_is_at_rest(cx: &mut TestAppContext) {
    let r = theme(gnome());
    for (off, stays) in [(2., true), (-2., false)] {
        let mut app = cx.clone();
        let (mut cx, _) = themed(&mut app, &r);
        let cx = &mut cx;
        open(cx, |dialog| sample(dialog, 40.));
        later(cx, 50);
        let laid = bounds(cx, "native-dialog-0");
        let at = point(laid.left() + px(off), laid.center().y);
        cx.simulate_click(at, Modifiers::default());
        cx.run_until_parked();
        settle(cx);
        let there = cx.debug_bounds("native-dialog-0").is_some();
        assert_eq!(there, stays, "{off} into the box");
    }
}

/// It leaves as it came: half way of 100 linear ms at its full size and half
/// its opacity.
#[gpui::test]
fn a_dialog_that_shrinks_fades_as_it_leaves(cx: &mut TestAppContext) {
    let r = theme(gnome().exit_transition(over(100, Timing::Linear)));
    let (mut cx, _) = themed(cx, &r);
    let cx = &mut cx;
    open(cx, |dialog| sample(dialog, 40.));
    settle(cx);
    cx.update(close_dialog);
    cx.run_until_parked();
    redraw(cx);
    later(cx, 50);
    let laid = bounds(cx, "native-dialog-0");
    let alpha = panel_at(cx, &r, laid, 1.);
    assert!(alpha.is_some_and(|a| (a - 0.5).abs() < 0.02), "{alpha:?}");
    later(cx, 50);
    later(cx, 1);
    assert!(cx.debug_bounds("native-dialog-0").is_none(), "gone");
}

/// The opacity comes over a transition of its own where the theme states one,
/// at its end while the entrance is still on its way, and goes over the
/// exit's; one of 0 ms is whole in the first frame. Over the entrance's it
/// was a quarter and a half at these moments, and 0 in that frame.
#[gpui::test]
fn a_dialogs_opacity_comes_over_its_own_transition(cx: &mut TestAppContext) {
    let entrance = |fade| {
        DialogPatch::new()
            .entrance(DialogEntranceStyle::Fade)
            .entrance_transition(over(200, Timing::Linear))
            .entrance_fade_transition(over(fade, Timing::Linear))
            .exit_transition(over(100, Timing::Linear))
    };
    let drawn = |cx: &mut VisualTestContext, r: &ResolvedTheme| {
        let laid = bounds(cx, "native-dialog-0");
        panel_at(cx, r, laid, 1.).unwrap_or_default()
    };
    let r = theme(entrance(100));
    let (mut window, _) = themed(cx, &r);
    let window = &mut window;
    open(window, |dialog| sample(dialog, 40.));
    for (moment, want) in [(50, 0.5), (100, 1.)] {
        later(window, 50);
        let alpha = drawn(window, &r);
        assert!((alpha - want).abs() < 0.02, "{moment} ms: {alpha}");
    }
    settle(window);
    window.update(close_dialog);
    window.run_until_parked();
    redraw(window);
    later(window, 50);
    let alpha = drawn(window, &r);
    assert!((alpha - 0.5).abs() < 0.02, "half way out: {alpha}");
    later(window, 50);
    later(window, 1);
    assert!(window.debug_bounds("native-dialog-0").is_none(), "gone");

    let r = theme(entrance(0));
    let (mut window, _) = themed(cx, &r);
    let window = &mut window;
    open(window, |dialog| sample(dialog, 40.));
    let alpha = drawn(window, &r);
    assert!((alpha - 1.).abs() < 0.01, "at once: {alpha}");
}

/// Closed on its way in, a dialog whose opacity is ahead of its growth goes
/// on from what is drawn of it, and is there until nothing of it is. Taken
/// away with its growth's end it vanished at part of its opacity.
#[gpui::test]
fn a_dialog_closed_on_its_way_in_fades_to_its_end(cx: &mut TestAppContext) {
    let r = theme(
        DialogPatch::new()
            .entrance(DialogEntranceStyle::Fade)
            .entrance_transition(over(200, Timing::Linear))
            .entrance_fade_transition(over(100, Timing::Linear))
            .exit_transition(over(100, Timing::Linear)),
    );
    let (mut cx, _) = themed(cx, &r);
    let cx = &mut cx;
    open(cx, |dialog| sample(dialog, 40.));
    later(cx, 50);
    let drawn = |cx: &mut VisualTestContext| {
        let laid = bounds(cx, "native-dialog-0");
        panel_at(cx, &r, laid, 1.).unwrap_or_default()
    };
    let before = drawn(cx);
    cx.update(close_dialog);
    cx.run_until_parked();
    redraw(cx);
    let turned = drawn(cx);
    assert!((turned - before).abs() < 0.02, "{before}, then {turned}");
    let mut last = turned;
    for _ in 0..40 {
        later(cx, 5);
        if cx.debug_bounds("native-dialog-0").is_none() {
            break;
        }
        last = drawn(cx);
    }
    assert!(cx.debug_bounds("native-dialog-0").is_none(), "gone");
    assert!(last < 0.1, "gone from {last} of its opacity");
}

/// Under reduced motion the dialog stands at its full size at once and asks
/// for no frame.
#[gpui::test]
fn a_growing_dialog_is_there_at_once_under_reduced_motion(cx: &mut TestAppContext) {
    let r = theme(gnome());
    let (mut cx, _) = themed(cx, &r);
    let cx = &mut cx;
    cx.update(|_, cx| cx.set_reduce_motion(true));
    open(cx, |dialog| sample(dialog, 40.));
    let laid = bounds(cx, "native-dialog-0");
    assert!(panel_at(cx, &r, laid, 1.).is_some_and(|a| (a - 1.).abs() < 0.01));
    later(cx, 1);
    let asked = next_frame(cx);
    assert_eq!(asked, 0, "nothing moves");
}

/// A theme that names the entrance and states no scale fades the dialog at
/// its full size, as before.
#[gpui::test]
fn a_dialog_without_a_scale_fades_at_its_full_size(cx: &mut TestAppContext) {
    let silent = DialogPatch::new()
        .entrance(DialogEntranceStyle::ScaleFade)
        .entrance_transition(over(200, Timing::Linear));
    let r = theme(silent);
    assert_eq!(r.dialog.entrance_scale, None, "precondition");
    let (mut cx, _) = themed(cx, &r);
    let cx = &mut cx;
    open(cx, |dialog| sample(dialog, 40.));
    later(cx, 100);
    let laid = bounds(cx, "native-dialog-0");
    let alpha = panel_at(cx, &r, laid, 1.);
    assert!(alpha.is_some_and(|a| (a - 0.5).abs() < 0.02), "{alpha:?}");
}

/// The scale a dialog does not grow from is named by its home, one that is
/// no scale too, and the theme's dialog opens all the same; a full one, none
/// and one beside another entrance, which no dialog reads, are not named.
#[test]
fn a_dialogs_growth_is_named() {
    let (grows, fades) = (DialogEntranceStyle::ScaleFade, DialogEntranceStyle::Fade);
    for (entrance, scale, named) in [
        (grows, Some(0.8), true),
        (grows, Some(0.), true),
        (grows, Some(f32::NAN), true),
        (grows, Some(1.), false),
        (grows, None, false),
        (fades, Some(0.8), false),
    ] {
        let mut r = theme(gnome());
        r.dialog.entrance = Some(entrance);
        r.dialog.entrance_scale = scale;
        let homes: Vec<_> = crate::widgets::entrance_scales_unmapped(&r)
            .iter()
            .map(crate::Unmapped::home)
            .filter(|home| home.starts_with("dialog."))
            .collect();
        let want: &[&str] = if named {
            &["dialog.entrance_scale"]
        } else {
            &[]
        };
        assert_eq!(homes, want, "{entrance:?} {scale:?}");
        assert!(DialogLook::of(&r).is_ok(), "{entrance:?} {scale:?}");
    }
}
