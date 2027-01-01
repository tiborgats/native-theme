//! The ring round a whole slider, where the theme states one for
//! `slider.container`, and what the tests of the rings round a view's row
//! (`list_keys/row_ring.rs`, `tables_select/row_ring.rs`) and round a side
//! bar's item (`sidebar_keys/item_ring.rs`) share.

use std::sync::Arc;

use native_theme::{
    FocusIndicator, FocusKind, FocusTrigger, ListRule, PartPatch, ResolvedTheme, SidebarRule,
    SliderRule, Stroke, ThemePatch,
};

use super::*;

/// How wide the ring of [`ring_out`] is.
pub(super) const WIDE: f32 = 2.0;

/// A ring [`WIDE`] in [`OUTER`], `offset` out of its part, `sides` at the
/// left and the right where given, shown after a key.
pub(super) fn ring_out(offset: f32, sides: Option<f32>) -> Arc<FocusIndicator> {
    let mut ring = FocusIndicator::new(
        FocusKind::Ring,
        Stroke::uniform(WIDE, OUTER),
        Stroke::None,
        offset,
        None,
        Some(FocusTrigger::KeyboardOnly),
    );
    ring.offset_sides = sides;
    Arc::new(ring)
}

/// The theme's own ring in [`OUTER`] too, so that one drawn beside a part's
/// is counted.
pub(super) fn with_global_ring(r: &mut ResolvedTheme) {
    r.focus_ring = ring_out(1.0, None).as_ref().clone();
}

/// The boxes of the rings in [`OUTER`] the last frame painted, in window
/// pixels, each at its outer edge.
pub(super) fn rings(cx: &mut VisualTestContext) -> Vec<Bounds<Pixels>> {
    let colour = crate::hsla(OUTER);
    cx.update(|window, _| {
        let scale = window.scale_factor();
        scene_quads(window)
            .into_iter()
            .filter(|q| q.border_widths.top.0 > 0.0 && q.border_color == colour)
            .map(|q| {
                let b = q.bounds;
                Bounds::new(
                    point(px(b.origin.x.0 / scale), px(b.origin.y.0 / scale)),
                    gpui::size(px(b.size.width.0 / scale), px(b.size.height.0 / scale)),
                )
            })
            .collect()
    })
}

/// Whether `drawn` is `part` grown by `sides` at the left and the right and
/// by `out` above and below, as near as a device pixel lets it be.
pub(super) fn is_round(
    drawn: Bounds<Pixels>,
    part: Bounds<Pixels>,
    [out, sides]: [f32; 2],
) -> bool {
    let near = |a: Pixels, b: f32| (f32::from(a) - b).abs() < 0.6;
    near(drawn.left(), f32::from(part.left()) - sides)
        && near(drawn.right(), f32::from(part.right()) + sides)
        && near(drawn.top(), f32::from(part.top()) - out)
        && near(drawn.bottom(), f32::from(part.bottom()) + out)
}

/// The window left for another and made active again, and drawn.
pub(super) fn switch_window(cx: &mut VisualTestContext) {
    cx.deactivate_window();
    cx.run_until_parked();
    redraw(cx);
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    redraw(cx);
    redraw(cx);
}

/// The pointer moved to `at` and the wheel turned there, `down` pixels down
/// or up where it is negative.
pub(super) fn wheel(cx: &mut VisualTestContext, at: gpui::Point<Pixels>, down: f32) {
    cx.simulate_mouse_move(at, None, gpui::Modifiers::none());
    cx.simulate_event(gpui::ScrollEvent {
        position: at,
        delta: gpui::ScrollDelta::Pixels(point(px(0.), px(-down))),
        modifiers: gpui::Modifiers::none(),
        touch_phase: gpui::TouchPhase::Moved,
        source: gpui::ScrollSource::Pointer,
    });
    cx.run_until_parked();
    redraw(cx);
    redraw(cx);
}

/// `preset`'s light theme with the slider's `thumb` and `container` patched
/// where given, its own ring in [`OUTER`].
fn with_slider(
    preset: Preset,
    thumb: Option<PartPatch>,
    container: Option<PartPatch>,
) -> ResolvedTheme {
    let mut r = preset_resolved(preset, &ThemeContext::light());
    with_global_ring(&mut r);
    let rules = [
        thumb.map(|part| SliderRule::new().thumb(part)),
        container.map(|part| SliderRule::new().container(part)),
    ];
    for rule in rules.into_iter().flatten() {
        r.apply_patch(&ThemePatch::new().slider(rule));
    }
    r
}

/// A slider of one value, or of a range, 30 from the window's edges, given
/// the focus by a key in the theme `r`.
fn focused_slider<'a>(
    cx: &'a mut TestAppContext,
    r: &ResolvedTheme,
    range: bool,
) -> &'a mut VisualTestContext {
    let build: Build = Box::new(move |window, cx| {
        let state = window.use_keyed_state("slider-state", cx, |_, _| {
            let state = SliderState::new().min(0.).max(100.).step(1.);
            if range {
                state.default_value(20.0..80.0)
            } else {
                state.default_value(50.)
            }
        });
        div()
            .p(px(30.))
            .child(Slider::new(&state).w(px(140.)))
            .into_any_element()
    });
    let cx = window_with_preset_resolved(cx, r, build);
    a_key_that_moves_no_focus(cx);
    focus_next(cx);
    redraw(cx);
    cx
}

fn focus(ring: Option<Arc<FocusIndicator>>) -> PartPatch {
    PartPatch::new().focus(ring)
}

/// The one ring goes round the whole slider by its own two offsets, of one
/// value and of a range, where the theme states none for the handle and
/// where it says nothing of it. Without the container read the first draws
/// no ring and the second the theme's own round the handle.
#[gpui::test]
fn a_whole_sliders_ring_goes_round_it(cx: &mut TestAppContext) {
    let whole = || Some(focus(Some(ring_out(-2.0, Some(5.0)))));
    for (what, r) in [
        (
            "the handle states none",
            with_slider(Preset::KdeBreeze, Some(focus(None)), whole()),
        ),
        (
            "the handle states nothing",
            with_slider(Preset::Material3, None, whole()),
        ),
    ] {
        for range in [false, true] {
            let cx = focused_slider(cx, &r, range);
            let slider = bounds(cx, "native-slider");
            let drawn = rings(cx);
            assert_eq!(drawn.len(), 1, "{what}, range {range}: {drawn:?}");
            assert!(
                is_round(drawn[0], slider, [0.0, 7.0]),
                "{what}, range {range}: {drawn:?} round {slider:?}"
            );
        }
    }
}

/// A ring stated for both parts is drawn round both, and one stated for the
/// handle alone, or for neither, the theme's own, round the handle alone.
/// Without the two read apart the first draws one.
#[gpui::test]
fn a_sliders_two_rings_stand_by_themselves(cx: &mut TestAppContext) {
    let own = || Some(focus(Some(ring_out(0.0, None))));
    let whole = Some(focus(Some(ring_out(-2.0, Some(5.0)))));
    for (what, r, out, both) in [
        (
            "both",
            with_slider(Preset::KdeBreeze, own(), whole),
            2.0,
            true,
        ),
        (
            "the handle",
            with_slider(Preset::KdeBreeze, own(), None),
            2.0,
            false,
        ),
        (
            "neither",
            with_slider(Preset::Material3, None, None),
            3.0,
            false,
        ),
    ] {
        let cx = focused_slider(cx, &r, false);
        let (slider, thumb) = (
            bounds(cx, "native-slider"),
            bounds(cx, "native-slider-thumb"),
        );
        let drawn = rings(cx);
        assert_eq!(drawn.len(), 1 + usize::from(both), "{what}: {drawn:?}");
        assert!(
            drawn.iter().any(|ring| is_round(*ring, thumb, [out, out])),
            "{what}: {drawn:?} round {thumb:?}"
        );
        assert_eq!(
            drawn.iter().any(|ring| is_round(*ring, slider, [0.0, 7.0])),
            both,
            "{what}: {drawn:?} round {slider:?}"
        );
    }
}

/// A slider whose container states it has no focus look, the handle stating
/// nothing, draws no ring, the theme's own neither, which it would without
/// the container read.
#[gpui::test]
fn a_whole_slider_without_a_ring_draws_none(cx: &mut TestAppContext) {
    let r = with_slider(Preset::Material3, None, Some(focus(None)));
    let cx = focused_slider(cx, &r, false);
    assert_eq!(rings(cx).len(), 0);
}

/// A fill stated as the focus of a whole slider, of a row or of a side
/// bar's item, which none of them draws, is reported at its home; a ring is
/// not, and no preset states one that is. Without the report nothing says
/// that the control shows no focus.
#[test]
fn a_parts_focus_that_is_not_drawn_is_reported() {
    let reported = |patch: ThemePatch| {
        let mut r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
        r.apply_patch(&patch);
        crate::widgets::part_rings_unmapped(&r).map(|unmapped| unmapped.home())
    };
    for (kind, homes) in [
        (
            FocusKind::Fill,
            [
                Some("slider.container(FOCUSED).focus.kind"),
                Some("list.row(FOCUSED).focus.kind"),
                Some("sidebar.item(FOCUSED).focus.kind"),
            ],
        ),
        (FocusKind::Ring, [None; 3]),
    ] {
        let mut stated = ring_out(0.0, None).as_ref().clone();
        stated.kind = kind;
        let part = focus(Some(Arc::new(stated)));
        let slider = ThemePatch::new().slider(SliderRule::new().container(part.clone()));
        let list = ThemePatch::new().list(ListRule::new().row(part.clone()));
        let side = ThemePatch::new().sidebar(SidebarRule::new().item(part));
        assert_eq!([slider, list, side].map(reported), homes, "{kind:?}");
    }
    for preset in Preset::ALL {
        let r = preset_resolved(*preset, &ThemeContext::light());
        assert_eq!(crate::widgets::part_rings_unmapped(&r), None, "{preset:?}");
    }
}
