//! A dialog's entrance that grows from a stated start scale, and backwards as
//! it leaves (0.8.4 spec, K5), with the facts' values (fits.md T1 to T3) on
//! GNOME's preset, its own scale taken out, and without one.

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

/// At each moment the panel is painted at the size its spring gives, past
/// its full size at 180 ms, over the box it is laid on, which stays. Drawn as
/// the fade alone, as before, it would be at its full size at every moment.
#[gpui::test]
fn a_dialog_grows_from_its_stated_scale(cx: &mut TestAppContext) {
    let r = theme(gnome());
    let (mut cx, _) = themed(cx, &r);
    let cx = &mut cx;
    open(cx, |dialog| sample(dialog, 40.));
    let mut at = 0;
    for moment in [50, 100, 180] {
        later(cx, moment - at);
        at = moment;
        let share = sprung(505., 28., moment as f32 / 1000.);
        let laid = bounds(cx, "native-dialog-0");
        let alpha = panel_at(cx, &r, laid, 1. - 0.2 * (1. - share));
        assert!(
            alpha.is_some_and(|a| (a - share.min(1.)).abs() < 0.02),
            "{moment} ms: {alpha:?} at the share {share}"
        );
        if moment < 180 {
            assert!(
                panel_at(cx, &r, laid, 1.).is_none(),
                "{moment} ms: full size"
            );
        }
    }
    let laid = bounds(cx, "native-dialog-0");
    settle(cx);
    assert_eq!(bounds(cx, "native-dialog-0"), laid, "laid at its full size");
    assert!(panel_at(cx, &r, laid, 1.).is_some_and(|a| (a - 1.).abs() < 0.01));
    let asked = next_frame(cx);
    assert_eq!(asked, 0, "nothing moves any more");
}

/// The pointer is over the panel where it is painted: beside the smaller one
/// a press is one outside the dialog and closes it, and on the edge of one
/// past its full size it is one in the dialog, which stays. Were the pointer
/// over the box it is laid on, each would be the other.
#[gpui::test]
fn a_growing_dialog_is_pressed_where_it_is_seen(cx: &mut TestAppContext) {
    let r = theme(gnome());
    for (moment, off, stays) in [(50, 0.5, false), (50, 1.5, true), (180, 0.5, true)] {
        let mut app = cx.clone();
        let (mut cx, _) = themed(&mut app, &r);
        let cx = &mut cx;
        open(cx, |dialog| sample(dialog, 40.));
        later(cx, moment);
        let laid = bounds(cx, "native-dialog-0");
        let size = 1. - 0.2 * (1. - sprung(505., 28., moment as f32 / 1000.));
        // From the box's left edge to the painted one's, negative past it.
        let inset = f32::from(laid.size.width) * (1. - size) / 2.;
        assert!(inset.abs() > 1.5, "precondition: {inset} at {moment} ms");
        let at = point(laid.left() + px(inset * off), laid.center().y);
        cx.simulate_click(at, Modifiers::default());
        cx.run_until_parked();
        settle(cx);
        assert_eq!(
            cx.debug_bounds("native-dialog-0").is_some(),
            stays,
            "{moment} ms, {off} of {inset} into the box"
        );
    }
}

/// It leaves as it came: half way of 100 linear ms at 0.9 of its size and
/// half its opacity. Without the exit's scale it would fade at its full size.
#[gpui::test]
fn a_dialog_shrinks_as_it_leaves(cx: &mut TestAppContext) {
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
    let alpha = panel_at(cx, &r, laid, 0.9);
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

/// A scale no dialog can start from is reported at its home, and gpui-kit's
/// dialog opens in its place, as for every value the connector cannot draw.
#[test]
fn a_scale_that_is_no_scale_is_reported() {
    let mut r = theme(gnome());
    for from in [0., -1., f32::NAN, f32::INFINITY] {
        r.dialog.entrance_scale = Some(from);
        assert_eq!(
            DialogLook::of(&r).map(|_| ()),
            Err(crate::Unmapped("dialog.entrance_scale")),
            "{from}"
        );
    }
}
