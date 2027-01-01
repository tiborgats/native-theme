//! The ring round a check box or a radio button with its label, where the
//! theme states a `Ring` for its container, and a ring's two offsets (0.8.4
//! spec, "Rings and lines", K3), stated here by a theme patch.

use std::sync::Arc;

use native_theme::{
    CheckboxRule, Corners, FocusIndicator, FocusKind, PartPatch, RadioRule, ResolvedTheme, Stroke,
    ThemePatch, WidgetState,
};

use super::*;

mod on_the_indicator;

/// A ring 2 wide in [`OUTER`] with a second one 1 wide in [`INNER`] inside
/// it, 1 out above and below and 5 out at the sides, shown after a key.
fn two_offsets() -> Arc<FocusIndicator> {
    let mut ring = FocusIndicator::new(
        FocusKind::Ring,
        Stroke::uniform(2.0, OUTER),
        Stroke::uniform(1.0, INNER),
        1.0,
        None,
        Some(native_theme::FocusTrigger::KeyboardOnly),
    );
    ring.offset_sides = Some(5.0);
    Arc::new(ring)
}

/// `preset`'s light theme, the containers of its check box and its radio
/// button patched by `part`.
fn with_containers(preset: Preset, part: PartPatch) -> ResolvedTheme {
    let mut r = preset_resolved(preset, &ThemeContext::light());
    r.apply_patch(
        &ThemePatch::new()
            .checkbox(
                CheckboxRule::new()
                    .states(WidgetState::FOCUS_VISIBLE)
                    .container(part.clone()),
            )
            .radio(
                RadioRule::new()
                    .states(WidgetState::FOCUS_VISIBLE)
                    .container(part),
            ),
    );
    r
}

/// A radio button, or a check box, with a label, 30 from the window's edges.
fn toggle(round: bool) -> Build {
    Box::new(move |_, _| {
        let control = if round {
            Radio::new("c").label("Label").into_any_element()
        } else {
            Checkbox::new("c").label("Label").into_any_element()
        };
        div().p(px(30.)).flex().child(control).into_any_element()
    })
}

/// The control given the focus by a key, in the theme `r`, Tab reaching it
/// under macOS too (`button.takes_tab`).
fn focused<'a>(
    cx: &'a mut TestAppContext,
    r: &ResolvedTheme,
    round: bool,
) -> &'a mut VisualTestContext {
    let mut r = r.clone();
    r.button.takes_tab = Some(true);
    let cx = window_with_preset_resolved(cx, &r, toggle(round));
    a_key_that_moves_no_focus(cx);
    focus_next(cx);
    redraw(cx);
    cx
}

/// `b` grown by `x` at the left and the right and by `y` above and below.
fn grown(b: Bounds<Pixels>, x: f32, y: f32) -> Bounds<Pixels> {
    Bounds::new(
        point(b.left() - px(x), b.top() - px(y)),
        gpui::size(b.size.width + px(2. * x), b.size.height + px(2. * y)),
    )
}

/// The ring goes round the row, which holds the indicator and the label,
/// its outer edge the two offsets and its width out, the second ring's the
/// offsets out, left to right and right to left, and the theme's own ring is
/// not drawn. Without the container read the ring is the theme's,
/// `focus_ring`, in its colour; without the offset at the sides the ring
/// stands 3 out there and not 7.
#[gpui::test]
fn a_containers_ring_goes_round_the_control_by_two_offsets(cx: &mut TestAppContext) {
    let r = with_containers(Preset::Adwaita, PartPatch::new().focus(Some(two_offsets())));
    for rtl in [false, true] {
        let direction = if rtl {
            gpui_base::LayoutDirection::Rtl
        } else {
            gpui_base::LayoutDirection::Ltr
        };
        cx.update(|cx| direction.set_global(cx));
        for round in [false, true] {
            let what = format!("round {round}, right to left {rtl}");
            let cx = focused(cx, &r, round);
            let row = bounds(cx, "native-checkbox-row");
            let label = bounds(cx, "native-checkbox-label");
            let indicator = bounds(cx, "native-checkbox-indicator");
            assert_eq!(row.union(&label), row, "{what}: the label in the row");
            assert_eq!(
                label.left() > indicator.left(),
                !rtl,
                "{what}: the side the label stands at"
            );
            assert_eq!(
                cx.debug_bounds(FOCUS_RING_SELECTOR),
                Some(grown(row, 7.0, 3.0)),
                "{what}: the ring"
            );
            assert_eq!(
                cx.debug_bounds(FOCUS_RING_INNER_SELECTOR),
                Some(grown(row, 5.0, 1.0)),
                "{what}: the second ring"
            );
            let global = FocusRing::of(&r).ok().flatten();
            let colours = cx.update(|window, _| {
                scene_quads(window)
                    .iter()
                    .filter(|q| q.border_widths.top.0 > 0.0)
                    .map(|q| q.border_color)
                    .collect::<Vec<_>>()
            });
            assert!(colours.contains(&crate::hsla(OUTER)), "{what}: {colours:?}");
            assert!(colours.contains(&crate::hsla(INNER)), "{what}: {colours:?}");
            assert!(
                global.is_some_and(|ring| !colours.contains(&ring.color)),
                "{what}: the theme's own ring beside it: {colours:?}"
            );
        }
    }
}

/// A ring that states no corners is concentric with the container's own, by
/// its offset above and below: 6 round, it is 7 round at its inner edge and
/// 9 at its outer one; where the container states none either, 0 and the
/// offset, 1 and 3. Without that both follow half the theme's radius, as
/// gpui-component rounds the row.
#[gpui::test]
fn a_containers_ring_follows_its_corners(cx: &mut TestAppContext) {
    // adwaita's containers state corners of their own (gnome-rows.md GN-15).
    let unstated = with_containers(
        Preset::MacosTahoe,
        PartPatch::new().focus(Some(two_offsets())),
    );
    for own in [6.0, 0.0] {
        assert_ne!(unstated.layout.corner_radius, 2.0 * own, "precondition");
    }
    let mut stated = unstated.clone();
    stated.apply_patch(
        &ThemePatch::new().checkbox(
            CheckboxRule::new().container(PartPatch::new().corners(Corners::uniform(6.0))),
        ),
    );
    for (r, outer) in [(&stated, 9.0), (&unstated, 3.0)] {
        let cx = focused(cx, r, false);
        let ring = bounds(cx, FOCUS_RING_SELECTOR);
        let scale = cx.update(|window, _| window.scale_factor());
        let drawn = quads_round(cx, ring, 0.0);
        assert!(
            drawn
                .iter()
                .any(|q| (q.corner_radii.top_left.0 - outer * scale).abs() < 0.01),
            "{outer}: {drawn:?}"
        );
    }
}

/// A fill stated as the focus of the whole control, which neither draws, is
/// reported at its home, and so is a line stated per side; a ring, a line
/// of one stroke and none at all are not. Without the report nothing says
/// that the control shows no focus.
#[test]
fn a_containers_focus_that_is_not_drawn_is_reported() {
    let of = |kind, stroke| {
        let f = FocusIndicator::new(kind, stroke, Stroke::None, 0.0, None, None);
        with_containers(Preset::Adwaita, PartPatch::new().focus(Some(Arc::new(f))))
    };
    let reported = |r: &ResolvedTheme| {
        [
            CheckboxLook::focus_unmapped(r),
            CheckboxLook::radio_focus_unmapped(r),
        ]
        .map(|unmapped| unmapped.map(|u| u.home()))
    };
    let whole = || Stroke::uniform(2.0, OUTER);
    assert_eq!(
        reported(&of(FocusKind::Fill, whole())),
        [
            Some("checkbox.container(FOCUSED).focus.kind"),
            Some("radio.container(FOCUSED).focus.kind"),
        ]
    );
    for kind in [FocusKind::Ring, FocusKind::Underline] {
        assert_eq!(reported(&of(kind, whole())), [None; 2], "{kind:?}");
    }
    for preset in [Preset::Adwaita, Preset::KdeBreeze] {
        let r = preset_resolved(preset, &ThemeContext::light());
        assert_eq!(reported(&r), [None; 2], "{preset:?}");
    }
}

/// A container that states it has no focus look draws none, and neither
/// does the theme's own ring in its place; the indicator states none.
#[gpui::test]
fn a_container_without_a_ring_draws_none(cx: &mut TestAppContext) {
    let r = with_containers(Preset::Adwaita, PartPatch::new().focus(None));
    for round in [false, true] {
        let cx = focused(cx, &r, round);
        assert_eq!(cx.debug_bounds(FOCUS_RING_SELECTOR), None, "round {round}");
    }
}

/// kde-breeze, whose container states a line under the label, draws the
/// indicator's ring alone, where it drew it before: none round the row.
/// Its indicator's ring beside a ring patched onto the container: both.
#[gpui::test]
fn an_indicators_ring_stays_where_it_is(cx: &mut TestAppContext) {
    let breeze = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let both = with_containers(
        Preset::KdeBreeze,
        PartPatch::new().focus(Some(two_offsets())),
    );
    for round in [false, true] {
        let (part, homes) = if round {
            (
                breeze.radio.indicator(WidgetState::FOCUS_VISIBLE),
                RingHomes::RADIO,
            )
        } else {
            (
                breeze.checkbox.indicator(WidgetState::FOCUS_VISIBLE),
                RingHomes::CHECKBOX,
            )
        };
        let ring = part
            .focus
            .as_deref()
            .and_then(|f| FocusRing::indicator(f, &homes).ok().flatten())
            .expect("kde-breeze states the indicator's ring");
        let out = ring.offset + ring.width;
        {
            let cx = focused(cx, &breeze, round);
            let indicator = bounds(cx, "native-checkbox-indicator");
            assert_eq!(
                cx.debug_bounds(FOCUS_RING_SELECTOR),
                Some(indicator.dilate(px(out))),
                "round {round}"
            );
        }
        let cx = focused(cx, &both, round);
        let indicator = bounds(cx, "native-checkbox-indicator");
        let row = bounds(cx, "native-checkbox-row");
        assert!(
            quads_round(cx, indicator, out)
                .iter()
                .any(|q| q.border_color == ring.color),
            "round {round}: the indicator's"
        );
        assert_eq!(
            cx.debug_bounds(FOCUS_RING_SELECTOR),
            Some(grown(row, 7.0, 3.0)),
            "round {round}: the container's"
        );
    }
}

/// The global ring's offset at the sides moves it there alone, round any
/// control: the track of a switch which states no ring of its own. Without
/// it the ring is as far out on every side.
#[gpui::test]
fn the_global_rings_sides_have_their_own_offset(cx: &mut TestAppContext) {
    let mut r = preset_resolved(Preset::Material3, &ThemeContext::light());
    r.focus_ring = two_offsets().as_ref().clone();
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(|_, _| {
            div()
                .p(px(30.))
                .flex()
                .child(Switch::new("s"))
                .into_any_element()
        }),
    );
    a_key_that_moves_no_focus(cx);
    focus_next(cx);
    redraw(cx);
    let track = bounds(cx, "native-switch-track");
    assert_eq!(
        cx.debug_bounds(FOCUS_RING_SELECTOR),
        Some(grown(track, 7.0, 3.0))
    );
}
