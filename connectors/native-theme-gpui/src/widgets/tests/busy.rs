//! What shows that something runs, as a theme states it (0.8.4 spec, K2): the
//! spinner's arc that grows and shrinks, its ring and its wheel of spokes,
//! and the busy bar's motion, each at a moment of the test clock moved by
//! hand, with full and with reduced motion, and without them what the same
//! theme draws. The values are the facts' (gnome.md E61, E62; windows.md E69,
//! E71; macos.md E50; fits.md M17), put on one of today's presets, none of
//! which states them.

use std::time::Duration;

use native_theme::icons::IconSet;
use native_theme::{
    ArcMotion, ArcTurns, Color, SpinnerKind, SpinnerPatch, SpinnerSpokes, ThemePatch,
    WidgetPatchMap,
};

use super::*;

const RING: Color = Color::new(0.0, 0.0, 1.0, 1.0);

/// libadwaita's arc (gnome.md E61) over a full ring.
fn gnome_arc() -> SpinnerPatch {
    SpinnerPatch::new()
        .kind(SpinnerKind::Arc)
        .arc_motion(ArcMotion::new(
            2.4,
            103.5,
            400,
            550,
            600,
            ArcTurns::TrailingEnd,
        ))
        .period_ms(1170.)
        .ring_color(RING)
}

/// WinUI's arc (windows.md E71), whose middle turns evenly.
fn windows_arc() -> SpinnerPatch {
    SpinnerPatch::new()
        .kind(SpinnerKind::Arc)
        .arc_motion(ArcMotion::new(0., 180., 1000, 1000, 0, ArcTurns::Middle))
        .period_ms(2000. / 3.)
}

/// AppKit's wheel (fits.md M17), a turn a second.
fn mac_wheel() -> SpinnerPatch {
    SpinnerPatch::new()
        .kind(SpinnerKind::Spokes)
        .spokes(SpinnerSpokes::new(
            0.308,
            0.126,
            [0.29, 0.24, 0.22, 0.16, 0.15, 0.1, 0.07, 0.03],
        ))
        .period_ms(1000.)
}

/// A spinner under Adwaita with `patch`'s changes, with Lucide's indicator
/// to draw where the theme's own is not.
fn spinner_window(cx: &mut TestAppContext, patch: SpinnerPatch) -> &mut VisualTestContext {
    window_with_resolved(
        cx,
        Preset::Adwaita,
        ThemeContext::light(),
        |r| r.apply_patch(&ThemePatch::new().widget_rules(WidgetPatchMap::new().spinner(patch))),
        Box::new(|_, _| {
            Spinner::new("s")
                .icon_set(IconSet::Lucide)
                .into_any_element()
        }),
    )
}

/// Lets `ms` pass, gives the frame asked for meanwhile and draws it; whether
/// one was asked for.
fn pass(cx: &mut VisualTestContext, ms: u64) -> bool {
    cx.executor().advance_clock(Duration::from_millis(ms));
    let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
    redraw(cx);
    asked > 0
}

/// The spinner's diameter, stroke and colour under Adwaita.
fn metrics() -> (f32, f32, gpui::Hsla) {
    let r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    let s = &r.spinner;
    (s.diameter, s.stroke_width, crate::hsla(s.color))
}

/// The box an arc from `from` to `to` degrees, clockwise from the top, with
/// round ends covers in the spinner, in device pixels: every point of its
/// middle line half the stroke wider each way.
#[cfg(feature = "gpui-fast")]
fn arc_box(cx: &mut VisualTestContext, from: f32, to: f32) -> [f32; 4] {
    let (across, stroke, _) = metrics();
    let middle = bounds(cx, "native-spinner").center();
    let scale = cx.update(|window, _| window.scale_factor());
    let radius = (across - stroke) / 2.;
    let half = stroke / 2.;
    let mut all = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
    for step in 0..=1000 {
        let angle = (from + (to - from) * step as f32 / 1000.).to_radians();
        let x = f32::from(middle.x) + radius * angle.sin();
        let y = f32::from(middle.y) - radius * angle.cos();
        all = [
            all[0].min(x - half),
            all[1].min(y - half),
            all[2].max(x + half),
            all[3].max(y + half),
        ];
    }
    all.map(|edge| edge * scale)
}

/// The one path painted in the spinner's colour is the arc from `from` to
/// `to`. Official GPUI hands no path to a test.
fn assert_arc(cx: &mut VisualTestContext, [from, to]: [f32; 2], what: &str) {
    #[cfg(feature = "gpui-fast")]
    {
        let (_, _, colour) = metrics();
        let want = arc_box(cx, from, to);
        let got = super::toggles::paths_in(cx, colour);
        assert_eq!(got.len(), 1, "{what}: {got:?}");
        for (g, w) in got[0].iter().zip(want) {
            assert!((g - w).abs() < 0.6, "{what}: {got:?} against {want:?}");
        }
    }
    let _ = (cx, from, to, what);
}

/// GNOME's arc grows from 2.4 to 103.5 degrees in 400 ms, shrinks in 550 and
/// rests 600 while its trailing end turns a turn in 1170 ms, over the whole
/// ring the theme states. Without the fields read Lucide's indicator is
/// drawn and no ring.
#[gpui::test]
fn a_stated_arc_grows_shrinks_and_turns_over_its_ring(cx: &mut TestAppContext) {
    let (across, stroke, _) = metrics();
    let cx = spinner_window(cx, gnome_arc());
    assert!(cx.debug_bounds("native-spinner-indicator").is_none());
    let arc = bounds(cx, "native-spinner-arc");
    assert_eq!(arc.size, gpui::size(px(across), px(across)));
    let ring = cx.update(|window, _| {
        scene_quads(window)
            .into_iter()
            .find(|q| q.border_color == crate::hsla(RING))
    });
    let scale = cx.update(|window, _| window.scale_factor());
    assert_eq!(
        ring.map(|q| (q.bounds, q.border_widths.top.0)),
        Some((arc.scale(scale), stroke * scale)),
        "the ring"
    );
    assert_arc(cx, [0., 2.4], "as it starts");
    let turned = |ms: f32| ms / 1170. * 360.;
    let mut at = 0;
    for (ms, length) in [
        (200, (2.4 + 103.5) / 2.),
        (400, 103.5),
        (675, (2.4 + 103.5) / 2.),
        (950, 2.4),
        (1300, 2.4),
        (1950, 103.5),
    ] {
        assert!(pass(cx, ms - at), "{ms} ms: it asked for its next frame");
        at = ms;
        let from = turned(ms as f32);
        assert_arc(cx, [from, from + length], &format!("{ms} ms"));
    }
}

/// The middle of WinUI's arc turns evenly, a turn in two thirds of a second,
/// while the arc grows from nothing to the half ring in a second.
#[gpui::test]
fn the_middle_of_an_arc_turns_evenly_where_the_theme_says_so(cx: &mut TestAppContext) {
    let cx = spinner_window(cx, windows_arc());
    for (step, ms, length) in [(250, 250., 45.), (250, 500., 90.), (500, 1000., 180.)] {
        assert!(pass(cx, step));
        let middle = ms / (2000. / 3.) * 360.;
        assert_arc(
            cx,
            [middle - length / 2., middle + length / 2.],
            &format!("{ms} ms"),
        );
    }
}

/// Under reduced motion an arc stands still, seen, where it is longest, and
/// asks for no frame; where the theme states that it ignores the preference
/// (gnome.md E74) it turns on. Without the clock of its own gpui holds it.
#[gpui::test]
fn an_arc_is_still_under_reduced_motion_unless_the_theme_says_otherwise(cx: &mut TestAppContext) {
    for ignores in [false, true] {
        let mut app = cx.clone();
        let cx = spinner_window(&mut app, windows_arc().ignores_motion(ignores));
        cx.update(|window, cx| {
            cx.set_reduce_motion(true);
            window.refresh();
        });
        redraw(cx);
        pass(cx, 0);
        if ignores {
            assert!(pass(cx, 1000), "it asks for its next frame");
            assert_arc(cx, [450., 630.], "1000 ms: it turns on");
            assert!(pass(cx, 500));
            assert_arc(cx, [765., 855.], "1500 ms");
        } else {
            for _ in 0..3 {
                assert!(!pass(cx, 300), "no frame is asked for");
                assert_arc(cx, [450., 630.], "still where it is longest");
            }
        }
    }
}

/// A wheel of spokes in place of the icon set's indicator: eight, each in the
/// spinner's colour at its own opacity, the strongest at the top, a quarter
/// turn further after a quarter of the period; under reduced motion as it
/// starts.
#[gpui::test]
fn a_stated_wheel_of_spokes_turns(cx: &mut TestAppContext) {
    let (across, ..) = metrics();
    for reduced in [false, true] {
        let mut app = cx.clone();
        let cx = spinner_window(&mut app, mac_wheel());
        cx.update(|window, cx| {
            cx.set_reduce_motion(reduced);
            window.refresh();
        });
        redraw(cx);
        pass(cx, 0);
        assert!(cx.debug_bounds("native-spinner-indicator").is_none());
        let wheel = bounds(cx, "native-spinner-wheel");
        assert_eq!(wheel.size, gpui::size(px(across), px(across)));
        for quarter in 0..3 {
            if quarter > 0 {
                assert_eq!(pass(cx, 250), !reduced, "its next frame");
            }
            #[cfg(feature = "gpui-fast")]
            {
                let (_, _, colour) = metrics();
                let middle = wheel.center();
                let scale = cx.update(|window, _| window.scale_factor());
                let way = |[l, t, r, b]: [f32; 4]| {
                    let x = (l + r) / 2. / scale - f32::from(middle.x);
                    let y = (t + b) / 2. / scale - f32::from(middle.y);
                    x.atan2(-y).to_degrees().rem_euclid(360.)
                };
                let turned = if reduced { 0. } else { 90. * quarter as f32 };
                for (ix, opacity) in [0.29, 0.24, 0.22, 0.16, 0.15, 0.1, 0.07, 0.03]
                    .into_iter()
                    .enumerate()
                {
                    let spoke = super::toggles::paths_in(cx, colour.opacity(opacity));
                    assert_eq!(spoke.len(), 1, "spoke {ix}: {spoke:?}");
                    let want = (turned - 45. * ix as f32).rem_euclid(360.);
                    let off = (way(spoke[0]) - want).rem_euclid(360.);
                    assert!(off.min(360. - off) < 4., "spoke {ix}: {off} off {want}");
                }
            }
        }
    }
}

/// A theme that states none of it draws what it drew: the icon set's
/// indicator, no ring and no wheel, still under reduced motion.
#[cfg(feature = "lucide-icons")]
#[gpui::test]
fn a_silent_theme_keeps_the_icon_sets_indicator(cx: &mut TestAppContext) {
    let cx = spinner_window(cx, SpinnerPatch::new());
    for reduced in [false, true] {
        cx.update(|window, cx| {
            cx.set_reduce_motion(reduced);
            window.refresh();
        });
        redraw(cx);
        pass(cx, 0);
        bounds(cx, "native-spinner-indicator");
        for own in [
            "native-spinner-ring",
            "native-spinner-wheel",
            "native-spinner-arc",
        ] {
            assert!(cx.debug_bounds(own).is_none(), "{own}");
        }
        assert_eq!(pass(cx, 100), !reduced, "its next frame");
    }
}

/// An icon set's indicator goes on under reduced motion where the theme
/// states that the spinner ignores it, and not where it states nothing.
#[cfg(feature = "lucide-icons")]
#[gpui::test]
fn an_indicator_goes_on_under_reduced_motion_where_the_theme_says_so(cx: &mut TestAppContext) {
    for ignores in [false, true] {
        let mut app = cx.clone();
        let cx = spinner_window(&mut app, SpinnerPatch::new().ignores_motion(ignores));
        cx.update(|window, cx| {
            cx.set_reduce_motion(true);
            window.refresh();
        });
        redraw(cx);
        pass(cx, 0);
        bounds(cx, "native-spinner-indicator");
        assert_eq!(pass(cx, 100), ignores, "its next frame");
        assert_eq!(pass(cx, 100), ignores, "and the one after");
    }
}
