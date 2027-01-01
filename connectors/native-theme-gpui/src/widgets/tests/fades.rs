//! The fades kde-breeze states (the shared specification's §2.5, R13), each
//! widget driven by events in a test window and read at given times; the
//! progress itself is held to Breeze's frames in `frame/tests/measured.rs`.
//! Every fade here takes 100 ms in ten steps.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use gpui::{FocusHandle, Modifiers, MouseButton, ScrollHandle, StatefulInteractiveElement as _};
use gpui_component::input::InputState;
use native_theme::{
    ButtonQuery, Color, Contrast, OsColors, OsSelectionColors, PartStyle, ResolvedTheme, Scheme,
    SystemOverrides, Theme,
};

use super::button::{away, quads_within, same};
use super::*;
use crate::widgets::{Button, ScrollBar, Slider, TextField};

/// kde-breeze under a scheme whose decoration colours differ from its
/// selection's (kde-more.md K172): focus red, hover green, selection blue.
fn told_apart() -> ResolvedTheme {
    let mut colours = OsColors::default();
    colours.selection = Some(OsSelectionColors::new(
        Some(Color::new(0.0, 0.0, 1.0, 1.0)),
        Some(Color::new(1.0, 1.0, 1.0, 1.0)),
        None,
        None,
    ));
    colours.kde_decoration_focus = Some(Color::new(1.0, 0.0, 0.0, 1.0));
    colours.kde_decoration_hover = Some(Color::new(0.0, 1.0, 0.0, 1.0));
    let mut system = SystemOverrides::default();
    system.color_schemes = vec![((Scheme::Light, Contrast::Normal), colours)];
    system.scheme = Some(Scheme::Light);
    Theme::preset(Preset::KdeBreeze)
        .with_system_overrides(system)
        .resolve(&ThemeContext::light())
}

/// `share` of the way from `a` to `b`, in sRGB, each by its alpha.
pub(super) fn mixed(a: Hsla, b: Hsla, share: f32) -> Hsla {
    let [a, b] = [a, b].map(|c| {
        let c = c.to_rgb();
        Color::new(c.r, c.g, c.b, c.a)
    });
    crate::hsla(Color::mix_weighted_srgb(&[(a, 1.0 - share), (b, share)]))
}

/// The colour of the line `part` states.
fn line(part: &PartStyle) -> Hsla {
    crate::line_of(part, "line").expect("a line").1
}

/// The fill `part` states.
fn fill(part: &PartStyle) -> Hsla {
    crate::fill_of(part, "fill")
        .expect("a fill")
        .expect("a fill")
}

/// Whether a line in `colour` is drawn inside `b`: as a border, or round a
/// circle as the shape under the fill.
pub(super) fn lined(cx: &mut VisualTestContext, b: Bounds<Pixels>, colour: Hsla) -> bool {
    quads_within(cx, b).iter().any(|q| {
        if q.border_widths.top.0 > 0.0 {
            return same(q.border_color, colour);
        }
        // The shape under a circle's fill keeps the line's hue as its border,
        // which a fill has none of.
        let of_line = Hsla {
            a: colour.a,
            ..q.border_color
        };
        same(of_line, colour) && q.background.as_solid().is_some_and(|c| same(c, colour))
    })
}

/// The line's colour and width and the fill of each quad inside `b`.
fn strokes(cx: &mut VisualTestContext, b: Bounds<Pixels>) -> Vec<(Hsla, f32, Option<Hsla>)> {
    quads_within(cx, b)
        .iter()
        .map(|q| {
            (
                q.border_color,
                q.border_widths.top.0,
                q.background.as_solid(),
            )
        })
        .collect()
}

/// Whether a fill in `colour` is drawn inside `b`.
pub(super) fn filled(cx: &mut VisualTestContext, b: Bounds<Pixels>, colour: Hsla) -> bool {
    quads_within(cx, b)
        .iter()
        .any(|q| q.background.as_solid().is_some_and(|c| same(c, colour)))
}

/// `ms` pass, and the frame the window asked for is drawn; how many
/// callbacks waited for it.
pub(super) fn pass(cx: &mut VisualTestContext, ms: u64) -> usize {
    cx.executor().advance_clock(Duration::from_millis(ms));
    let asked = next_frame(cx);
    cx.run_until_parked();
    redraw(cx);
    asked
}

fn onto(cx: &mut VisualTestContext, b: Bounds<Pixels>) {
    cx.simulate_mouse_move(b.center(), None, Modifiers::default());
    redraw(cx);
}

pub(super) fn off(cx: &mut VisualTestContext) {
    cx.simulate_mouse_move(point(px(390.), px(390.)), None, Modifiers::default());
    redraw(cx);
}

fn press(cx: &mut VisualTestContext, b: Bounds<Pixels>) {
    cx.simulate_mouse_down(b.center(), MouseButton::Left, Modifiers::default());
    redraw(cx);
}

fn release(cx: &mut VisualTestContext, at: gpui::Point<Pixels>) {
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    redraw(cx);
}

/// A push button "b" under kde-breeze's light scheme, `state` its own.
fn button(cx: &mut TestAppContext, build: fn() -> Button) -> (&mut VisualTestContext, Looks) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let cx = window_with_preset_resolved(cx, &r, Box::new(move |_, _| build().into_any_element()));
    away(cx);
    let at = |state| r.button.body(ButtonQuery::default().state(state));
    let looks = Looks {
        rest: at(WidgetState::NONE),
        hovered: at(WidgetState::HOVER),
        pressed: at(WidgetState::HOVER | WidgetState::PRESSED),
    };
    (cx, looks)
}

struct Looks {
    rest: PartStyle,
    hovered: PartStyle,
    pressed: PartStyle,
}

/// K193: a button's hover line comes in the first frame and leaves in its
/// fade, which asks for its own frames and for none once it has ended.
#[gpui::test]
fn a_buttons_hover_line_comes_at_once_and_fades_out(cx: &mut TestAppContext) {
    let (cx, looks) = button(cx, || Button::new("b").label("B"));
    let b = bounds(cx, "b");
    let (rest, hovered) = (line(&looks.rest), line(&looks.hovered));
    assert!(lined(cx, b, rest), "at rest");
    // What else waits for a frame, the shadows' cache where they are drawn:
    // told before any fade and while none may run.
    cx.update(|_, cx| cx.set_reduce_motion(true));
    redraw(cx);
    pass(cx, 1);
    let idle = pass(cx, 1);
    cx.update(|_, cx| cx.set_reduce_motion(false));
    redraw(cx);
    onto(cx, b);
    assert!(lined(cx, b, hovered), "the first frame under the pointer");
    pass(cx, 200);
    off(cx);
    assert!(lined(cx, b, hovered), "the first frame after it has left");
    let asked = pass(cx, 50);
    assert!(asked > idle, "a running fade asks for the next frame");
    let half = mixed(rest, hovered, 0.5);
    assert!(lined(cx, b, half), "50 ms after: {:?}", quads_within(cx, b));
    assert!(pass(cx, 50) > idle);
    assert!(lined(cx, b, rest), "100 ms after");
    pass(cx, 1);
    assert_eq!(pass(cx, 50), idle, "an ended fade asks for no frame");
}

/// K193: the pressed fill comes in the first frame and leaves from the
/// progress it had reached.
#[gpui::test]
fn a_buttons_pressed_fill_leaves_from_where_it_stood(cx: &mut TestAppContext) {
    let (cx, looks) = button(cx, || Button::new("b").label("B"));
    let b = bounds(cx, "b");
    let (hovered, pressed) = (fill(&looks.hovered), fill(&looks.pressed));
    let half = mixed(hovered, pressed, 0.5);
    onto(cx, b);
    pass(cx, 200);
    press(cx, b);
    assert!(filled(cx, b, pressed), "the first frame pressed");
    pass(cx, 200);
    release(cx, b.center());
    pass(cx, 50);
    assert!(filled(cx, b, half), "50 ms after a whole press");
    pass(cx, 200);
    press(cx, b);
    pass(cx, 50);
    assert!(filled(cx, b, pressed), "held for 50 ms");
    release(cx, b.center());
    assert!(filled(cx, b, half), "released after 50 ms: {half:?}");
    pass(cx, 50);
    assert!(filled(cx, b, hovered), "50 ms after it");
}

/// K193: the fill and the line go each by its own progress.
#[gpui::test]
fn a_buttons_fill_and_line_fade_apart(cx: &mut TestAppContext) {
    let (cx, looks) = button(cx, || Button::new("b").label("B"));
    let b = bounds(cx, "b");
    onto(cx, b);
    pass(cx, 200);
    press(cx, b);
    pass(cx, 200);
    release(cx, b.center());
    pass(cx, 50);
    off(cx);
    pass(cx, 50);
    let half = mixed(line(&looks.rest), line(&looks.hovered), 0.5);
    assert!(filled(cx, b, fill(&looks.rest)), "the fill has ended");
    assert!(lined(cx, b, half), "the line is half way");
    pass(cx, 50);
    assert!(lined(cx, b, line(&looks.rest)), "and ends after it");
}

/// Under less motion every change is at once, and one that starts to ask
/// for it ends a fade in mid-course.
#[gpui::test]
fn less_motion_ends_a_running_fade(cx: &mut TestAppContext) {
    let (cx, looks) = button(cx, || Button::new("b").label("B"));
    let b = bounds(cx, "b");
    onto(cx, b);
    pass(cx, 200);
    off(cx);
    pass(cx, 30);
    cx.update(|_, cx| cx.set_reduce_motion(true));
    redraw(cx);
    assert!(lined(cx, b, line(&looks.rest)), "ended at once");
    onto(cx, b);
    off(cx);
    assert!(lined(cx, b, line(&looks.rest)), "none begins");
}

/// K202: a button disabled and enabled under the pointer changes at once.
#[gpui::test]
fn disabling_is_at_once(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let disabled = Rc::new(Cell::new(false));
    let told = disabled.clone();
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |_, _| {
            Button::new("b")
                .label("B")
                .disabled(told.get())
                .into_any_element()
        }),
    );
    away(cx);
    let b = bounds(cx, "b");
    let at = |state| r.button.body(ButtonQuery::default().state(state));
    onto(cx, b);
    pass(cx, 200);
    for (to, state) in [(true, WidgetState::DISABLED), (false, WidgetState::HOVER)] {
        disabled.set(to);
        cx.update(|window, _| window.refresh());
        redraw(cx);
        let look = at(state);
        assert!(lined(cx, b, line(&look)), "the line, disabled {to}");
        assert!(filled(cx, b, fill(&look)), "the fill, disabled {to}");
    }
}

/// A field "f" over a number from 0 to 10, 5, under `r`, and its state.
fn field<'a>(
    cx: &'a mut TestAppContext,
    r: &ResolvedTheme,
    build: fn(&gpui::Entity<InputState>) -> TextField,
) -> (&'a mut VisualTestContext, gpui::Entity<InputState>) {
    let held: Rc<RefCell<Option<gpui::Entity<InputState>>>> = Rc::default();
    let kept = held.clone();
    let cx = window_with_preset_resolved(
        cx,
        r,
        Box::new(move |window, cx| {
            let state = window.use_keyed_state("state", cx, |window, cx| {
                InputState::new(window, cx)
                    .min(0.)
                    .max(10.)
                    .default_value("5")
            });
            *kept.borrow_mut() = Some(state.clone());
            div()
                .debug_selector(|| "f".into())
                .child(build(&state))
                .into_any_element()
        }),
    );
    off(cx);
    pass(cx, 200);
    let state = held.borrow().clone();
    (cx, state.expect("the field was built"))
}

/// K194: a field's hover and focus lines each both ways, the hover under
/// the focus hidden from the frame that brings it.
#[gpui::test]
fn a_fields_line_fades_by_the_hover_and_the_focus(cx: &mut TestAppContext) {
    let r = told_apart();
    let (cx, state) = field(cx, &r, |state| {
        TextField::input(state, gpui_component::input::Input::new(state))
    });
    let b = bounds(cx, "f");
    let at = |state| line(&r.input.field(state));
    let (rest, hovered, focused) = (
        at(WidgetState::NONE),
        at(WidgetState::HOVER),
        at(WidgetState::FOCUSED),
    );
    onto(cx, b);
    assert!(lined(cx, b, rest), "the fade in starts at rest");
    pass(cx, 50);
    assert!(lined(cx, b, mixed(rest, hovered, 0.5)), "half hovered");
    pass(cx, 50);
    assert!(lined(cx, b, hovered), "hovered");
    cx.update(|window, cx| state.update(cx, |s, cx| s.focus(window, cx)));
    redraw(cx);
    assert!(lined(cx, b, hovered), "the focus starts from the hover");
    pass(cx, 50);
    assert!(lined(cx, b, mixed(hovered, focused, 0.5)), "half focused");
    pass(cx, 50);
    assert!(lined(cx, b, focused), "focused");
}

/// K195: a slider's thumb, the focus lost 50 ms after the pointer: each
/// fade takes over as the one before it ends.
#[gpui::test]
fn a_sliders_thumb_fades_by_each_flag(cx: &mut TestAppContext) {
    let r = told_apart();
    let state = cx.new(|_| SliderState::new().default_value(50.));
    let shown = state.clone();
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |_, _| Slider::new(&shown).w(px(140.)).into_any_element()),
    );
    off(cx);
    focus_next(cx);
    redraw(cx);
    let b = bounds(cx, "native-slider-thumb");
    onto(cx, b);
    pass(cx, 200);
    let at = |state| line(&r.slider.thumb(state));
    let (rest, hovered, focused) = (
        at(WidgetState::NONE),
        at(WidgetState::HOVER),
        at(WidgetState::FOCUSED),
    );
    assert!(lined(cx, b, hovered), "hovered: {:?}", quads_within(cx, b));
    off(cx);
    pass(cx, 50);
    let half = mixed(focused, hovered, 0.5);
    assert!(
        lined(cx, b, half),
        "to the focus: {half:?} in {:?}",
        strokes(cx, b)
    );
    pass(cx, 50);
    assert!(lined(cx, b, focused), "focused");
    cx.update(|window, cx| window.blur(cx));
    redraw(cx);
    pass(cx, 50);
    assert!(lined(cx, b, mixed(rest, focused, 0.5)), "half unfocused");
    pass(cx, 50);
    assert!(lined(cx, b, rest), "at rest");
}

/// Q53 (kde-more.md K1113 to K1116, `SliderInteraction::QSlider`, "The
/// hover"): under kde-breeze the thumb takes its hovered look, which is its
/// focused one (K1115), with the pointer on a corner of its square box
/// outside the round thumb drawn, fading in over 100 ms, half way at 50, and
/// out the same from there (K1116); 1 outside the box, over the rail, the
/// thumb stays at rest.
#[gpui::test]
fn a_sliders_thumb_answers_the_pointer_over_its_whole_box(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    assert_eq!(
        r.slider.interaction,
        Some(native_theme::SliderInteraction::QSlider),
        "precondition: kde-breeze's slider is Qt's"
    );
    let at = |state| line(&r.slider.thumb(state));
    let (rest, hovered) = (at(WidgetState::NONE), at(WidgetState::HOVER));
    assert!(
        same(hovered, at(WidgetState::FOCUSED)),
        "K1115: the hovered look is the focused one"
    );
    assert!(!same(rest, hovered), "precondition: the hover is seen");
    let state = cx.new(|_| SliderState::new().default_value(50.));
    let shown = state.clone();
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |_, _| Slider::new(&shown).w(px(140.)).into_any_element()),
    );
    off(cx);
    pass(cx, 200);
    let b = bounds(cx, "native-slider-thumb");
    let beside = point(b.left() - px(1.), b.center().y);
    cx.simulate_mouse_move(beside, None, Modifiers::default());
    redraw(cx);
    pass(cx, 200);
    assert!(
        lined(cx, b, rest),
        "1 outside the box: at rest, {:?}",
        strokes(cx, b)
    );
    let corner = b.origin + point(px(0.5), px(0.5));
    cx.simulate_mouse_move(corner, None, Modifiers::default());
    redraw(cx);
    assert!(lined(cx, b, rest), "the fade in starts at rest");
    pass(cx, 50);
    assert!(
        lined(cx, b, mixed(rest, hovered, 0.5)),
        "half hovered from the corner: {:?}",
        strokes(cx, b)
    );
    pass(cx, 50);
    assert!(lined(cx, b, hovered), "hovered from the corner");
    cx.simulate_mouse_move(beside, None, Modifiers::default());
    redraw(cx);
    pass(cx, 50);
    assert!(
        lined(cx, b, mixed(hovered, rest, 0.5)),
        "half way back: {:?}",
        strokes(cx, b)
    );
    pass(cx, 50);
    assert!(lined(cx, b, rest), "at rest again");
}

/// Kde-breeze states a slider's thumb round, 9 of its 18 (K1015), at rest,
/// in a fade, held and disabled: the fill and the line of both thumbs of a
/// range. Its shade takes the radii of the same look (`Look::paint`).
#[gpui::test]
fn a_fading_thumb_is_round(cx: &mut TestAppContext) {
    let r = told_apart();
    let stated = r.slider.thumb(WidgetState::NONE);
    assert!(stated.stated.contains(native_theme::PartStated::CORNERS));
    assert_eq!(stated.corners, native_theme::Corners::uniform(9.0));
    let state = cx.new(|_| SliderState::new().default_value(20.0..80.0));
    let disabled = Rc::new(Cell::new(false));
    let (shown, told) = (state.clone(), disabled.clone());
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |_, _| {
            Slider::new(&shown)
                .disabled(told.get())
                .w(px(140.))
                .into_any_element()
        }),
    );
    off(cx);
    let thumbs = ["native-slider-start-thumb", "native-slider-thumb"].map(|name| bounds(cx, name));
    let round = |cx: &mut VisualTestContext, what: &str| {
        for b in thumbs {
            let drawn: Vec<gpui::Quad> = cx.update(|window, _| {
                let b = b.scale(window.scale_factor());
                super::scene_read::scene_quads(window)
                    .into_iter()
                    .filter(|q| b.contains(&q.bounds.center()))
                    .filter(|q| q.bounds.size.width.0 >= b.size.width.0 / 2.0)
                    .filter(|q| q.bounds.size.width.0 <= b.size.width.0 + 2.0)
                    .filter(|q| q.bounds.size.height.0 >= b.size.height.0 / 2.0)
                    .collect()
            });
            assert!(!drawn.is_empty(), "{what}: a thumb is drawn");
            for q in drawn {
                let half = q.bounds.size.width.min(q.bounds.size.height).0 / 2.0;
                let r = q.corner_radii;
                for radius in [r.top_left, r.top_right, r.bottom_right, r.bottom_left] {
                    assert!(
                        radius.0 >= half - 0.51,
                        "{what}: {radius:?} of {half}: {q:?}"
                    );
                }
            }
        }
    };
    round(cx, "at rest");
    for b in thumbs {
        // The shade, a layer towards the lower right drawn in rows of pixels:
        // a square one would cover the box's corner there.
        let (shaded, corner) = cx.update(|window, _| {
            let b = b.scale(window.scale_factor());
            let half = gpui::ScaledPixels(0.5);
            let corner = point(b.right() - half, b.bottom() - half);
            let pieces = super::scene_read::scene_quads(window)
                .into_iter()
                .filter(|q| {
                    let black = |c: Hsla| c.l == 0.0 && c.a > 0.0 && c.a <= 0.126;
                    q.background.as_solid().is_some_and(black) && q.bounds.intersects(&b)
                })
                .map(|q| q.bounds)
                .collect::<Vec<_>>();
            (pieces.len(), pieces.iter().any(|q| q.contains(&corner)))
        });
        assert!(shaded > 0 && !corner, "{shaded} pieces, corner: {corner}");
        onto(cx, b);
        pass(cx, 50);
        round(cx, "in its fade");
        pass(cx, 50);
        press(cx, b);
        round(cx, "held");
        release(cx, b.center());
    }
    off(cx);
    pass(cx, 200);
    disabled.set(true);
    cx.update(|window, _| window.refresh());
    redraw(cx);
    round(cx, "disabled");
}

/// K206: a held thumb keeps its hovered line wherever the pointer is, and
/// loses it in its fade from the release. Under kde-breeze's `QSlider` the
/// press gave the slider the focus (K920), so the thumb is held focused and
/// fades to its focused look (K921).
#[gpui::test]
fn a_held_thumb_stays_hovered(cx: &mut TestAppContext) {
    let r = told_apart();
    let state = cx.new(|_| SliderState::new().default_value(50.));
    let shown = state.clone();
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |_, _| {
            div()
                .pt(px(40.))
                .child(Slider::new(&shown).w(px(140.)))
                .into_any_element()
        }),
    );
    off(cx);
    let b = bounds(cx, "native-slider-thumb");
    onto(cx, b);
    press(cx, b);
    let away = point(b.center().x, px(300.));
    cx.simulate_mouse_move(away, MouseButton::Left, Modifiers::default());
    pass(cx, 200);
    assert!(
        cx.update(|window, cx| window.focused(cx).is_some()),
        "the press focused the slider"
    );
    let held = WidgetState::FOCUSED | WidgetState::HOVER | WidgetState::PRESSED;
    let look = r.slider.thumb(held);
    assert!(lined(cx, b, line(&look)), "held off it");
    assert!(filled(cx, b, fill(&look)), "its pressed fill");
    release(cx, away);
    let rest = line(&r.slider.thumb(WidgetState::FOCUSED));
    pass(cx, 50);
    let half = mixed(rest, line(&look), 0.5);
    assert!(lined(cx, b, half), "half way: {:?}", quads_within(cx, b));
}

/// A held thumb is drawn as the theme states it pressed, over it and off it,
/// whatever `slider.interaction` says (D9): kde-breeze's look, its pressed
/// thumb filled cyan, under `QSlider` (K921) and with the rule taken away,
/// where it was drawn at HOVER, as gpui-component's own thumb, which has no
/// pressed look.
#[gpui::test]
fn a_held_thumb_is_drawn_pressed_under_every_interaction(cx: &mut TestAppContext) {
    use native_theme::{Paint, PartPatch, SliderRule, ThemePatch};
    let cyan = native_theme::Color::new(0.0, 1.0, 1.0, 1.0);
    for qt in [false, true] {
        let mut r = told_apart();
        let thumb = PartPatch::new().fill(Paint::Solid(cyan));
        r.apply_patch(
            &ThemePatch::new().slider(SliderRule::new().states(WidgetState::PRESSED).thumb(thumb)),
        );
        if !qt {
            r.slider.interaction = None;
        }
        let mut app = cx.clone();
        held_thumb(&mut app, &r, qt);
    }
}

/// Holds the thumb of a slider under `r`, `QSlider`'s where `qt`, over it
/// and then off it, and checks it is drawn at PRESSED.
fn held_thumb(cx: &mut TestAppContext, r: &ResolvedTheme, qt: bool) {
    let hovered = r.slider.thumb(WidgetState::HOVER);
    let held = r.slider.thumb(WidgetState::HOVER | WidgetState::PRESSED);
    assert_ne!(fill(&hovered), fill(&held), "precondition");
    let want = fill(&held);
    let state = cx.new(|_| SliderState::new().default_value(50.));
    let shown = state.clone();
    let cx = window_with_preset_resolved(
        cx,
        r,
        Box::new(move |_, _| {
            div()
                .pt(px(40.))
                .child(Slider::new(&shown).w(px(140.)))
                .into_any_element()
        }),
    );
    off(cx);
    let b = bounds(cx, "native-slider-thumb");
    onto(cx, b);
    press(cx, b);
    pass(cx, 200);
    assert!(filled(cx, b, want), "QSlider {qt}: held over it");
    let away = point(b.center().x, px(300.));
    cx.simulate_mouse_move(away, MouseButton::Left, Modifiers::default());
    pass(cx, 200);
    assert!(filled(cx, b, want), "QSlider {qt}: held off it");
    release(cx, away);
}

/// A bar 100 high over a view that takes the focus by a handle, and the
/// handle.
fn bar<'a>(
    cx: &'a mut TestAppContext,
    r: &ResolvedTheme,
) -> (&'a mut VisualTestContext, FocusHandle) {
    let focus = cx.update(|cx| cx.focus_handle());
    let (scroll, view) = (ScrollHandle::new(), focus.clone());
    let cx = window_with_preset_resolved(
        cx,
        r,
        Box::new(move |_, _| {
            div()
                .size(px(100.))
                .relative()
                .track_focus(&view)
                .child(
                    div()
                        .id("view")
                        .size_full()
                        .overflow_y_scroll()
                        .track_scroll(&scroll)
                        .child(div().h(px(400.))),
                )
                .child(
                    ScrollBar::vertical(&scroll)
                        .of_view(&view)
                        .mode(gpui_base::ScrollbarMode::Always),
                )
                .into_any_element()
        }),
    );
    off(cx);
    redraw(cx);
    pass(cx, 200);
    (cx, focus)
}

const THUMB: &str = "native-scroll-bar-vertical-thumb";
const TRACK: &str = "native-scroll-bar-vertical-track";

/// The paths painted inside `b`, each its line's width in device pixels
/// (`None` for a fill) and its colour. kde-breeze's handle ends in quarter
/// ellipses and is painted as paths (`frame::take_paths`, read off a frame
/// painted anew, [`repaint`]).
fn handle_paths(cx: &mut VisualTestContext, b: Bounds<Pixels>) -> Vec<(Option<f32>, Hsla)> {
    crate::widgets::frame::take_paths();
    repaint(cx);
    let paths = crate::widgets::frame::take_paths();
    let b = cx.update(|window, _| b.scale(window.scale_factor()));
    paths
        .into_iter()
        .filter(|(at, ..)| {
            let slack = 0.01;
            at.left().0 >= b.left().0 - slack
                && at.top().0 >= b.top().0 - slack
                && at.right().0 <= b.right().0 + slack
                && at.bottom().0 <= b.bottom().0 + slack
        })
        .map(|(_, width, colour)| (width, colour))
        .collect()
}

/// Whether the handle inside `b` is filled in `colour` ([`handle_paths`]).
fn handle_filled(cx: &mut VisualTestContext, b: Bounds<Pixels>, colour: Hsla) -> bool {
    handle_paths(cx, b)
        .iter()
        .any(|(width, fill)| width.is_none() && same(*fill, colour))
}

/// Whether the handle inside `b` is lined in `colour` ([`handle_paths`]).
fn handle_lined(cx: &mut VisualTestContext, b: Bounds<Pixels>, colour: Hsla) -> bool {
    handle_paths(cx, b)
        .iter()
        .any(|(width, line)| width.is_some() && same(*line, colour))
}

/// K199: the handle fades by the pointer on it, by the pointer on the bar
/// and by the view's focus, each both ways.
#[gpui::test]
fn the_handle_fades_by_each_flag(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let (cx, focus) = bar(cx, &r);
    let thumb = |state| r.scrollbar.thumb(state);
    let unfocused = WidgetState::UNFOCUSED_VIEW;
    let within = WidgetState::HOVER_WITHIN;
    let b = bounds(cx, THUMB);
    let near = |cx: &mut VisualTestContext, colour: Hsla, what: &str| {
        let paths = handle_paths(cx, b);
        assert!(
            handle_filled(cx, b, colour),
            "{what}: {colour:?} in {paths:?}"
        );
    };
    let rest = fill(&thumb(unfocused));
    near(cx, rest, "at rest");
    let track = bounds(cx, TRACK);
    let beside = point(track.center().x, track.bottom() - px(5.));
    cx.simulate_mouse_move(beside, None, Modifiers::default());
    redraw(cx);
    let on_bar = fill(&thumb(unfocused | within));
    pass(cx, 50);
    near(cx, mixed(rest, on_bar, 0.5), "half on the bar");
    pass(cx, 50);
    near(cx, on_bar, "on the bar");
    onto(cx, b);
    let on_thumb = fill(&thumb(unfocused | within | WidgetState::HOVER));
    pass(cx, 50);
    near(cx, mixed(on_bar, on_thumb, 0.5), "half on the handle");
    pass(cx, 50);
    near(cx, on_thumb, "on the handle");
    off(cx);
    pass(cx, 200);
    near(cx, rest, "at rest again");
    cx.update(|window, cx| window.focus(&focus, cx));
    redraw(cx);
    let focused = fill(&thumb(WidgetState::NONE));
    pass(cx, 50);
    near(cx, mixed(rest, focused, 0.5), "half focused");
    pass(cx, 50);
    near(cx, focused, "focused");
}

/// K212: a press on a view's bar gives the view the focus; K206: the held
/// handle keeps its hovered look off the bar until the release, which
/// leaves it as a focused view's.
#[gpui::test]
fn a_pressed_bar_focuses_its_view_and_stays_hovered(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let (cx, focus) = bar(cx, &r);
    let b = bounds(cx, THUMB);
    onto(cx, b);
    press(cx, b);
    assert!(
        cx.update(|window, _| focus.is_focused(window)),
        "the view has the focus"
    );
    let beside = point(px(300.), b.center().y);
    cx.simulate_mouse_move(beside, MouseButton::Left, Modifiers::default());
    redraw(cx);
    pass(cx, 200);
    let held = WidgetState::HOVER_WITHIN | WidgetState::HOVER | WidgetState::PRESSED;
    let look = fill(&r.scrollbar.thumb(held));
    assert!(handle_filled(cx, b, look), "held off the bar");
    release(cx, beside);
    pass(cx, 200);
    let [focused, unfocused] =
        [WidgetState::NONE, WidgetState::UNFOCUSED_VIEW].map(|s| fill(&r.scrollbar.thumb(s)));
    assert!(!same(focused, unfocused), "the two are told apart");
    assert!(
        handle_filled(cx, b, focused),
        "released: {:?}",
        handle_paths(cx, b)
    );
}

/// Without `scrollbar.interaction` (adwaita) a press on the bar is
/// gpui-base's: on the track it moves the handle's middle there and holds
/// nothing, so a move after it drags nothing, and it focuses nothing. Under
/// `QScrollBar` (kde-breeze) it gives the view the focus and the jumped
/// handle follows the pointer until the release (K212, K345, K923).
#[gpui::test]
fn a_track_press_holds_and_focuses_only_under_qscrollbar(cx: &mut TestAppContext) {
    for (preset, qt) in [(Preset::Adwaita, false), (Preset::KdeBreeze, true)] {
        let r = preset_resolved(preset, &ThemeContext::light());
        assert_eq!(
            r.scrollbar.interaction.is_some(),
            qt,
            "{preset:?}: precondition"
        );
        let mut app = cx.clone();
        let (cx, focus) = bar(&mut app, &r);
        let track = bounds(cx, TRACK);
        let x = track.center().x;
        let down = point(x, track.top() + px(60.));
        cx.simulate_mouse_down(down, MouseButton::Left, Modifiers::default());
        redraw(cx);
        let jumped = bounds(cx, THUMB);
        assert!(
            jumped.contains(&down),
            "{preset:?}: the handle under the press"
        );
        let focused = cx.update(|window, _| focus.is_focused(window));
        assert_eq!(focused, qt, "{preset:?}: the view's focus");
        let below = point(x, track.top() + px(80.));
        cx.simulate_mouse_move(below, MouseButton::Left, Modifiers::default());
        redraw(cx);
        let moved = bounds(cx, THUMB).top() != jumped.top();
        assert_eq!(moved, qt, "{preset:?}: the handle followed the pointer");
        release(cx, below);
    }
}

/// The trough of adwaita's floating bar comes with the pointer on the bar
/// and goes with it over the 200 ms its track states. Without the track's
/// fade it was there, and gone, at once.
#[gpui::test]
fn a_floating_bars_trough_fades_with_the_pointer(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    assert!(r.scrollbar.overlay_mode, "precondition");
    let pointed = WidgetState::HOVER_WITHIN | WidgetState::HOVER | WidgetState::UNFOCUSED_VIEW;
    let trough = fill(&r.scrollbar.track(pointed));
    let (cx, _) = bar(cx, &r);
    let strip = Bounds::new(point(px(76.), px(0.)), gpui::size(px(24.), px(100.)));
    assert!(!filled(cx, strip, trough), "at rest");
    cx.simulate_mouse_move(point(px(97.), px(90.)), None, Modifiers::default());
    redraw(cx);
    pass(cx, 100);
    assert!(!filled(cx, strip, trough), "on its way");
    pass(cx, 200);
    assert!(filled(cx, strip, trough), "on the bar");
    off(cx);
    pass(cx, 300);
    assert!(!filled(cx, strip, trough), "off the bar");
}

/// K200: a header's section fades in and out, each pass from its end, and
/// of the sections that go off the last alone is drawn fading.
#[gpui::test]
fn a_headers_sections_fade(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(|_, cx| {
            let parts = crate::widgets::TableParts::of(cx, gpui_component::Size::default());
            let cell = |ix, name: &'static str| {
                div()
                    .w(px(60.))
                    .h(px(20.))
                    .debug_selector(move || name.into())
                    .child(
                        parts
                            .head_cell(ix, "")
                            .paddings(gpui::Edges::all(px(0.)))
                            .on_sort(|_, _, _| {}),
                    )
            };
            div()
                .flex()
                .child(cell(0, "h0"))
                .child(cell(1, "h1"))
                .child(cell(2, "h2"))
                .into_any_element()
        }),
    );
    off(cx);
    pass(cx, 200);
    let cells = ["h0", "h1", "h2"].map(|name| bounds(cx, name));
    let at = |state| fill(&r.list.header(state));
    let (rest, hovered) = (at(WidgetState::NONE), at(WidgetState::HOVER));
    let near = |cx: &mut VisualTestContext, ix: usize, share: f32, what: &str| {
        let want = mixed(rest, hovered, share);
        paints(cx, cells[ix], want, what);
    };
    onto(cx, cells[0]);
    near(cx, 0, 0.0, "the first frame on it");
    pass(cx, 35);
    near(cx, 0, 0.3, "30 ms on it");
    onto(cx, cells[1]);
    near(cx, 0, 1.0, "left, from its end");
    near(cx, 1, 0.0, "the next from its own");
    pass(cx, 55);
    near(cx, 0, 0.4, "going off");
    near(cx, 1, 0.5, "coming on");
    // The one frame the move itself draws.
    cx.simulate_mouse_move(cells[2].center(), None, Modifiers::default());
    near(cx, 0, 0.0, "another has left after it, in the same frame");
    near(cx, 1, 1.0, "which fades in its place");
    pass(cx, 100);
    near(cx, 1, 0.0, "off");
    near(cx, 2, 1.0, "on");
}

/// `colour` fills a quad whose middle lies in `b`.
fn paints(cx: &mut VisualTestContext, b: Bounds<Pixels>, colour: Hsla, what: &str) {
    let fills: Vec<_> = cx.update(|window, _| {
        let b = b.scale(window.scale_factor());
        super::scene_read::scene_quads(window)
            .iter()
            .filter(|q| b.contains(&q.bounds.center()))
            .filter_map(|q| q.background.as_solid())
            .collect()
    });
    assert!(
        fills.iter().any(|c| same(*c, colour)),
        "{what}: {colour:?} in {fills:?}"
    );
}

/// The width of [`tabs`]' bar: 4 px less than its three tabs, 80 wide each
/// under kde-breeze (kde-more.md K257's least width), so the third
/// overflows the strip and the scroll buttons take their room at its end
/// (K815, K1000, K1001); once the third is scrolled into view the first
/// tab's middle still lies in the strip, where the pointer reaches it.
const TABS_WIDE: f32 = 236.0;

/// A kde-breeze bar of three tabs, the third past the strip's end until it
/// is selected, the last one activated selected, `first` at first. The bar
/// is [`TABS_WIDE`] wide.
fn tabs(cx: &mut TestAppContext, first: usize) -> (&mut VisualTestContext, ResolvedTheme) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let selected = Rc::new(Cell::new(first));
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |_, _| {
            let chosen = selected.clone();
            let tabs = ["tab0", "tab1", "tab2"];
            TabBar::new("t")
                .w(px(TABS_WIDE))
                .children(tabs.map(|name| Tab::new(name).debug_selector(|| name.into())))
                .selected_index(selected.get())
                .on_click(move |ix, _, _| chosen.set(*ix))
                .into_any_element()
        }),
    );
    off(cx);
    pass(cx, 200);
    (cx, r)
}

/// K198: an unselected tab's hover fill fades both ways, not in steps, each
/// pass from its end, and of the tabs left the last alone is drawn fading;
/// one that is no longer the selected one fades in under the pointer.
#[gpui::test]
fn a_tabs_hover_fill_fades(cx: &mut TestAppContext) {
    let (cx, r) = tabs(cx, 2);
    let at = |state| fill(&r.tab.tab(state));
    let (rest, hovered) = (at(WidgetState::NONE), at(WidgetState::HOVER));
    let [one, two] = ["tab0", "tab1"].map(|name| bounds(cx, name));
    let near = |cx: &mut VisualTestContext, b, share, what: &str| {
        paints(cx, b, mixed(rest, hovered, share), what);
    };
    onto(cx, one);
    near(cx, one, 0.0, "the first frame on it");
    pass(cx, 35);
    near(cx, one, 0.35, "35 ms on it");
    onto(cx, two);
    near(cx, one, 1.0, "left, from its end");
    near(cx, two, 0.0, "the next from its own");
    pass(cx, 50);
    near(cx, one, 0.5, "going off");
    near(cx, two, 0.5, "coming on");
    // The one frame the move itself draws.
    cx.simulate_mouse_move(point(px(390.), px(390.)), None, Modifiers::default());
    near(cx, one, 0.0, "another has left after it, in the same frame");
    near(cx, two, 1.0, "which fades in its place");
    pass(cx, 100);
    near(cx, two, 0.0, "off");

    onto(cx, one);
    press(cx, one);
    release(cx, one.center());
    pass(cx, 200);
    // The click selects the tab and gives the bar no focus; Tab does
    // (kde-more.md K1009).
    focus_next(cx);
    cx.simulate_keystrokes("right");
    redraw(cx);
    // gpui hovers nothing from a key until the pointer moves again
    // (`Hitbox::is_hovered`). The strip has scrolled the selected tab into
    // view, so the first tab is read again.
    let one = bounds(cx, "tab0");
    onto(cx, one);
    near(cx, one, 0.0, "no longer selected, the pointer on it");
    pass(cx, 60);
    near(cx, one, 0.6, "60 ms after");
}

/// K203: the line under the focused tab's label fades both ways, not in
/// steps, each pass from its end; it goes at once with the selection, and
/// comes under the tab selected in its place.
#[gpui::test]
fn a_tabs_focus_line_fades(cx: &mut TestAppContext) {
    let (cx, r) = tabs(cx, 0);
    let held = r
        .tab
        .tab(WidgetState::SELECTED | WidgetState::FOCUS_VISIBLE);
    let colour = match held.focus.as_deref().map(|f| f.stroke.clone()) {
        Some(native_theme::Stroke::Uniform { color, .. }) => crate::hsla(color),
        other => panic!("kde-breeze states the tab's line: {other:?}"),
    };
    let line = |cx: &mut VisualTestContext| {
        let label = cx.debug_bounds(crate::widgets::tab_bar::TAB_FOCUS_UNDERLINE_SELECTOR)?;
        let quads = cx.update(|window, _| {
            let label = label.scale(window.scale_factor());
            let mut quads = super::scene_read::scene_quads(window);
            quads
                .retain(|q| q.bounds.top() >= label.bottom() && q.bounds.left() < label.center().x);
            quads.retain(|q| q.bounds.right() > label.center().x);
            quads
        });
        let drawn: Vec<_> = quads
            .iter()
            .filter_map(|q| q.background.as_solid())
            .filter(|c| c.a > 0.0 && same(Hsla { a: 1.0, ..*c }, colour))
            .map(|c| c.a)
            .collect();
        Some((label, drawn))
    };
    let near = |cx: &mut VisualTestContext, share: f32, what: &str| {
        let (label, drawn) = line(cx).expect("the line is drawn");
        let close = |a: &f32| (a - share).abs() < 0.01;
        assert!(
            (share == 0.0 && drawn.is_empty()) || drawn.iter().any(close),
            "{what}: {share} in {drawn:?}"
        );
        label
    };
    focus_next(cx);
    cx.simulate_keystrokes("right");
    redraw(cx);
    let one = near(cx, 0.0, "the first frame of the focus");
    pass(cx, 35);
    near(cx, 0.35, "35 ms after");
    cx.simulate_keystrokes("right");
    redraw(cx);
    let two = near(cx, 0.0, "under the next tab, from its own start");
    assert!(two.left() > one.right(), "the line has moved on");
    pass(cx, 40);
    near(cx, 0.4, "40 ms after");
    cx.update(|window, cx| window.blur(cx));
    redraw(cx);
    near(cx, 1.0, "the focus lost, from its end");
    pass(cx, 70);
    near(cx, 0.3, "70 ms after");
    pass(cx, 30);
    assert_eq!(line(cx), None, "gone");
}

/// K205: the line under a check box's and a radio's label comes with any
/// focus and goes with it in its fade, turned round from where it stands,
/// on the last half pixel of the control at scale 2.
#[gpui::test]
fn the_line_under_a_focused_check_label_fades(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    for round in [false, true] {
        let cx = window_with_preset_resolved(
            cx,
            &r,
            Box::new(move |_, _| {
                let control = if round {
                    Radio::new("c").label("Label").into_any_element()
                } else {
                    Checkbox::new("c").label("Label").into_any_element()
                };
                div().flex().child(control).into_any_element()
            }),
        );
        off(cx);
        pass(cx, 200);
        let part = if round {
            r.radio.container(WidgetState::FOCUSED)
        } else {
            r.checkbox.container(WidgetState::FOCUSED)
        };
        let colour = match part.focus.as_deref().map(|f| f.stroke.clone()) {
            Some(native_theme::Stroke::Uniform { color, .. }) => crate::hsla(color),
            other => panic!("kde-breeze states the label's line: {other:?}"),
        };
        let row = bounds(cx, "native-checkbox-row");
        let drawn = |cx: &mut VisualTestContext| -> Vec<(f32, f32, f32)> {
            cx.update(|window, _| {
                let scale = window.scale_factor();
                assert_eq!(scale, 2.0, "the test window's scale");
                let bottom = row.scale(scale).bottom().0;
                super::scene_read::scene_quads(window)
                    .iter()
                    .filter(|q| q.bounds.bottom().0 == bottom && q.bounds.size.height.0 == 1.0)
                    .filter_map(|q| {
                        let c = q.background.as_solid()?;
                        let size = (q.bounds.size.width.0, q.bounds.size.height.0);
                        same(Hsla { a: 1.0, ..c }, colour).then_some((c.a, size.0, size.1))
                    })
                    .collect()
            })
        };
        let near = |cx: &mut VisualTestContext, share: f32, what: &str| {
            let drawn = drawn(cx);
            assert!(
                drawn.iter().any(|(a, ..)| (a - share).abs() < 0.01),
                "round {round}, {what}: {share} in {drawn:?}"
            );
        };
        assert_eq!(drawn(cx), [], "no line at rest");
        focus_next(cx);
        redraw(cx);
        pass(cx, 50);
        near(cx, 0.5, "50 ms after the focus");
        pass(cx, 50);
        near(cx, 1.0, "whole");
        cx.update(|window, cx| window.blur(cx));
        redraw(cx);
        near(cx, 1.0, "the focus lost");
        pass(cx, 30);
        near(cx, 0.7, "30 ms after");
        focus_next(cx);
        redraw(cx);
        near(cx, 0.7, "turned round where it stands");
        pass(cx, 30);
        near(cx, 1.0, "30 ms after it");
    }
}

/// K183: a check box's container keeps its padding round the box and the
/// label, and its least size without a label.
#[gpui::test]
fn a_check_box_is_as_large_as_its_container(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(|_, _| {
            div()
                .flex()
                .items_start()
                .child(Checkbox::new("c"))
                .into_any_element()
        }),
    );
    redraw(cx);
    let row = bounds(cx, "native-checkbox-row");
    let box_ = bounds(cx, "native-checkbox-indicator");
    assert_eq!(row.size, gpui::size(px(20.), px(20.)));
    assert_eq!(box_.origin, point(px(2.), px(2.)), "K183: columns 2 to 17");
}

/// A theme installed in mid-course is drawn at once, its fades at their
/// ends.
#[gpui::test]
fn a_new_theme_ends_a_running_fade(cx: &mut TestAppContext) {
    let (cx, _) = button(cx, || Button::new("b").label("B"));
    let b = bounds(cx, "b");
    onto(cx, b);
    pass(cx, 200);
    off(cx);
    pass(cx, 30);
    let dark = preset_resolved(Preset::KdeBreeze, &ThemeContext::dark());
    let applied = cx.update(|_, cx| crate::apply(&dark, cx));
    assert_eq!(applied, Ok(()), "the theme maps");
    redraw(cx);
    let rest = dark
        .button
        .body(ButtonQuery::default().state(WidgetState::NONE));
    assert!(lined(cx, b, line(&rest)), "{:?}", quads_within(cx, b));
}

/// A new theme ends a check's change too, and the fade of the line under
/// the label.
#[gpui::test]
fn a_new_theme_ends_a_running_check(cx: &mut TestAppContext) {
    for round in [false, true] {
        let on = Rc::new(Cell::new(false));
        let told = on.clone();
        let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
        let cx = window_with_preset_resolved(
            cx,
            &r,
            Box::new(move |_, _| {
                let on = told.get();
                let control = if round {
                    Radio::new("c").label("L").checked(on).into_any_element()
                } else {
                    Checkbox::new("c").label("L").checked(on).into_any_element()
                };
                div().flex().child(control).into_any_element()
            }),
        );
        off(cx);
        focus_next(cx);
        on.set(true);
        cx.update(|window, _| window.refresh());
        redraw(cx);
        pass(cx, 30);
        let drawn = |cx: &mut VisualTestContext| {
            cx.update(|window, _| format!("{:#?}", super::scene_read::scene_quads(window)))
        };
        let light = drawn(cx);
        let dark = preset_resolved(Preset::KdeBreeze, &ThemeContext::dark());
        let applied = cx.update(|_, cx| crate::apply(&dark, cx));
        assert_eq!(applied, Ok(()), "the theme maps");
        redraw(cx);
        let at_once = drawn(cx);
        assert!(
            at_once != light,
            "round {round}: the new theme is not drawn"
        );
        pass(cx, 200);
        let whole = drawn(cx);
        assert!(
            at_once == whole,
            "round {round}: {at_once}\nin the end {whole}"
        );
    }
}

/// R13: a part that states it has no fades changes at once, and its
/// transition is not read, where no widget draws fades for it either.
#[gpui::test]
fn a_part_that_states_no_fades_changes_at_once(cx: &mut TestAppContext) {
    use crate::widgets::{DropDown, DropDownState};
    use gpui_component::searchable_list::SearchableVec;
    use native_theme::{ComboBoxRule, PartPatch, Timing, Transition};
    let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let part = PartPatch::new().fades(None).transition(Some(Transition {
        duration_ms: 200,
        delay_ms: 0,
        timing: Timing::Linear,
    }));
    r.apply_patch(&native_theme::ThemePatch::new().combo_box(ComboBoxRule::new().field(part)));
    let at = |state| r.combo_box.field(state);
    assert!(
        at(WidgetState::HOVER)
            .transition
            .is_some_and(|t| t.duration_ms == 200)
    );
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |window, cx| {
            let state = window.use_keyed_state("state", cx, |window, cx| {
                let rows = SearchableVec::new(vec!["One", "Two"]);
                DropDownState::new(rows, Vec::new(), window, cx)
            });
            DropDown::new(&state).id("dd").into_any_element()
        }),
    );
    off(cx);
    pass(cx, 300);
    let b = bounds(cx, "dd");
    let (rest, hovered) = (line(&at(WidgetState::NONE)), line(&at(WidgetState::HOVER)));
    assert!(!same(rest, hovered), "the line changes");
    for (state, colour) in [("entered", hovered), ("left", rest)] {
        match state {
            "entered" => onto(cx, b),
            _ => off(cx),
        }
        let drawn = strokes(cx, b);
        assert!(lined(cx, b, colour), "{state}: {colour:?} in {drawn:?}");
        pass(cx, 300);
        assert!(lined(cx, b, colour), "{state}, 300 ms after");
    }
}

/// K199: half-way onto the handle of a view without the focus its line is
/// more than half the hovered one, as the idle line weighs
/// `scrollbar.idle_line_weight` of its share.
#[gpui::test]
fn the_handles_line_leaves_its_idle_look_faster(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let (cx, _) = bar(cx, &r);
    let b = bounds(cx, THUMB);
    let track = bounds(cx, TRACK);
    let beside = point(track.center().x, track.bottom() - px(5.));
    cx.simulate_mouse_move(beside, None, Modifiers::default());
    redraw(cx);
    pass(cx, 200);
    let idle = WidgetState::UNFOCUSED_VIEW | WidgetState::HOVER_WITHIN;
    let at = |state| line(&r.scrollbar.thumb(state));
    let (idle, hovered) = (at(idle), at(idle | WidgetState::HOVER));
    assert!(handle_lined(cx, b, idle), "idle: {:?}", handle_paths(cx, b));
    onto(cx, b);
    pass(cx, 50);
    let weight = r.scrollbar.idle_line_weight.expect("the theme states it");
    let share = 0.5 / (0.5 * weight + 0.5);
    let (linear, weighed) = (mixed(idle, hovered, 0.5), mixed(idle, hovered, share));
    assert!(!same(linear, weighed), "the two are told apart");
    assert!(
        handle_lined(cx, b, weighed),
        "{weighed:?}: {:?}",
        handle_paths(cx, b)
    );
}

/// K193: a tool bar button's line leaves in its fade, as a push button's.
#[gpui::test]
fn a_tool_bar_buttons_line_fades_out(cx: &mut TestAppContext) {
    let (cx, _) = button(cx, || Button::new("b").label("B").toolbar());
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let b = bounds(cx, "b");
    let at = |state| line(&r.toolbar.button(state));
    let (rest, hovered) = (at(WidgetState::NONE), at(WidgetState::HOVER));
    onto(cx, b);
    assert!(lined(cx, b, hovered), "the first frame under the pointer");
    pass(cx, 200);
    off(cx);
    pass(cx, 50);
    let half = mixed(rest, hovered, 0.5);
    assert!(lined(cx, b, half), "half: {:?}", quads_within(cx, b));
    pass(cx, 50);
    assert!(!lined(cx, b, half) && !lined(cx, b, hovered), "gone");
}

/// K186, K196: a check box's hovered line leaves at once, and comes again
/// from the progress its fade still holds when the pointer is back half-way.
#[gpui::test]
fn a_check_boxs_hover_line_comes_back_from_its_progress(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(|_, _| Checkbox::new("c").into_any_element()),
    );
    off(cx);
    let b = bounds(cx, "native-checkbox-row");
    let at = |state| line(&r.checkbox.indicator(state));
    let (rest, hovered) = (at(WidgetState::NONE), at(WidgetState::HOVER));
    assert!(lined(cx, b, rest), "at rest");
    onto(cx, b);
    pass(cx, 200);
    assert!(lined(cx, b, hovered), "hovered");
    off(cx);
    pass(cx, 50);
    let near = |cx: &mut VisualTestContext, share: f32, what: &str| {
        // The hovered line is laid over the resting one by its share.
        let whole = |c: Hsla| Hsla { a: 1.0, ..c };
        let drawn = strokes(cx, b);
        let over = drawn
            .iter()
            .find(|(c, ..)| c.a > 0.0 && same(whole(*c), whole(hovered)))
            .map_or(0.0, |(c, ..)| c.a);
        assert!((over - share).abs() < 0.01, "{what}: {share} in {drawn:?}");
        assert!(share >= 1.0 || lined(cx, b, rest), "{what}: {drawn:?}");
    };
    near(cx, 0.0, "gone at once");
    onto(cx, b);
    near(cx, 0.5, "back at the progress held");
    pass(cx, 20);
    near(cx, 0.7, "20 ms after");
    pass(cx, 30);
    near(cx, 1.0, "whole again");
}

/// K162, K194: the frame round a view is hovered with the pointer on the
/// view and focused with the view, each line in its fade; disabled it
/// follows neither.
#[gpui::test]
fn a_views_frame_fades_by_the_hover_and_the_focus(cx: &mut TestAppContext) {
    use crate::widgets::ViewFrame;
    let r = told_apart();
    let focus = cx.update(|cx| cx.focus_handle());
    let disabled = Rc::new(Cell::new(false));
    let (view, told) = (focus.clone(), disabled.clone());
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |_, _| {
            let rows = div()
                .flex_1()
                .track_focus(&view)
                .debug_selector(|| "rows".into());
            ViewFrame::new("v")
                .of_view(&view)
                .disabled(told.get())
                .size(px(100.))
                .child(rows)
                .into_any_element()
        }),
    );
    off(cx);
    pass(cx, 200);
    let (b, rows) = (bounds(cx, "v-frame"), bounds(cx, "rows"));
    let part = r.list.container(WidgetState::NONE);
    let inside = crate::stroke_width_of(&part).unwrap_or_default() + part.padding.left;
    assert_eq!(rows.left() - b.left(), px(inside), "the line, the padding");
    let at = |state| line(&r.list.container(state));
    let (rest, hovered, focused) = (
        at(WidgetState::NONE),
        at(WidgetState::HOVER),
        at(WidgetState::FOCUSED),
    );
    assert!(lined(cx, b, rest), "at rest");
    onto(cx, b);
    pass(cx, 50);
    assert!(lined(cx, b, mixed(rest, hovered, 0.5)), "half hovered");
    pass(cx, 50);
    cx.update(|window, cx| window.focus(&focus, cx));
    redraw(cx);
    pass(cx, 50);
    assert!(lined(cx, b, mixed(hovered, focused, 0.5)), "half focused");
    pass(cx, 50);
    assert!(lined(cx, b, focused), "focused");
    disabled.set(true);
    cx.update(|window, _| window.refresh());
    redraw(cx);
    assert!(lined(cx, b, at(WidgetState::DISABLED)), "disabled, at once");
}

/// windows.md E132: a push button and a segment whose fades name the fill
/// alone, one for the pointer and one for `DISABLED`, mix their fill on the
/// way and change their line at once. Without its fades drawn a segment's
/// fill, and a disabled button's, were at their end in the first frame.
#[gpui::test]
fn a_stated_fill_fades_and_the_line_changes_at_once(cx: &mut TestAppContext) {
    use crate::widgets::{Segment, SegmentedControl};
    use native_theme::{
        ButtonRule, FadeDrawn, FlagFade, Paint, PartPatch, PartStated, SegmentedControlRule,
        Stroke, ThemePatch, Timing, Transition,
    };
    let fade = |flag| {
        let transition = Transition {
            duration_ms: 100,
            delay_ms: 0,
            timing: Timing::Linear,
        };
        let (none, both) = (WidgetState::NONE, FadeDrawn::Both);
        FlagFade::new(flag, none, PartStated::FILL, both, transition).layered()
    };
    let fades = [fade(WidgetState::HOVER), fade(WidgetState::DISABLED)];
    let [plain, over, gone] = [[0.8, 0.8, 0.8], [0.8, 0.2, 0.2], [0.2, 0.2, 0.8]]
        .map(|[r, g, b]| Color::new(r, g, b, 1.0));
    let [line, line_over] = [0.0, 0.4].map(|g| Color::new(0.0, g, 0.0, 1.0));
    let look = |fill, line| {
        let part = PartPatch::new().fill(Paint::Solid(fill));
        part.stroke(Stroke::uniform(1.0, line))
    };
    let states = [
        (
            WidgetState::NONE,
            look(plain, line).fades(Some(fades.into())),
        ),
        (WidgetState::HOVER, look(over, line_over)),
        (WidgetState::DISABLED, look(gone, line)),
    ];
    let mut r = preset_resolved(Preset::Windows11, &ThemeContext::light());
    for (state, look) in states {
        let segment = SegmentedControlRule::new()
            .states(state)
            .segment(look.clone());
        let button = ButtonRule::new().states(state).body(look);
        r.apply_patch(&ThemePatch::new().button(button).segmented_control(segment));
    }
    // No outline of the track's, which would be the segments' alone.
    r.apply_patch(&ThemePatch::new().segmented_control(
        SegmentedControlRule::new().track(PartPatch::new().stroke(Stroke::None)),
    ));
    let disabled = Rc::new(Cell::new(false));
    let told = disabled.clone();
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |_, _| {
            let segments = ["One", "Two"].into_iter().enumerate().map(|(ix, label)| {
                Segment::new(label)
                    .disabled(told.get())
                    .debug_selector(move || format!("seg-{ix}"))
            });
            div()
                .flex()
                .flex_col()
                .child(Button::new("b").label("B").disabled(told.get()))
                .child(SegmentedControl::new("seg").segments(segments))
                .into_any_element()
        }),
    );
    off(cx);
    pass(cx, 300);
    let [plain, over, gone, line_over] = [plain, over, gone, line_over].map(crate::hsla);
    for name in ["b", "seg-1"] {
        disabled.set(false);
        cx.update(|window, _| window.refresh());
        off(cx);
        pass(cx, 300);
        let b = bounds(cx, name);
        assert!(filled(cx, b, plain), "{name}: at rest");
        onto(cx, b);
        assert!(filled(cx, b, plain), "{name}: the fill, the first frame");
        assert!(lined(cx, b, line_over), "{name}: the line, at once");
        pass(cx, 50);
        assert!(filled(cx, b, mixed(plain, over, 0.5)), "{name}: half way");
        pass(cx, 100);
        assert!(filled(cx, b, over), "{name}: hovered");
        off(cx);
        pass(cx, 300);
        disabled.set(true);
        cx.update(|window, _| window.refresh());
        redraw(cx);
        assert!(filled(cx, b, plain), "{name}: disabled, the first frame");
        pass(cx, 50);
        assert!(filled(cx, b, mixed(plain, gone, 0.5)), "{name}: half off");
        pass(cx, 100);
        assert!(filled(cx, b, gone), "{name}: disabled");
    }
}

/// Every fade the presets state is drawn; one that nothing can draw, or
/// that names what its part does not mix, is named.
#[test]
fn a_fade_that_is_not_drawn_is_named() {
    use native_theme::{FadeDrawn, FlagFade, PartPatch, PartStated, Timing, Transition};
    let homes = |r: &ResolvedTheme| -> Vec<_> {
        crate::widgets::fades_unmapped(r)
            .iter()
            .map(crate::Unmapped::home)
            .collect()
    };
    for preset in Preset::ALL {
        for context in [ThemeContext::light(), ThemeContext::dark()] {
            let undrawn = homes(&preset_resolved(*preset, &context));
            assert!(undrawn.is_empty(), "{preset:?}: {undrawn:?}");
        }
    }
    let fade = |properties, timing| {
        let transition = Transition {
            duration_ms: 100,
            delay_ms: 0,
            timing,
        };
        let none = WidgetState::NONE;
        FlagFade::new(
            WidgetState::HOVER,
            none,
            properties,
            FadeDrawn::Both,
            transition,
        )
    };
    let patch = |fade: FlagFade| PartPatch::new().fades(Some([fade].into()));
    let corners = patch(fade(PartStated::CORNERS, Timing::Linear));
    let steps = patch(fade(PartStated::FILL, Timing::Steps(0)));
    let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    r.apply_patch(
        &native_theme::ThemePatch::new()
            .list(native_theme::ListRule::new().header(corners))
            .slider(native_theme::SliderRule::new().thumb(steps)),
    );
    assert_eq!(homes(&r), ["slider.thumb.fades", "list.header.fades"]);

    // A variant of the button alone, and the parts drawn without fades.
    let drawable = || patch(fade(PartStated::FILL, Timing::Linear));
    let steps = patch(fade(PartStated::FILL, Timing::Steps(0)));
    let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    r.apply_patch(
        &native_theme::ThemePatch::new()
            .button(
                native_theme::ButtonRule::new()
                    .variant(native_theme::ButtonVariant::Flat)
                    .body(steps),
            )
            .combo_box(native_theme::ComboBoxRule::new().list(drawable()))
            .menu(native_theme::MenuRule::new().panel(drawable()))
            .sidebar(native_theme::SidebarRule::new().item(drawable()))
            .tag(native_theme::TagRule::new().container(drawable()))
            .breadcrumb(
                native_theme::BreadcrumbRule::new()
                    .container(drawable())
                    .item(drawable()),
            ),
    );
    assert_eq!(
        homes(&r),
        [
            "button.body.fades",
            "combo_box.list.fades",
            "menu.panel.fades",
            "breadcrumb.container.fades",
            "breadcrumb.item.fades",
            "sidebar.item.fades",
            "tag.container.fades",
        ]
    );
}

/// Holds that a mark in `colour` is drawn inside `b`, read from the painted
/// paths, which official GPUI does not give.
#[cfg(feature = "gpui-fast")]
fn inked(cx: &mut VisualTestContext, b: Bounds<Pixels>, colour: Hsla, what: &str) {
    let drawn: Vec<Hsla> = cx.update(|window, _| {
        let b = b.scale(window.scale_factor());
        super::scene_read::scene_paths(window)
            .into_iter()
            .filter(|(path, _)| b.contains(&path.center()))
            .filter_map(|(_, colour)| colour)
            .collect()
    });
    assert!(
        drawn.iter().any(|c| same(*c, colour)),
        "{what}: {colour:?} in {drawn:?}"
    );
}

/// K203: an editable combo box's arrow fades to its hovered colour and
/// back, with the pointer on its column alone, and is disabled at once.
/// GPUI Fast only.
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn an_editable_drop_downs_arrow_fades(cx: &mut TestAppContext) {
    use crate::widgets::{DropDownState, EditableDropDown};
    use gpui_component::searchable_list::SearchableVec;
    let r = told_apart();
    let disabled = Rc::new(Cell::new(false));
    let told = disabled.clone();
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |window, cx| {
            let state = window.use_keyed_state("state", cx, |window, cx| {
                let rows = SearchableVec::new(vec!["One", "Two"]);
                DropDownState::new(rows, Vec::new(), window, cx)
            });
            let input = window.use_keyed_state("text", cx, InputState::new);
            EditableDropDown::new(&state, &input)
                .id("ec")
                .disabled(told.get())
                .into_any_element()
        }),
    );
    off(cx);
    let (whole, arrow) = (bounds(cx, "ec"), bounds(cx, "ec-arrow"));
    let at = |state| crate::icon_color(&r.combo_box.edit_chevron(state));
    let (rest, hovered) = (at(WidgetState::NONE), at(WidgetState::HOVER));
    inked(cx, arrow, rest, "at rest");
    onto(cx, whole);
    pass(cx, 200);
    inked(cx, arrow, rest, "the pointer on the field elsewhere");
    onto(cx, arrow);
    inked(cx, arrow, rest, "the first frame on it");
    pass(cx, 50);
    inked(cx, arrow, mixed(rest, hovered, 0.5), "half hovered");
    pass(cx, 50);
    inked(cx, arrow, hovered, "hovered");
    off(cx);
    inked(cx, arrow, hovered, "left, from its end");
    pass(cx, 50);
    inked(cx, arrow, mixed(rest, hovered, 0.5), "half left");
    disabled.set(true);
    cx.update(|window, _| window.refresh());
    redraw(cx);
    inked(cx, arrow, at(WidgetState::DISABLED), "disabled, at once");
}

/// K203: a number field's arrow fades to its hovered colour and back, and
/// takes the disabled one at its bound at once.
/// GPUI Fast only.
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn a_step_arrow_fades(cx: &mut TestAppContext) {
    let r = told_apart();
    let (cx, state) = field(cx, &r, TextField::number);
    let up = bounds(cx, "native-step-up");
    let at = |state| crate::icon_color(&r.input.step_arrow(state));
    let (rest, hovered, bound) = (
        at(WidgetState::NONE),
        at(WidgetState::HOVER),
        at(WidgetState::DISABLED),
    );
    let inked = |cx: &mut VisualTestContext, colour, what: &str| inked(cx, up, colour, what);
    inked(cx, rest, "at rest");
    onto(cx, up);
    pass(cx, 50);
    inked(cx, mixed(rest, hovered, 0.5), "half hovered");
    pass(cx, 50);
    inked(cx, hovered, "hovered");
    cx.update(|window, cx| state.update(cx, |s, cx| s.set_value("10", window, cx)));
    redraw(cx);
    inked(cx, bound, "at its bound");
    pass(cx, 200);
    cx.update(|window, cx| state.update(cx, |s, cx| s.set_value("5", window, cx)));
    redraw(cx);
    inked(cx, rest, "off its bound under the pointer");
    pass(cx, 50);
    inked(cx, mixed(rest, hovered, 0.5), "half hovered again");
}

/// K243: a [`crate::widgets::NumberFieldState`]'s arrow at the range's end
/// is drawn at its bound whatever the decimal separator: the number is
/// judged, not its text, which gpui-base reads with `.` alone.
/// GPUI Fast only.
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn a_number_fields_arrow_at_its_end_is_drawn_at_its_bound(cx: &mut TestAppContext) {
    use crate::widgets::NumberFieldState;
    let r = told_apart();
    let cx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(|window, cx| {
            let state = window.use_keyed_state("spin", cx, |window, cx| {
                NumberFieldState::new(10.0, 0.0..=10.0, window, cx)
                    .decimals(2)
                    .decimal_separator(',')
            });
            div()
                .w(px(120.))
                .h(px(32.))
                .child(TextField::number_field(&state))
                .into_any_element()
        }),
    );
    redraw(cx);
    redraw(cx);
    let at = |state| crate::icon_color(&r.input.step_arrow(state));
    let (up, down) = (bounds(cx, "native-step-up"), bounds(cx, "native-step-down"));
    inked(cx, up, at(WidgetState::DISABLED), "the up arrow at 10,00");
    inked(cx, down, at(WidgetState::NONE), "the down arrow at 10,00");
}
