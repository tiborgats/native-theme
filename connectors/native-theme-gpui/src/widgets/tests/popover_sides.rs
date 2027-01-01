//! Which side of its trigger a popover opens on, and its arrow with it, at
//! the edges of a window of 600 by 400.

use gpui::Anchor;
use native_theme::{
    Color, Paint, PartPatch, PopoverPatch, ResolvedTheme, ThemePatch, Timing, Transition,
};

use super::overlay::{later, settle, shown};
use super::*;

const PANEL: &str = "native-popover-panel";
const ARROW: Color = Color::new(0.0, 0.0, 1.0, 1.0);

/// Adwaita with GNOME's arrow (gnome.md E54), 24 by 12, in a colour of its
/// own, and a way out of 200 ms.
fn pointing() -> ResolvedTheme {
    let arrow = PartPatch::new()
        .fill(Paint::Solid(ARROW))
        .min_size([Some(24.), Some(12.)]);
    let out = Transition {
        duration_ms: 200,
        delay_ms: 0,
        timing: Timing::Linear,
    };
    let patch = PopoverPatch::new().arrow(arrow).exit_transition(out);
    let mut r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    r.apply_patch(
        &ThemePatch::new().widget_rules(native_theme::WidgetPatchMap::new().popover(patch)),
    );
    r
}

/// A closed popover of `anchor` under `r`, its trigger 80 by 30 with its top
/// left corner `at`, its content 160 wide and `high` high.
fn popover_at<'a>(
    cx: &'a mut TestAppContext,
    r: &ResolvedTheme,
    anchor: Anchor,
    at: [f32; 2],
    high: f32,
) -> &'a mut VisualTestContext {
    cx.update(|cx| gpui_base::set_popups_beyond_window(false, cx));
    let cx = window_with_preset_resolved(
        cx,
        r,
        Box::new(move |_, _| {
            div()
                .relative()
                .w(px(600.))
                .h(px(400.))
                .child(
                    div().absolute().left(px(at[0])).top(px(at[1])).child(
                        Popover::new("p")
                            .anchor(anchor)
                            .trigger_with(|_, _, _| {
                                div()
                                    .debug_selector(|| "trigger".into())
                                    .w(px(80.))
                                    .h(px(30.))
                                    .into_any_element()
                            })
                            .content(move |_, _, _| div().w(px(160.)).h(px(high))),
                    ),
                )
                .into_any_element()
        }),
    );
    cx.simulate_resize(gpui::size(px(600.), px(400.)));
    settle(cx);
    cx
}

/// A press on the trigger and the frame after it.
fn press_trigger(cx: &mut VisualTestContext) {
    let trigger = bounds(cx, "trigger").center();
    cx.simulate_click(trigger, Modifiers::default());
    redraw(cx);
}

/// How far the panel stands from its trigger on `side` of it.
fn gap(cx: &mut VisualTestContext, side: gpui_base::Placement) -> Pixels {
    let (panel, trigger) = (bounds(cx, PANEL), bounds(cx, "trigger"));
    match side {
        gpui_base::Placement::Top => trigger.top() - panel.bottom(),
        gpui_base::Placement::Bottom => panel.top() - trigger.bottom(),
        gpui_base::Placement::Left => trigger.left() - panel.right(),
        gpui_base::Placement::Right => panel.left() - trigger.right(),
    }
}

/// The boxes of the arrows painted, in logical pixels. Official GPUI hands
/// no path to a test.
#[cfg(feature = "gpui-fast")]
fn arrows(cx: &mut VisualTestContext) -> Vec<[f32; 4]> {
    let scale = cx.update(|window, _| window.scale_factor());
    super::toggles::paths_in(cx, crate::hsla(ARROW))
        .into_iter()
        .map(|path| path.map(|edge| edge / scale))
        .collect()
}

/// A panel without room under, over or beside its trigger opens on the other
/// side, with its arrow there, is never seen on the wrong one, asks for no
/// more frames, and leaves where it stood. Pushed back into the window alone,
/// it would lie over its trigger with an arrow that points at nothing.
#[gpui::test]
fn a_popover_opens_on_the_side_that_has_room(cx: &mut TestAppContext) {
    use gpui_base::Placement;
    for (anchor, at, side) in [
        (Anchor::TopLeft, [200., 360.], Placement::Top),
        (Anchor::BottomCenter, [200., 10.], Placement::Bottom),
        (Anchor::LeftCenter, [510., 180.], Placement::Left),
        (Anchor::RightCenter, [10., 180.], Placement::Right),
    ] {
        let mut app = cx.clone();
        let cx = popover_at(&mut app, &pointing(), anchor, at, 60.);
        press_trigger(cx);
        for frame in 0..4 {
            if shown(cx, PANEL) {
                assert_eq!(gap(cx, side), px(12.), "{anchor:?}, frame {frame}");
            }
            later(cx, 1);
        }
        assert!(shown(cx, PANEL), "{anchor:?}: open");
        let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
        assert_eq!(asked, 0, "{anchor:?}: still");
        #[cfg(feature = "gpui-fast")]
        {
            let trigger = bounds(cx, "trigger");
            // The left top of its box, its foot 1 over the panel.
            let tip = match side {
                Placement::Top => [trigger.center().x - px(12.), trigger.top() - px(13.)],
                Placement::Bottom => [trigger.center().x - px(12.), trigger.bottom()],
                Placement::Left => [trigger.left() - px(13.), trigger.center().y - px(12.)],
                Placement::Right => [trigger.right(), trigger.center().y - px(12.)],
            };
            let got = arrows(cx);
            assert_eq!(got.len(), 1, "{anchor:?}: one arrow: {got:?}");
            for (g, w) in got[0].iter().zip(tip) {
                assert!((g - f32::from(w)).abs() <= 1.01, "{anchor:?}: {got:?}");
            }
        }
        let panel = bounds(cx, PANEL);
        activate_key(cx, "escape");
        redraw(cx);
        later(cx, 100);
        assert_eq!(bounds(cx, PANEL), panel, "{anchor:?}: leaving");
    }
}

/// From right to left a popover hangs from its trigger's right end, and one
/// beside it stands on the left of it, its arrow with it. Mirrored twice, or
/// not at all, each would lie where it does from left to right, or the arrow
/// on the edge away from the trigger.
#[gpui::test]
fn a_popover_is_mirrored_from_right_to_left(cx: &mut TestAppContext) {
    use gpui_base::Placement;
    for (anchor, side) in [
        (Anchor::TopLeft, Placement::Bottom),
        (Anchor::LeftCenter, Placement::Left),
        (Anchor::RightCenter, Placement::Right),
    ] {
        let mut app = cx.clone();
        app.update(|cx| gpui_base::LayoutDirection::Rtl.set_global(cx));
        let cx = popover_at(&mut app, &pointing(), anchor, [260., 180.], 60.);
        press_trigger(cx);
        settle(cx);
        assert_eq!(gap(cx, side), px(12.), "{anchor:?}");
        let (panel, trigger) = (bounds(cx, PANEL), bounds(cx, "trigger"));
        if side == Placement::Bottom {
            assert_eq!(panel.right(), trigger.right(), "its right ends meet");
        }
        #[cfg(feature = "gpui-fast")]
        {
            let got = arrows(cx);
            assert_eq!(got.len(), 1, "{anchor:?}: one arrow: {got:?}");
            let [left, top, right, bottom] = got[0].map(px);
            let off = match side {
                Placement::Left => right - trigger.left(),
                Placement::Right => left - trigger.right(),
                Placement::Top => bottom - trigger.top(),
                Placement::Bottom => top - trigger.bottom(),
            };
            assert!(off.abs() <= px(1.01), "{anchor:?}: its tip: {got:?}");
        }
    }
    cx.update(|cx| gpui_base::LayoutDirection::Ltr.set_global(cx));
}

/// An open popover whose trigger moves to where its side has no room goes to
/// the other and is seen in every frame on the way. Left out of each frame
/// that finds it on the wrong side, as one that opens is, it would be gone
/// for one.
#[gpui::test]
fn an_open_popover_turns_without_a_blank_frame(cx: &mut TestAppContext) {
    use gpui_base::Placement;
    cx.update(|cx| gpui_base::set_popups_beyond_window(false, cx));
    let top = Rc::new(Cell::new(10.));
    let at = top.clone();
    let cx = window_with_preset_resolved(
        cx,
        &pointing(),
        Box::new(move |_, _| {
            let popover = Popover::new("p")
                .open(true)
                .trigger_with(|_, _, _| {
                    div()
                        .debug_selector(|| "trigger".into())
                        .w(px(80.))
                        .h(px(30.))
                        .into_any_element()
                })
                .content(|_, _, _| div().w(px(160.)).h(px(60.)));
            div()
                .relative()
                .w(px(600.))
                .h(px(400.))
                .child(div().absolute().top(px(at.get())).child(popover))
                .into_any_element()
        }),
    );
    cx.simulate_resize(gpui::size(px(600.), px(400.)));
    settle(cx);
    assert_eq!(gap(cx, Placement::Bottom), px(12.), "under it");
    top.set(360.);
    repaint(cx);
    for frame in 0..3 {
        assert!(shown(cx, PANEL), "frame {frame}: blank");
        later(cx, 1);
    }
    assert_eq!(gap(cx, Placement::Top), px(12.), "over it");
}

/// A panel with room on neither side stays on its own, pushed back into the
/// window over the trigger, and has no arrow: one drawn at its edge would
/// point away from the trigger it covers.
#[gpui::test]
fn a_popover_over_its_trigger_has_no_arrow(cx: &mut TestAppContext) {
    let cx = popover_at(cx, &pointing(), Anchor::TopLeft, [200., 185.], 200.);
    press_trigger(cx);
    settle(cx);
    let (panel, trigger) = (bounds(cx, PANEL), bounds(cx, "trigger"));
    assert!(
        panel.top() < trigger.bottom() && panel.bottom() > trigger.top(),
        "precondition: {panel:?} over {trigger:?}"
    );
    #[cfg(feature = "gpui-fast")]
    assert_eq!(arrows(cx), Vec::<[f32; 4]>::new(), "no arrow");
}
