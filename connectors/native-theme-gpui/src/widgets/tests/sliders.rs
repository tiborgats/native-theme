//! G14's tests for the slider (0.8.3 spec, the gpui part, G14, Tests): its
//! keys and SetValue against gpui-base's own slider, and its tick marks.

use gpui_base::slider::{SliderEvent, SliderValue};
use native_theme::{Orientation, StyleQuery, WidgetState};

use super::*;

/// The events `state` emits from now on, as base's own tests record them.
fn recorded(
    cx: &mut VisualTestContext,
    state: &Entity<SliderState>,
) -> Rc<RefCell<Vec<(&'static str, SliderValue)>>> {
    let events = Rc::new(RefCell::new(Vec::new()));
    let kept = events.clone();
    cx.update(|_, cx| {
        cx.subscribe(state, move |_, event: &SliderEvent, _| {
            kept.borrow_mut().push(match event {
                SliderEvent::Change(value) => ("change", *value),
                SliderEvent::Release(value) => ("release", *value),
            });
        })
        .detach();
    });
    events
}

/// A slider from 3 to 100 by 5 at 50: the grid counted from the minimum
/// misses the maximum, as in base's own tests.
fn stepped_state() -> SliderState {
    SliderState::new()
        .min(3.)
        .max(100.)
        .step(5.)
        .default_value(50.)
}

/// 5309, L42: the arrows, Page Up and Page Down, Home and End, a key held
/// with Shift, move our slider as they move gpui-base's own over the same
/// state, value by value, with the same `Change` then `Release` events.
#[gpui::test]
fn keys_and_set_value_match_base(cx: &mut TestAppContext) {
    let ours = cx.new(|_| stepped_state());
    let base = cx.new(|_| stepped_state());
    let o = ours.clone();
    let ours_cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |_, _| Slider::new(&o).w(px(140.)).into_any_element()),
    );
    focus_next(ours_cx);
    let ours_events = recorded(ours_cx, &ours);
    let keys = [
        "right",
        "pageup",
        "pageup",
        "pagedown",
        "left",
        "end",
        "up",
        "home",
        "down",
        "shift-right",
        "pageup",
    ];
    let mut ours_values = Vec::new();
    for key in keys {
        ours_cx.simulate_keystrokes(key);
        ours_values.push(slider_value(ours_cx, &ours));
    }

    let b = base.clone();
    let base_cx = window_with(
        cx,
        None,
        Box::new(move |window, cx| {
            let focus = window
                .use_keyed_state("base-focus", cx, |_, cx| cx.focus_handle().tab_stop(true))
                .read(cx)
                .clone();
            gpui_base::slider::Slider::new(&b)
                .track_focus(&focus)
                .w(px(140.))
                .into_any_element()
        }),
    );
    focus_next(base_cx);
    let base_events = recorded(base_cx, &base);
    let mut base_values = Vec::new();
    for key in keys {
        base_cx.simulate_keystrokes(key);
        base_values.push(slider_value(base_cx, &base));
    }
    assert_eq!(ours_values, base_values, "the values after {keys:?}");
    assert_eq!(*ours_events.borrow(), *base_events.borrow(), "the events");
    assert!(
        ours_values.contains(&53.) && ours_values.contains(&100.),
        "the keys moved it: {ours_values:?}"
    );
}

/// L42: SetValue lands as base's private handler lands it (gpui-base 1.0.0
/// slider.rs, `accessibility_set_value_moves_the_reported_thumb`): on the
/// grid from the minimum, the end alone, a NaN ignored, the end not before
/// the start, and the same value twice emits once.
#[gpui::test]
fn set_value_lands_as_bases(cx: &mut TestAppContext) {
    let state = cx.new(|_| SliderState::new().step(5.).default_value((20., 60.)));
    let s = state.clone();
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |_, _| Slider::new(&s).w(px(140.)).into_any_element()),
    );
    let events = recorded(cx, &state);
    for target in [72., 72., f64::NAN, 10.] {
        cx.update(|window, cx| {
            use crate::widgets::slider::steps;
            steps::commit(&state, |s| steps::set_to(s, target), window, cx);
        });
    }
    assert_eq!(
        *events.borrow(),
        [
            ("change", SliderValue::Range(20., 70.)),
            ("release", SliderValue::Range(20., 70.)),
            ("change", SliderValue::Range(20., 20.)),
            ("release", SliderValue::Range(20., 20.)),
        ]
    );
}

/// A kde-breeze slider 140 wide from 0 to 100 at 50, its marks at 0, 20,
/// ..., 100 on `side`.
fn ticked_window(
    cx: &mut TestAppContext,
    side: TickSide,
) -> (&mut VisualTestContext, Entity<SliderState>) {
    let state = cx.new(|_| {
        SliderState::new()
            .min(0.)
            .max(100.)
            .step(1.)
            .default_value(50.)
    });
    let s = state.clone();
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |_, _| {
            Slider::new(&s)
                .ticks((0..=5).map(|i| i as f32 * 20.), side)
                .w(px(140.))
                .into_any_element()
        }),
    );
    (cx, state)
}

/// The colour of the quad painted on `b`.
fn painted_on(cx: &mut VisualTestContext, b: Bounds<Pixels>) -> Option<gpui::Hsla> {
    cx.update(|window, _| {
        let want = b.scale(window.scale_factor());
        scene_quads(window)
            .into_iter()
            .rfind(|q| q.bounds == want)
            .and_then(|q| q.background.as_solid())
    })
}

/// K129, K130: on both sides the marks stand 1 from the rail, 9 long and 1
/// wide, the first under the thumb's centre at the minimum and the last at
/// the maximum; those up to and with the value (0, 20, 40) in `CHECKED`'s
/// colour, Highlight, the others in the separator colour; the slider 26
/// high with marks on both sides, 23 with them on one, 3 larger on each
/// marked side than the thumb's 20 of room (its 18 and its margin of 1).
/// Above alone the marks are 8 long (`tick_length_above_only`) and the
/// slider as large as with them below.
#[gpui::test]
fn ticks_stand_at_the_rail_ends_and_colour_up_to_the_value(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let tick = |state| {
        crate::fill(
            &r.slider
                .tick(StyleQuery::new(state).orientation(Orientation::Horizontal)),
            "slider.tick",
        )
        .ok()
    };
    let (passed, ahead) = (tick(WidgetState::CHECKED), tick(WidgetState::NONE));
    assert!(passed.is_some() && passed != ahead, "two colours");
    let Some((_, diameter)) = slider_sizes(&r, "kde-breeze") else {
        return;
    };
    let radius = diameter / 2.;

    let (both, _) = ticked_window(cx, TickSide::Both);
    let root = bounds(both, "native-slider");
    let rail = bounds(both, "native-slider-rail");
    assert_eq!(diameter, px(18.), "K130's handle");
    assert_eq!(root.size.height, px(26.), "K130: 20 and 3 on each side");
    // Above, then below, for each of the six values.
    for (ix, value) in (0..=5).flat_map(|i| [(2 * i, i), (2 * i + 1, i)]) {
        let mark = bounds(both, format!("native-slider-tick-{ix}").leak());
        let share = value as f32 / 5.;
        let x = root.left() + radius + (root.size.width - diameter) * share;
        // gpui lays boxes out on the device pixel grid, half a pixel here.
        assert!(
            (f32::from(mark.left()) - f32::from(x)).abs() <= 0.5,
            "mark {ix} at the thumb's centre: {mark:?} against {x:?}"
        );
        assert_eq!(mark.size.width, px(1.), "mark {ix}");
        assert_eq!(mark.size.height, px(9.), "mark {ix}");
        if ix % 2 == 0 {
            assert_eq!(mark.bottom(), rail.top() - px(1.), "mark {ix} above");
        } else {
            assert_eq!(mark.top(), rail.bottom() + px(1.), "mark {ix} below");
        }
        let want = if value <= 2 { passed } else { ahead };
        assert_eq!(painted_on(both, mark), want, "mark {ix}'s colour");
    }
    assert_eq!(
        bounds(both, "native-slider-tick-11").bottom(),
        root.bottom(),
        "the marks end on the slider's last row"
    );

    let (above, _) = ticked_window(cx, TickSide::Above);
    let root = bounds(above, "native-slider");
    let rail = bounds(above, "native-slider-rail");
    let first = bounds(above, "native-slider-tick-0");
    assert_eq!(first.size.height, px(8.), "8 long above alone");
    assert_eq!(first.top(), root.top(), "from the slider's first row");
    assert_eq!(first.bottom(), rail.top() - px(1.));
    assert_eq!(
        root.size.height,
        px(23.),
        "K130: 20 and 3, as large as with marks below"
    );

    let (below, _) = ticked_window(cx, TickSide::Below);
    let root = bounds(below, "native-slider");
    let first = bounds(below, "native-slider-tick-0");
    assert_eq!(first.size.height, px(9.));
    assert_eq!(first.bottom(), root.bottom());
    assert_eq!(root.size.height, px(23.), "K130: 20 and 3");
}

/// K130 and probe F4 below scale 1: a mark at logical x is one device
/// column on floor(s × x), at the share s of its colour, x 10, 46 and 82 on
/// K130's columns 9, 41, 73 at 0.9, 8, 36, 65 at 0.8, 7, 34, 61 at 0.75, 7,
/// 32, 57 at 0.7, 6, 27, 49 at 0.6, 5, 23, 41 at 0.5 and 4, 18, 32 at 0.4;
/// along it the device rows floor(s × u0) to floor(s × u1), F4's ends the
/// same at every scale: below 14 to 22, on both sides 17 to 25, above 0 to
/// 7 (F4's −1 cut to the slider's first row, where the mark is laid). The
/// same rows and columns turned for a vertical slider; at 1 the laid box.
#[test]
fn below_scale_one_a_mark_is_one_device_column_at_the_scale() {
    use crate::widgets::slider::mark_pen;
    let qt = Some(native_theme::RasterRule::QtRaster);
    let columns = [
        (0.9, [9., 41., 73.]),
        (0.8, [8., 36., 65.]),
        (0.75, [7., 34., 61.]),
        (0.7, [7., 32., 57.]),
        (0.6, [6., 27., 49.]),
        (0.5, [5., 23., 41.]),
        (0.4, [4., 18., 32.]),
    ];
    for (scale, at) in columns {
        for (x, column) in [10., 46., 82.].into_iter().zip(at) {
            for (u0, length) in [(14., 9.), (17., 9.), (0., 8.)] {
                let device = |v: f32| (v * scale).floor();
                let rows = [device(u0), device(u0 + length - 1.) + 1.];
                for vertical in [false, true] {
                    let laid = if vertical {
                        Bounds::new(point(px(u0), px(x)), gpui::size(px(length), px(1.)))
                    } else {
                        Bounds::new(point(px(x), px(u0)), gpui::size(px(1.), px(length)))
                    };
                    let (line, share) = mark_pen(qt, laid, length, 1., vertical, scale);
                    let [left, right, top, bottom] =
                        [line.left(), line.right(), line.top(), line.bottom()]
                            .map(|v| (f32::from(v) * scale).round());
                    let (across, along) = if vertical {
                        ([top, bottom], [left, right])
                    } else {
                        ([left, right], [top, bottom])
                    };
                    assert_eq!(across, [column, column + 1.], "x {x} at {scale}");
                    assert_eq!(along, rows, "x {x}, u0 {u0} at {scale}");
                    assert_eq!(share, scale, "the share at {scale}");
                }
            }
        }
    }
    let laid = Bounds::new(point(px(46.), px(14.)), gpui::size(px(1.), px(9.)));
    assert_eq!(mark_pen(qt, laid, 9., 1., false, 1.0), (laid, 1.0), "at 1");
    for (scale, _) in columns {
        assert_eq!(
            mark_pen(None, laid, 9., 1., false, scale),
            (laid, 1.0),
            "at {scale} a theme that states no raster rule keeps the laid box"
        );
    }
}

/// At 0.5 each of a slider's twelve marks is painted, one device column at
/// half its colour (K130, F4), on the place [`mark_pen`] gives from the
/// box gpui laid it on.
///
/// [`mark_pen`]: crate::widgets::slider::mark_pen
#[gpui::test]
fn at_half_scale_every_mark_is_painted(cx: &mut TestAppContext) {
    let (both, _) = ticked_window(cx, TickSide::Both);
    both.simulate_scale_factor_change(0.5);
    redraw(both);
    for ix in 0..12 {
        let mark = bounds(both, format!("native-slider-tick-{ix}").leak());
        let (line, _) = crate::widgets::slider::mark_pen(
            Some(native_theme::RasterRule::QtRaster),
            mark,
            9.,
            1.,
            false,
            0.5,
        );
        let painted = painted_on(both, line);
        assert!(
            painted.is_some_and(|c| (c.a - 0.5).abs() < 1e-6),
            "mark {ix}: {painted:?} on {line:?}"
        );
    }
}

/// K130: without marks a slider is the thumb's 20 of room across, its 18
/// and its margin of 1 on each side, the rail centred, horizontal and
/// vertical.
#[gpui::test]
fn a_slider_without_marks_is_the_thumbs_room_across(cx: &mut TestAppContext) {
    for axis in [gpui::Axis::Horizontal, gpui::Axis::Vertical] {
        let state = cx.new(|_| SliderState::new().min(0.).max(100.).default_value(50.));
        let cx = window_with(
            cx,
            Some((Preset::KdeBreeze, ThemeContext::light())),
            Box::new(move |_, _| {
                let slider = Slider::new(&state).axis(axis);
                match axis {
                    gpui::Axis::Horizontal => slider.w(px(140.)),
                    gpui::Axis::Vertical => slider.h(px(140.)),
                }
                .into_any_element()
            }),
        );
        let root = bounds(cx, "native-slider");
        let rail = bounds(cx, "native-slider-rail");
        let (across, before, after) = match axis {
            gpui::Axis::Horizontal => (
                root.size.height,
                rail.top() - root.top(),
                root.bottom() - rail.bottom(),
            ),
            gpui::Axis::Vertical => (
                root.size.width,
                rail.left() - root.left(),
                root.right() - rail.right(),
            ),
        };
        assert_eq!(across, px(20.), "{axis:?}: K130's 20");
        assert_eq!(before, after, "{axis:?}: the rail in the middle");
    }
}

/// Across, a slider is no thinner than the theme states for its container,
/// the height of one lying flat and the width of an upright one, its rail
/// and its handle in the middle, with marks that fit in it too; a smaller
/// least leaves K130's 20. Windows' is 32 (windows.md W-10) round a handle
/// of 22. Without the container read each is as thick as its handle's room.
#[gpui::test]
fn a_slider_is_no_thinner_than_its_container_states(cx: &mut TestAppContext) {
    use native_theme::{PartPatch, SliderRule, ThemePatch};
    let kde = |least: [f32; 2]| {
        let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
        let container = PartPatch::new().min_size(least.map(Some));
        r.apply_patch(&ThemePatch::new().slider(SliderRule::new().container(container)));
        r
    };
    let windows = preset_resolved(Preset::Windows11, &ThemeContext::light());
    for (what, r, marked, [upright, flat]) in [
        ("Windows'", windows, false, [32., 32.]),
        ("stated", kde([40., 30.]), false, [40., 30.]),
        ("stated, marks below", kde([40., 30.]), true, [40., 30.]),
        ("a smaller one", kde([10., 10.]), false, [20., 20.]),
    ] {
        for axis in [gpui::Axis::Horizontal, gpui::Axis::Vertical] {
            let state = cx.new(|_| SliderState::new().min(0.).max(100.).default_value(50.));
            let cx = window_with_preset_resolved(
                cx,
                &r,
                Box::new(move |_, _| {
                    let slider = Slider::new(&state).axis(axis);
                    let slider = match axis {
                        gpui::Axis::Horizontal => slider.w(px(140.)),
                        gpui::Axis::Vertical => slider.h(px(140.)),
                    };
                    if marked {
                        slider.ticks([0., 50., 100.], TickSide::Below)
                    } else {
                        slider
                    }
                    .into_any_element()
                }),
            );
            let root = bounds(cx, "native-slider");
            let across = |b: Bounds<Pixels>| match axis {
                gpui::Axis::Horizontal => (b.size.height, b.center().y),
                gpui::Axis::Vertical => (b.size.width, b.center().x),
            };
            let want = match axis {
                gpui::Axis::Horizontal => flat,
                gpui::Axis::Vertical => upright,
            };
            let (thick, middle) = across(root);
            assert_eq!(thick, px(want), "{what}, {axis:?}");
            for part in ["native-slider-rail", "native-slider-thumb"] {
                let (_, at) = across(bounds(cx, part));
                assert!(
                    (f32::from(at) - f32::from(middle)).abs() < 0.6,
                    "{what}, {axis:?}: {part} at {at:?}, the middle {middle:?}"
                );
            }
        }
    }
}

/// Vertical marks (K130, mirrored): on both sides they stand 1 from the
/// rail, 9 long and 1 high, left and right of it; the slider 26 wide, 3
/// larger on each side than the thumb's 20 of room.
#[gpui::test]
fn vertical_ticks_stand_left_and_right_of_the_rail(cx: &mut TestAppContext) {
    let state = cx.new(|_| {
        SliderState::new()
            .min(0.)
            .max(100.)
            .step(1.)
            .default_value(50.)
    });
    let s = state.clone();
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |_, _| {
            Slider::new(&s)
                .axis(gpui::Axis::Vertical)
                .ticks([0., 50., 100.], TickSide::Both)
                .into_any_element()
        }),
    );
    let root = bounds(cx, "native-slider");
    let rail = bounds(cx, "native-slider-rail");
    assert_eq!(root.size.width, px(26.), "K130: 20 and 3 on each side");
    for ix in 0..6 {
        let mark = bounds(cx, format!("native-slider-tick-{ix}").leak());
        assert_eq!(mark.size.height, px(1.), "mark {ix}");
        assert_eq!(mark.size.width, px(9.), "mark {ix}");
        if ix % 2 == 0 {
            assert_eq!(mark.right(), rail.left() - px(1.), "mark {ix} left");
        } else {
            assert_eq!(mark.left(), rail.right() + px(1.), "mark {ix} right");
        }
    }
}

/// A mark is as wide as `slider.tick`'s `min_size` on the slider's own
/// axis: the first for a horizontal slider, the second for a vertical one
/// (core round 70, K130: kde-breeze states [1, none] horizontal and
/// [none, 1] vertical); here a theme that states 3 and 2 on both.
#[gpui::test]
fn a_marks_width_is_the_ticks_size_on_the_sliders_axis(cx: &mut TestAppContext) {
    use native_theme::{PartPatch, SliderRule, ThemePatch};
    let kde = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    for orientation in [Orientation::Horizontal, Orientation::Vertical] {
        let size = kde
            .slider
            .tick(StyleQuery::new(WidgetState::NONE).orientation(orientation))
            .min_size;
        let want = match orientation {
            Orientation::Vertical => [None, Some(1.)],
            _ => [Some(1.), None],
        };
        assert_eq!(size, want, "kde-breeze's {orientation:?} tick");
    }
    let mut r = kde;
    r.apply_patch(
        &ThemePatch::new()
            .slider(SliderRule::new().tick(PartPatch::new().min_size([Some(3.), Some(2.)]))),
    );
    for (axis, across) in [(gpui::Axis::Horizontal, 3.), (gpui::Axis::Vertical, 2.)] {
        let state = cx.new(|_| SliderState::new().min(0.).max(100.).default_value(50.));
        let cx = window_with_preset_resolved(
            cx,
            &r,
            Box::new(move |_, _| {
                let slider = Slider::new(&state)
                    .axis(axis)
                    .ticks([0., 50., 100.], TickSide::Both);
                match axis {
                    gpui::Axis::Vertical => slider.h(px(140.)),
                    gpui::Axis::Horizontal => slider.w(px(140.)),
                }
                .into_any_element()
            }),
        );
        for ix in 0..6 {
            let mark = bounds(cx, format!("native-slider-tick-{ix}").leak());
            let (width, length) = match axis {
                gpui::Axis::Vertical => (mark.size.height, mark.size.width),
                gpui::Axis::Horizontal => (mark.size.width, mark.size.height),
            };
            assert_eq!(width, px(across), "{axis:?} mark {ix}'s width");
            assert_eq!(length, px(9.), "{axis:?} mark {ix}'s length");
        }
    }
}

/// Marks no colour is stated for draw nothing and leave the slider as
/// large as without them.
#[gpui::test]
fn ticks_without_a_colour_leave_the_slider_as_it_is(cx: &mut TestAppContext) {
    let state = cx.new(|_| SliderState::new().min(0.).max(100.).default_value(50.));
    let r = preset_resolved(Preset::Material3, &ThemeContext::light());
    for state in [WidgetState::NONE, WidgetState::CHECKED] {
        assert!(
            crate::fill(
                &r.slider
                    .tick(StyleQuery::new(state).orientation(Orientation::Horizontal)),
                "slider.tick"
            )
            .is_err(),
            "material-3 states no tick colour"
        );
    }
    let bare = |cx: &mut TestAppContext, ticked: bool| {
        let s = state.clone();
        let cx = window_with(
            cx,
            Some((Preset::Material3, ThemeContext::light())),
            Box::new(move |_, _| {
                let slider = Slider::new(&s);
                let slider = if ticked {
                    slider.ticks([0., 50., 100.], TickSide::Both)
                } else {
                    slider
                };
                slider.w(px(140.)).into_any_element()
            }),
        );
        let marked = cx.debug_bounds("native-slider-tick-0").is_some();
        (bounds(cx, "native-slider").size.height, marked)
    };
    let (plain, _) = bare(cx, false);
    let (ticked, marked) = bare(cx, true);
    assert!(!marked, "no mark");
    assert_eq!(ticked, plain, "as large as without marks");
}

/// A kde-breeze slider 140 wide from 0 to 100 by 1 at 50, with `edit`
/// applied to the theme: kde-breeze states `slider.interaction` `QSlider`.
fn qslider_window(
    cx: &mut TestAppContext,
    edit: impl FnOnce(&mut native_theme::ResolvedTheme),
) -> (&mut VisualTestContext, Entity<SliderState>) {
    let state = cx.new(|_| {
        SliderState::new()
            .min(0.)
            .max(100.)
            .step(1.)
            .default_value(50.)
    });
    let s = state.clone();
    let cx = window_with_resolved(
        cx,
        Preset::KdeBreeze,
        ThemeContext::light(),
        edit,
        Box::new(move |_, _| Slider::new(&s).w(px(140.)).into_any_element()),
    );
    (cx, state)
}

/// The wheel turned by `delta` over the slider's rail, `modifiers` held.
fn wheel_over(cx: &mut VisualTestContext, delta: gpui::ScrollDelta, modifiers: Modifiers) {
    let at = centre(bounds(cx, "native-slider-rail"));
    cx.simulate_event(gpui::ScrollEvent {
        position: at,
        delta,
        modifiers,
        touch_phase: gpui::TouchPhase::Moved,
        source: gpui::ScrollSource::Pointer,
    });
    cx.run_until_parked();
    redraw(cx);
}

/// `ms` later on the test's clock, the frame drawn.
fn after(cx: &mut VisualTestContext, ms: u64) {
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(ms));
    cx.run_until_parked();
    redraw(cx);
}

fn focused(cx: &mut VisualTestContext) -> bool {
    cx.update(|window, cx| window.focused(cx).is_some())
}

/// K919, K1013: under `QSlider` a notch of the wheel over the slider,
/// without the focus, moves it three single steps, up raising it and
/// sideways (gpui's lines to the left, Qt's +120 sideways, a real wheel's
/// button 6) lowering it, and gives it no focus; with Shift or Control a
/// notch is a page step, sideways too; the parts of a notch add up; a turn
/// in pixels alone (a touchpad's) moves nothing. Without the datum the
/// wheel moves gpui-component's slider not at all.
#[gpui::test]
fn under_qslider_the_wheel_steps_the_slider_as_qt_does(cx: &mut TestAppContext) {
    use gpui::ScrollDelta::{Lines, Pixels as InPixels};
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    assert_eq!(
        r.slider.interaction,
        Some(native_theme::SliderInteraction::QSlider),
        "precondition"
    );
    let mut first = cx.clone();
    let (qt, state) = qslider_window(&mut first, |_| {});
    let none = Modifiers::default();
    let turns = [
        (Lines(point(0., 3.)), none, 53., "a notch up"),
        (Lines(point(0., -3.)), none, 50., "a notch down"),
        (Lines(point(3., 0.)), none, 47., "a notch to the left"),
        (Lines(point(-3., 0.)), none, 50., "a notch to the right"),
        (
            Lines(point(0., 3.)),
            Modifiers::shift(),
            60.,
            "Shift and up",
        ),
        (
            Lines(point(3., 0.)),
            Modifiers::shift(),
            50.,
            "Shift and left",
        ),
        (
            Lines(point(0., 3.)),
            Modifiers::control(),
            60.,
            "Control and up",
        ),
        (
            Lines(point(0., -3.)),
            Modifiers::control(),
            50.,
            "Control and down",
        ),
        (Lines(point(0., 1.5)), none, 51., "half a notch"),
        (Lines(point(0., 1.5)), none, 53., "the other half"),
        (
            InPixels(point(px(0.), px(120.))),
            none,
            53.,
            "a touchpad's pixels",
        ),
    ];
    for (delta, modifiers, want, what) in turns {
        wheel_over(qt, delta, modifiers);
        assert_eq!(slider_value(qt, &state), want, "{what}");
    }
    assert!(!focused(qt), "the wheel gave no focus");

    let (plain, state) = qslider_window(cx, |r| r.slider.interaction = None);
    wheel_over(plain, Lines(point(0., 3.)), none);
    assert_eq!(slider_value(plain, &state), 50., "without QSlider");
}

/// K920, K1014, K1033: under `QSlider` a left press on the rail gives the
/// slider the focus and moves it a page step towards the pointer, and held,
/// one more 500 ms after the press and then every 50 ms, up to the range's
/// end and not stopping at the pointer; the pointer moved while it is held
/// does not drag; the release ends the repeat.
#[gpui::test]
fn under_qslider_a_press_on_the_rail_pages_towards_the_pointer_and_repeats(
    cx: &mut TestAppContext,
) {
    let (cx, state) = qslider_window(cx, |_| {});
    let rail = bounds(cx, "native-slider-rail");
    let y = rail.center().y;
    let right = point(rail.right() - px(4.), y);
    let left = point(rail.left() + px(4.), y);
    let value = |cx: &mut VisualTestContext| slider_value(cx, &state);

    cx.simulate_mouse_down(right, gpui::MouseButton::Left, Modifiers::default());
    redraw(cx);
    assert_eq!(value(cx), 60., "a page step at the press");
    assert!(focused(cx), "the press focused the slider");
    cx.simulate_mouse_move(left, Some(gpui::MouseButton::Left), Modifiers::default());
    assert_eq!(value(cx), 60., "the pointer moved does not drag");
    after(cx, 499);
    assert_eq!(value(cx), 60., "no repeat before 500 ms");
    after(cx, 1);
    assert_eq!(value(cx), 70., "the first repeat at 500 ms");
    for want in [80., 90., 100., 100.] {
        after(cx, 50);
        assert_eq!(value(cx), want, "every 50 ms, past the pointer, to the end");
    }
    cx.simulate_mouse_up(left, gpui::MouseButton::Left, Modifiers::default());
    redraw(cx);

    cx.simulate_mouse_down(left, gpui::MouseButton::Left, Modifiers::default());
    redraw(cx);
    assert_eq!(value(cx), 90., "towards the pointer, down");
    after(cx, 500);
    assert_eq!(value(cx), 80., "repeated");
    cx.simulate_mouse_up(left, gpui::MouseButton::Left, Modifiers::default());
    redraw(cx);
    after(cx, 1000);
    assert_eq!(value(cx), 80., "the release ended the repeat");
}

/// K1015: under `QSlider` a left press anywhere on the thumb's square box,
/// a corner outside the round thumb drawn included, holds the thumb, and
/// gives the focus (K920); 1 and 2 px outside the box it is a press on the
/// rail, a page step.
#[gpui::test]
fn under_qslider_the_thumbs_whole_box_holds_it(cx: &mut TestAppContext) {
    let (cx, state) = qslider_window(cx, |_| {});
    let value = |cx: &mut VisualTestContext| slider_value(cx, &state);
    let b = bounds(cx, "native-slider-thumb");
    let corner = b.origin + point(px(0.5), px(0.5));
    cx.simulate_mouse_down(corner, gpui::MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(corner, gpui::MouseButton::Left, Modifiers::default());
    redraw(cx);
    assert_eq!(value(cx), 50., "the corner holds the thumb");
    assert!(focused(cx), "a press on the thumb focuses the slider");

    let outside = point(b.left() - px(1.), b.center().y);
    cx.simulate_mouse_down(outside, gpui::MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(outside, gpui::MouseButton::Left, Modifiers::default());
    redraw(cx);
    assert_eq!(value(cx), 40., "1 px left of the box: the rail");

    let b = bounds(cx, "native-slider-thumb");
    let outside = point(b.right() + px(2.), b.center().y);
    cx.simulate_mouse_down(outside, gpui::MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(outside, gpui::MouseButton::Left, Modifiers::default());
    redraw(cx);
    assert_eq!(value(cx), 50., "2 px right of the box: the rail");
}

/// K920, K1014: under `QSlider` a middle press puts the thumb under the
/// pointer and holds it, the thumb following the pointer until the middle
/// button comes up; a right press moves nothing.
#[gpui::test]
fn under_qslider_a_middle_press_takes_the_thumb_to_the_pointer(cx: &mut TestAppContext) {
    let (cx, state) = qslider_window(cx, |_| {});
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let Some(radius) = slider_sizes(&r, "kde-breeze").map(|(_, diameter)| diameter / 2.) else {
        return;
    };
    let value = |cx: &mut VisualTestContext| slider_value(cx, &state);
    let root = bounds(cx, "native-slider");
    let travel = root.size.width - radius * 2.;
    let at = |fraction: f32| point(root.origin.x + radius + travel * fraction, centre(root).y);

    cx.simulate_mouse_down(at(0.9), gpui::MouseButton::Right, Modifiers::default());
    cx.simulate_mouse_up(at(0.9), gpui::MouseButton::Right, Modifiers::default());
    redraw(cx);
    assert_eq!(value(cx), 50., "a right press moves nothing");

    cx.simulate_mouse_down(at(0.2), gpui::MouseButton::Middle, Modifiers::default());
    redraw(cx);
    assert_eq!(value(cx), 20., "under the pointer");
    cx.simulate_mouse_move(
        at(0.7),
        Some(gpui::MouseButton::Middle),
        Modifiers::default(),
    );
    redraw(cx);
    assert_eq!(value(cx), 70., "held, it follows the pointer");
    cx.simulate_mouse_up(at(0.7), gpui::MouseButton::Middle, Modifiers::default());
    cx.simulate_mouse_move(at(0.1), None, Modifiers::default());
    redraw(cx);
    assert_eq!(value(cx), 70., "released where it was");
}
