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
    rings_in(cx, crate::hsla(OUTER))
}

/// [`rings`] of a ring in `colour`.
fn rings_in(cx: &mut VisualTestContext, colour: gpui::Hsla) -> Vec<Bounds<Pixels>> {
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

/// The ring `part` states as its own focus, which it must state.
pub(super) fn own_ring(part: &native_theme::PartStyle) -> FocusRing {
    let stated = part.focus.as_deref().expect("the part states a ring");
    FocusRing::indicator(stated, &RingHomes::GLOBAL)
        .ok()
        .flatten()
        .expect("a ring the controls draw")
}

/// How far out of its part the outer edge of `ring` lies, above and below
/// and at the sides, as [`is_round`] takes it.
pub(super) fn reach(ring: &FocusRing) -> [f32; 2] {
    [ring.offset + ring.width, ring.sides + ring.width]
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
    focused_slider_along(cx, r, range, gpui::Axis::Horizontal)
}

/// [`focused_slider`], 140 long along `axis`.
fn focused_slider_along<'a>(
    cx: &'a mut TestAppContext,
    r: &ResolvedTheme,
    range: bool,
    axis: gpui::Axis,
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
        let slider = Slider::new(&state).axis(axis);
        div()
            .p(px(30.))
            .child(match axis {
                gpui::Axis::Horizontal => slider.w(px(140.)),
                gpui::Axis::Vertical => slider.h(px(140.)),
            })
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

/// Windows' own slider, nothing of its theme changed: one ring, round the
/// whole control by the two offsets the preset states, and both its lines
/// clear of the handle, lying flat and upright. In a box as thick as the
/// handle alone the lines would cross it.
#[gpui::test]
fn windows_own_ring_goes_round_the_slider_and_clear_of_its_handle(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::Windows11, &ThemeContext::light());
    for (axis, orientation) in [
        (
            gpui::Axis::Horizontal,
            native_theme::Orientation::Horizontal,
        ),
        (gpui::Axis::Vertical, native_theme::Orientation::Vertical),
    ] {
        let at = native_theme::StyleQuery::new(WidgetState::FOCUSED).orientation(orientation);
        let ring = own_ring(&r.slider.container(at));
        let (_, inner) = ring.inner.expect("Windows' second line");
        let cx = focused_slider_along(cx, &r, false, axis);
        let slider = bounds(cx, "native-slider");
        let drawn = rings_in(cx, ring.color);
        assert_eq!(drawn.len(), 1, "{axis:?}: {drawn:?}");
        assert!(
            is_round(drawn[0], slider, reach(&ring)),
            "{axis:?}: {drawn:?} round {slider:?}"
        );
        let thumb = bounds(cx, "native-slider-thumb");
        let lines = px(ring.width + inner);
        let clear = [
            thumb.top() - drawn[0].top(),
            drawn[0].bottom() - thumb.bottom(),
            thumb.left() - drawn[0].left(),
            drawn[0].right() - thumb.right(),
        ];
        assert!(
            clear.iter().all(|&room| room > lines),
            "{axis:?}: {drawn:?}, its lines {lines:?}, round {thumb:?}"
        );
    }
}

/// GNOME's own slider, nothing of its theme changed: the ring stands round
/// the handle by the offset the preset states for it, not by the theme's
/// own, which lies further in.
#[gpui::test]
fn gnomes_own_ring_goes_round_the_sliders_handle(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    let ring = own_ring(&r.slider.thumb(WidgetState::FOCUSED));
    let cx = focused_slider(cx, &r, false);
    // The ring's own transition over.
    for _ in 0..2 {
        fades::pass(cx, 300);
    }
    let (drawn, thumb) = (
        bounds(cx, FOCUS_RING_SELECTOR),
        bounds(cx, "native-slider-thumb"),
    );
    assert!(
        is_round(drawn, thumb, reach(&ring)),
        "{drawn:?} round {thumb:?}"
    );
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
