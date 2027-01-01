//! The popover and its arrow (0.8.4 spec, K2), with GNOME's arrow (gnome.md
//! E54) stated by a patch on a preset that states none, and without it.

use native_theme::{
    Color, Paint, PartPatch, PopoverPatch, ThemePatch, Timing, Transition, WidgetPatchMap,
};

use super::overlay::later;
use super::popover_leaves::alpha;
use super::*;

const ARROW: Color = Color::new(0.0, 0.0, 1.0, 1.0);

/// An open popover anchored by `anchor` to a trigger 80 by 30 in the middle
/// of a page of 600 by 400, with room on every side, under Adwaita, its own
/// arrow taken out, with `patch`.
fn popover_window(
    cx: &mut TestAppContext,
    patch: PopoverPatch,
    anchor: gpui::Anchor,
) -> &mut VisualTestContext {
    let patch = ThemePatch::new().widget_rules(WidgetPatchMap::new().popover(patch));
    let cx = window_with_resolved(
        cx,
        Preset::Adwaita,
        ThemeContext::light(),
        |r| {
            r.popover.arrow = native_theme::PartStyle::default();
            r.apply_patch(&patch);
        },
        Box::new(move |_, _| {
            div()
                .w(px(600.))
                .h(px(400.))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    Popover::new("p")
                        .anchor(anchor)
                        .default_open(true)
                        .trigger_with(|_, _, _| {
                            div()
                                .debug_selector(|| "trigger".into())
                                .w(px(80.))
                                .h(px(30.))
                                .into_any_element()
                        })
                        .content(|_, _, _| div().w(px(160.)).h(px(60.))),
                )
                .into_any_element()
        }),
    );
    // gpui-base's `Popup` lays its content in the frame it asks for once it
    // has the trigger's place; GPUI Fast draws the page anew for no less.
    later(cx, 0);
    cx
}

/// E54's arrow, 24 wide and 12 high, in a colour of its own here.
fn gnome_arrow() -> PopoverPatch {
    PopoverPatch::new().arrow(
        PartPatch::new()
            .fill(Paint::Solid(ARROW))
            .min_size([Some(24.), Some(12.)]),
    )
}

/// The panel stands the arrow's height from its trigger on each side, the
/// arrow between them with its tip on the trigger's edge at the trigger's
/// middle. Without the arrow's code the panel would stand 4 px away, with
/// nothing painted in the arrow's colour. Official GPUI hands no path to a
/// test; there the panel's place alone is read.
#[gpui::test]
fn a_stated_arrow_stands_between_the_panel_and_its_trigger(cx: &mut TestAppContext) {
    use gpui::Anchor;
    for anchor in [
        Anchor::TopLeft,
        Anchor::BottomCenter,
        Anchor::LeftCenter,
        Anchor::RightCenter,
    ] {
        let mut app = cx.clone();
        let cx = popover_window(&mut app, gnome_arrow(), anchor);
        let trigger = bounds(cx, "trigger");
        let panel = bounds(cx, "native-popover-panel");
        let (gap, arrow) = match anchor {
            Anchor::TopLeft => (
                panel.top() - trigger.bottom(),
                [
                    trigger.center().x - px(12.),
                    trigger.bottom(),
                    trigger.center().x + px(12.),
                    panel.top() + px(1.),
                ],
            ),
            Anchor::BottomCenter => (
                trigger.top() - panel.bottom(),
                [
                    trigger.center().x - px(12.),
                    panel.bottom() - px(1.),
                    trigger.center().x + px(12.),
                    trigger.top(),
                ],
            ),
            Anchor::LeftCenter => (
                panel.left() - trigger.right(),
                [
                    trigger.right(),
                    trigger.center().y - px(12.),
                    panel.left() + px(1.),
                    trigger.center().y + px(12.),
                ],
            ),
            _ => (
                trigger.left() - panel.right(),
                [
                    panel.right() - px(1.),
                    trigger.center().y - px(12.),
                    trigger.left(),
                    trigger.center().y + px(12.),
                ],
            ),
        };
        assert_eq!(gap, px(12.), "{anchor:?}");
        #[cfg(feature = "gpui-fast")]
        {
            let scale = cx.update(|window, _| window.scale_factor());
            let want = arrow.map(|edge| f32::from(edge) * scale);
            let got = super::toggles::paths_in(cx, crate::hsla(ARROW));
            assert_eq!(got.len(), 1, "{anchor:?}: one arrow: {got:?}");
            for (g, w) in got[0].iter().zip(want) {
                assert!(
                    (g - w).abs() <= 1.01,
                    "{anchor:?}: {got:?} against {want:?}"
                );
            }
        }
        let _ = arrow;
    }
}

/// A press on the arrow is a press on the popover and leaves it open, one
/// beside the popover closes it. With the panel alone under the pointer the
/// first would close it and reach what lies under the arrow.
#[gpui::test]
fn a_press_on_the_arrow_stays_in_the_popover(cx: &mut TestAppContext) {
    let cx = popover_window(cx, gnome_arrow(), gpui::Anchor::TopLeft);
    let trigger = bounds(cx, "trigger");
    let arrow = gpui::point(trigger.center().x, trigger.bottom() + px(8.));
    cx.simulate_click(arrow, Modifiers::default());
    redraw(cx);
    assert!(cx.debug_bounds("native-popover-panel").is_some(), "open");
    cx.simulate_click(gpui::point(px(2.), px(2.)), Modifiers::default());
    redraw(cx);
    assert!(cx.debug_bounds("native-popover-panel").is_none(), "closed");
}

/// A popover opened from inside another stands over it: a press in the inner
/// one leaves both open, Escape closes the inner one and then the outer one,
/// and a press beside both closes both. Were the inner one unknown to the
/// outer one, the press in it would be a press outside the outer one and
/// close it.
#[gpui::test]
fn a_popover_inside_a_popover_keeps_it_open(cx: &mut TestAppContext) {
    let trigger = |name: &'static str| {
        move |_: bool, _: &Window, _: &gpui::App| {
            div()
                .debug_selector(move || name.into())
                .w(px(80.))
                .h(px(30.))
                .into_any_element()
        }
    };
    let patch = ThemePatch::new().widget_rules(WidgetPatchMap::new().popover(gnome_arrow()));
    let cx = window_with_resolved(
        cx,
        Preset::Adwaita,
        ThemeContext::light(),
        |r| r.apply_patch(&patch),
        Box::new(move |_, _| {
            div()
                .w(px(600.))
                .h(px(400.))
                .child(
                    Popover::new("outer")
                        .trigger_with(trigger("outer-trigger"))
                        .content(move |_, _, _| {
                            div()
                                .debug_selector(|| "outer-content".into())
                                .w(px(160.))
                                .h(px(60.))
                                .child(
                                    Popover::new("inner")
                                        .trigger_with(trigger("inner-trigger"))
                                        .content(|_, _, _| {
                                            div()
                                                .debug_selector(|| "inner-content".into())
                                                .w(px(200.))
                                                .h(px(100.))
                                        }),
                                )
                        }),
                )
                .into_any_element()
        }),
    );
    redraw(cx);
    let open = |cx: &mut VisualTestContext| {
        later(cx, 1);
        ["outer-content", "inner-content"].map(|content| cx.debug_bounds(content).is_some())
    };
    let click = |cx: &mut VisualTestContext, at| {
        cx.simulate_click(at, Modifiers::default());
        cx.run_until_parked();
        redraw(cx);
    };
    let both = |cx: &mut VisualTestContext| {
        for name in ["outer-trigger", "inner-trigger"] {
            let at = bounds(cx, name).center();
            click(cx, at);
            later(cx, 1);
        }
        assert_eq!(open(cx), [true, true], "precondition: both open");
    };
    both(cx);
    let (inner, outer) = (bounds(cx, "inner-content"), bounds(cx, "outer-content"));
    let in_inner_alone = gpui::point(inner.right() - px(4.), inner.bottom() - px(4.));
    assert!(!outer.contains(&in_inner_alone), "precondition");
    click(cx, in_inner_alone);
    assert_eq!(open(cx), [true, true], "a press in the inner one");
    activate_key(cx, "escape");
    redraw(cx);
    assert_eq!(open(cx), [true, false], "Escape");
    activate_key(cx, "escape");
    redraw(cx);
    assert_eq!(open(cx), [false, false], "and again");

    both(cx);
    click(cx, gpui::point(px(590.), px(390.)));
    assert_eq!(open(cx), [false, false], "a press beside both");
}

/// A popover that grows from a stated size keeps its full one, panel and
/// arrow, and fades along the growth's transition, whole where that passes
/// its end; the size that is not drawn is named by its home, a full one and
/// none are not. Without the report nothing says that it does not grow.
#[gpui::test]
fn a_popovers_growth_is_named_and_faded(cx: &mut TestAppContext) {
    let spring = Transition {
        duration_ms: 333,
        delay_ms: 0,
        timing: Timing::Spring {
            mass: 1.,
            stiffness: 505.,
            damping: 28.,
        },
    };
    let grows = |scale| {
        gnome_arrow()
            .panel(PartPatch::new().transition(Some(spring)))
            .entrance_scale(scale)
    };
    let cx = popover_window(cx, grows(0.), gpui::Anchor::TopLeft);
    let [panel, host] = ["native-popover-panel", "native-popover-host"].map(|at| bounds(cx, at));
    let r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    let mut shares = Vec::new();
    for _ in 0..4 {
        later(cx, 60);
        assert_eq!(bounds(cx, "native-popover-panel"), panel, "the panel's box");
        assert_eq!(bounds(cx, "native-popover-host"), host, "the arrow's");
        shares.extend(alpha(cx, &r, panel));
    }
    assert!(
        shares.len() == 4
            && shares.first().is_some_and(|share| *share < 0.9)
            && shares.last().is_some_and(|share| *share > 0.99),
        "the fade: {shares:?}"
    );

    for (scale, named) in [(Some(0.), true), (Some(1.), false), (None, false)] {
        let mut r = r.clone();
        r.popover.entrance_scale = scale;
        let homes: Vec<_> = crate::widgets::entrance_scales_unmapped(&r)
            .iter()
            .map(crate::Unmapped::home)
            .filter(|home| home.starts_with("popover."))
            .collect();
        let want: &[&str] = if named {
            &["popover.entrance_scale"]
        } else {
            &[]
        };
        assert_eq!(homes, want, "{scale:?}");
    }
}

/// A theme that states no arrow has none: the panel stands gpui-component's
/// 0.25 rem from the trigger with no strip before it.
#[gpui::test]
fn a_silent_popover_has_no_arrow(cx: &mut TestAppContext) {
    let cx = popover_window(cx, PopoverPatch::new(), gpui::Anchor::TopLeft);
    let trigger = bounds(cx, "trigger");
    let panel = bounds(cx, "native-popover-panel");
    assert_eq!(panel.top() - trigger.bottom(), px(4.));
    assert!(cx.debug_bounds("native-popover-host").is_none(), "no strip");
}

/// A panel's stated transition of 200 ms fades it in, half drawn after 100,
/// whole after 200 and then asking for no more frames; under reduced motion
/// it is whole at once. Without the fade it would be whole at 100 too. The
/// first frame delivered is the one gpui-base's `Popup` itself asks for where
/// it is first laid out open.
#[gpui::test]
fn a_popover_fades_in_as_stated(cx: &mut TestAppContext) {
    for reduced in [false, true] {
        let mut app = cx.clone();
        app.update(|cx| cx.set_reduce_motion(reduced));
        let panel = PartPatch::new().transition(Some(Transition {
            duration_ms: 200,
            delay_ms: 0,
            timing: Timing::Linear,
        }));
        let cx = popover_window(
            &mut app,
            PopoverPatch::new().panel(panel),
            gpui::Anchor::TopLeft,
        );
        // The patch states no colour, so the panel's fill is the preset's.
        let r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
        later(cx, 0);
        let panel = bounds(cx, "native-popover-panel");
        for (ms, share) in [(100, 0.5), (101, 1.), (1, 1.)] {
            if ms > 1 {
                let asked = next_frame(cx);
                assert_eq!(asked > 0, !reduced, "reduced {reduced}, before {ms}");
                redraw(cx);
            }
            later(cx, ms);
            let want = if reduced { 1. } else { share };
            let got = alpha(cx, &r, panel);
            assert!(
                got.is_some_and(|a| (a - want).abs() < 0.01),
                "reduced {reduced}, {ms} on: {got:?} against {want}"
            );
        }
        let asked = next_frame(cx);
        assert_eq!(asked, 0, "reduced {reduced}: still");
    }
    cx.update(|cx| cx.set_reduce_motion(false));
}
