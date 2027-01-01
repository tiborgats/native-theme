//! A slider under `slider.interaction` `GtkScale`, adwaita's
//! (gnome-rows.md GN-93.1 to GN-93.3).

use gpui::{MouseButton, ScrollDelta, ScrollHandle, StatefulInteractiveElement as _};

use super::gnome_buttons::has_focus;
use super::overlay::{later, shown};
use super::*;

/// What a test reads of a slider in a view.
struct Scale {
    state: Entity<SliderState>,
    /// The keys the slider let go on.
    heard: Rc<Cell<usize>>,
    /// The view it stands in, which could scroll.
    view: ScrollHandle,
}

/// Adwaita's slider 140 wide from 0 to 100 by 1 at `value`, at the top of a
/// view 200 high that holds 600, written from right to left where `rtl`.
fn scale_window(
    base: &mut TestAppContext,
    value: f32,
    rtl: bool,
) -> (&mut VisualTestContext, Scale) {
    let state = base.new(|_| {
        SliderState::new()
            .min(0.)
            .max(100.)
            .step(1.)
            .default_value(value)
    });
    let scale = Scale {
        state: state.clone(),
        heard: Rc::default(),
        view: ScrollHandle::new(),
    };
    let (heard, view) = (scale.heard.clone(), scale.view.clone());
    let cx = window_with_resolved(
        base,
        Preset::Adwaita,
        ThemeContext::light(),
        |_| {},
        Box::new(move |_, _| {
            let heard = heard.clone();
            div()
                .id("view")
                .w(px(200.))
                .h(px(200.))
                .overflow_y_scroll()
                .track_scroll(&view)
                .on_key_down(move |_, _, _| heard.set(heard.get() + 1))
                .child(Slider::new(&state).w(px(140.)))
                .child(div().h(px(600.)))
                .into_any_element()
        }),
    );
    if rtl {
        cx.update(|_, cx| gpui_base::LayoutDirection::Rtl.set_global(cx));
        redraw(cx);
    }
    (cx, scale)
}

/// The value at the pointer `share` of the way along the thumb's travel,
/// from the left.
fn at(cx: &mut VisualTestContext, share: f32) -> gpui::Point<Pixels> {
    let b = bounds(cx, "native-slider");
    let thumb = bounds(cx, "native-slider-thumb").size.width;
    let travel = b.size.width - thumb;
    gpui::point(b.left() + thumb * 0.5 + travel * share, b.center().y)
}

fn down(cx: &mut VisualTestContext, at: gpui::Point<Pixels>, button: MouseButton, held: Modifiers) {
    cx.simulate_mouse_move(at, None, held);
    cx.simulate_mouse_down(at, button, held);
    redraw(cx);
}

fn up(cx: &mut VisualTestContext, at: gpui::Point<Pixels>, button: MouseButton) {
    cx.simulate_mouse_up(at, button, Modifiers::none());
    redraw(cx);
}

/// GN-93.1 from left to right and from right to left: each key from 50, and
/// the keys that go on to the window. By gpui-base's rules nothing would
/// happen with Control, nor with `+` and `-`.
#[gpui::test]
fn gtks_keys_step_page_and_go_on(base: &mut TestAppContext) {
    let keys = [
        // The key, the value from left to right, from right to left, and
        // whether the window hears it.
        ("right", 51., 49., false),
        ("left", 49., 51., false),
        ("up", 51., 51., false),
        ("down", 49., 49., false),
        ("+", 51., 51., false),
        ("-", 49., 49., false),
        ("add", 51., 51., false),
        ("subtract", 49., 49., false),
        ("pageup", 60., 60., false),
        ("pagedown", 40., 40., false),
        ("home", 0., 0., false),
        ("end", 100., 100., false),
        ("ctrl-right", 60., 40., false),
        ("ctrl-left", 40., 60., false),
        ("ctrl-up", 60., 60., false),
        ("ctrl-down", 40., 40., false),
        ("ctrl-pageup", 40., 60., false),
        ("ctrl-pagedown", 60., 40., false),
        ("ctrl-home", 50., 50., true),
        ("ctrl-end", 50., 50., true),
        ("shift-right", 50., 50., true),
        ("shift-pageup", 50., 50., true),
        ("shift-home", 50., 50., true),
    ];
    for rtl in [false, true] {
        let mut base = base.clone();
        let (cx, scale) = scale_window(&mut base, 50., rtl);
        focus_next(cx);
        for (key, ltr_value, rtl_value, goes_on) in keys {
            let want = if rtl { rtl_value } else { ltr_value };
            scale.heard.set(0);
            cx.simulate_keystrokes(key);
            assert_eq!(slider_value(cx, &scale.state), want, "{key}, rtl {rtl}");
            assert_eq!(scale.heard.get() == 1, goes_on, "{key} heard, rtl {rtl}");
            cx.update(|window, cx| {
                scale.state.update(cx, |s, cx| s.set_value(50., window, cx));
            });
        }
    }
    base.update(|cx| gpui_base::LayoutDirection::Ltr.set_global(cx));
}

/// GN-93.1 at an end: the value stops there, and the key that changes
/// nothing is used up.
#[gpui::test]
fn gtks_keys_at_an_end_are_used_up(base: &mut TestAppContext) {
    let (cx, scale) = scale_window(base, 97., false);
    focus_next(cx);
    for _ in 0..2 {
        cx.simulate_keystrokes("pageup");
        assert_eq!(slider_value(cx, &scale.state), 100.);
    }
    assert_eq!(scale.heard.get(), 0, "the window hears none of them");
}

/// GN-93.2: a notch moves the value ten steps, from right to left the same
/// way, with Control and Shift too, without the focus and giving none, and
/// the view round the slider stays, at the range's end too; a sideways turn
/// does nothing. gpui-base's slider takes no wheel, and the view would
/// scroll.
#[gpui::test]
fn gtks_wheel_pages_and_the_view_stays(base: &mut TestAppContext) {
    let notch = |x: f32, y: f32| ScrollDelta::Lines(gpui::point(x, y));
    for rtl in [false, true] {
        let mut base = base.clone();
        let (cx, scale) = scale_window(&mut base, 50., rtl);
        let over = bounds(cx, "native-slider").center();
        let turns = [
            (notch(0., 3.), Modifiers::none(), 60.),
            (notch(0., 3.), Modifiers::control(), 70.),
            (notch(0., -3.), Modifiers::shift(), 60.),
            (notch(3., 0.), Modifiers::none(), 60.),
            (notch(0., -9.), Modifiers::none(), 30.),
            (notch(0., -12.), Modifiers::none(), 0.),
            (notch(0., -3.), Modifiers::none(), 0.),
        ];
        for (ix, (delta, modifiers, want)) in turns.into_iter().enumerate() {
            cx.simulate_event(gpui::ScrollEvent {
                position: over,
                delta,
                modifiers,
                touch_phase: gpui::TouchPhase::Moved,
                source: gpui::ScrollSource::Pointer,
            });
            redraw(cx);
            assert_eq!(slider_value(cx, &scale.state), want, "turn {ix}, rtl {rtl}");
            assert_eq!(scale.view.offset().y, px(0.), "turn {ix}: the view stays");
        }
        assert!(!has_focus(cx), "no focus");
    }
    base.update(|cx| gpui_base::LayoutDirection::Ltr.set_global(cx));
}

/// GN-93.3, the primary button: beside the knob the value goes where the
/// pointer is, off the steps, and on with it; a press above the groove and
/// beyond its end counts; on the knob nothing moves, and a drag keeps the
/// pointer's place on it. gpui-base puts the value on a step, and the knob's
/// middle under the pointer at the first move.
#[gpui::test]
fn gtks_press_jumps_off_the_steps_and_drags_on(base: &mut TestAppContext) {
    let (cx, scale) = scale_window(base, 50., false);
    let near = |cx: &mut VisualTestContext, want: f32, what: &str| {
        let value = slider_value(cx, &scale.state);
        assert!((value - want).abs() < 0.1, "{what}: {value}, not {want}");
    };
    let groove = at(cx, 0.803);
    down(cx, groove, MouseButton::Left, Modifiers::none());
    near(cx, 80.3, "at the press");
    assert!(has_focus(cx), "the press gives the focus");
    let on = at(cx, 0.255);
    cx.simulate_mouse_move(on, Some(MouseButton::Left), Modifiers::none());
    redraw(cx);
    near(cx, 25.5, "dragged on");
    up(cx, on, MouseButton::Left);

    let knob = bounds(cx, "native-slider-thumb");
    let side = gpui::point(knob.right() - px(3.), knob.center().y);
    down(cx, side, MouseButton::Left, Modifiers::none());
    near(cx, 25.5, "on the knob");
    let travel = bounds(cx, "native-slider").size.width - knob.size.width;
    let moved = gpui::point(side.x + travel * 0.25, side.y);
    cx.simulate_mouse_move(moved, Some(MouseButton::Left), Modifiers::none());
    redraw(cx);
    near(cx, 50.5, "the knob keeps its place under the pointer");
    up(cx, moved, MouseButton::Left);
    cx.simulate_mouse_move(groove, None, Modifiers::none());
    near(cx, 50.5, "let go");

    let whole = bounds(cx, "native-slider");
    let corner = gpui::point(whole.right() - px(1.), whole.top() + px(1.));
    down(cx, corner, MouseButton::Left, Modifiers::none());
    near(cx, 100., "beyond the groove's end, in the box's corner");
    up(cx, corner, MouseButton::Left);
}

/// GN-93.3 from right to left: the press puts the knob under the pointer
/// there too, 0.2 of the way from the left being 80.
#[gpui::test]
fn gtks_press_from_right_to_left(base: &mut TestAppContext) {
    let (cx, scale) = scale_window(base, 50., true);
    let groove = at(cx, 0.2);
    down(cx, groove, MouseButton::Left, Modifiers::none());
    let value = slider_value(cx, &scale.state);
    up(cx, groove, MouseButton::Left);
    cx.update(|_, cx| gpui_base::LayoutDirection::Ltr.set_global(cx));
    assert!((value - 80.).abs() < 0.1, "{value}");
}

/// GN-93.3: Shift with the primary button, and the middle one, page towards
/// the pointer, with Shift again after 750 ms and every 250 ms to the end;
/// the secondary button's value creeps by a twentieth of a step a frame and
/// stays at the release. Without the code each of them jumps or does nothing.
#[gpui::test]
fn gtks_other_presses_page_and_creep(base: &mut TestAppContext) {
    let (cx, scale) = scale_window(base, 50., false);
    let value = |cx: &mut VisualTestContext| slider_value(cx, &scale.state);
    let right = at(cx, 0.95);
    down(cx, right, MouseButton::Middle, Modifiers::none());
    assert_eq!(value(cx), 60., "the middle button");
    later(cx, 2000);
    assert_eq!(value(cx), 60., "held");
    up(cx, right, MouseButton::Middle);

    down(cx, right, MouseButton::Left, Modifiers::shift());
    assert_eq!(value(cx), 70., "Shift");
    later(cx, 749);
    assert_eq!(value(cx), 70., "before 750 ms");
    for want in [80., 90., 100., 100.] {
        later(cx, if want == 80. { 1 } else { 250 });
        assert_eq!(value(cx), want, "the pages of a held press");
    }
    up(cx, right, MouseButton::Left);

    let left = at(cx, 0.05);
    down(cx, left, MouseButton::Right, Modifiers::none());
    assert_eq!(value(cx), 100., "no jump");
    for _ in 0..20 {
        later(cx, 16);
    }
    assert!((value(cx) - 99.).abs() < 0.01, "20 frames a step");
    up(cx, left, MouseButton::Right);
    later(cx, 16);
    assert!((value(cx) - 99.).abs() < 0.01, "let go");
}

/// GN-93.3: a turn of the wheel between a key and a press, on the slider or
/// beside it, is the last input before the press, so its ring does not show;
/// a key after the turn shows it again. With the presses of buttons alone
/// counted between keys it shows in all four.
#[gpui::test]
fn a_turn_of_the_wheel_ends_what_a_key_began(base: &mut TestAppContext) {
    // Where the wheel turns after the key, and whether a key follows it.
    for (turned, key_again, want) in [
        (None, false, true),
        (Some("slider"), false, false),
        (Some("view"), false, false),
        (Some("slider"), true, true),
    ] {
        let what = format!("turned over {turned:?}, a key again {key_again}");
        let mut base = base.clone();
        let (cx, _) = scale_window(&mut base, 50., false);
        cx.simulate_keystrokes("a");
        if let Some(over) = turned {
            let position = match over {
                "slider" => bounds(cx, "native-slider").center(),
                _ => gpui::point(px(190.), px(150.)),
            };
            cx.simulate_event(gpui::ScrollEvent {
                position,
                delta: ScrollDelta::Lines(gpui::point(0., 3.)),
                modifiers: Modifiers::none(),
                touch_phase: gpui::TouchPhase::Moved,
                source: gpui::ScrollSource::Pointer,
            });
            redraw(cx);
        }
        if key_again {
            cx.simulate_keystrokes("a");
        }
        let on_knob = bounds(cx, "native-slider-thumb").center();
        down(cx, on_knob, MouseButton::Left, Modifiers::none());
        later(cx, 1000);
        assert!(has_focus(cx), "{what}");
        assert_eq!(shown(cx, "native-focus-ring"), want, "{what}");
        up(cx, on_knob, MouseButton::Left);
    }
}

/// GN-93.3: a press of any button gives the focus, its ring shown only where
/// a key was the input before. Without the code no press after a key shows
/// one.
#[gpui::test]
fn gtks_presses_show_the_ring_after_a_key(base: &mut TestAppContext) {
    for button in [MouseButton::Left, MouseButton::Middle, MouseButton::Right] {
        for after_key in [false, true] {
            let mut base = base.clone();
            let (cx, _) = scale_window(&mut base, 50., false);
            if after_key {
                cx.simulate_keystrokes("a");
            }
            let on_knob = bounds(cx, "native-slider-thumb").center();
            down(cx, on_knob, button, Modifiers::none());
            later(cx, 1000);
            assert!(has_focus(cx), "{button:?}");
            assert_eq!(
                shown(cx, "native-focus-ring"),
                after_key,
                "{button:?}, after a key {after_key}"
            );
            up(cx, on_knob, button);
        }
    }
}
