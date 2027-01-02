//! Where the fill of a part ends under its line (kde-more.md K215, K216):
//! at the line's centre line where it is `Center`, at its inner edge where
//! it is `Outside`, read from the painted scene of the widgets that state
//! such a line.

use native_theme::{PartStyle, Stroke, StrokeAlign, StyleQuery};

use super::*;
use crate::fill_of;
use crate::widgets::stroke_sides_of;

/// A window drawing `build` under kde-breeze in `ctx`, the pointer away
/// from it.
fn breeze<'a>(
    cx: &'a mut TestAppContext,
    ctx: &ThemeContext,
    build: impl Fn() -> AnyElement + 'static,
) -> &'a mut VisualTestContext {
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ctx.clone())),
        Box::new(move |_, _| build()),
    );
    cx.simulate_mouse_move(point(px(500.), px(400.)), None, Modifiers::default());
    redraw(cx);
    cx
}

/// That `part`, a fill and a line of one colour and width, on every side or
/// on some (a selected tab open to its page, K249), the top one of them, is
/// painted on the box `selector`: a line in its colour on the box, as wide
/// as gpui lays it on device pixels, which has no fill of its own, and the
/// fill on the box less the line's share at the top: whole device pixels
/// past it, and the device row it ends in by the share it covers, or, for
/// a box painted in its indicator's passes, a path ending at the share.
fn ends_as_stated(
    cx: &mut VisualTestContext,
    selector: &'static str,
    part: &PartStyle,
    what: &str,
) {
    let b = bounds(cx, selector);
    let align = match &part.stroke {
        Stroke::Uniform { align, .. } => *align,
        Stroke::Complex(sides) => sides.align,
        other => panic!("{what}: no line: {other:?}"),
    };
    let sides = stroke_sides_of(part, "part").unwrap_or_default();
    let Some((colour, width)) = sides[0] else {
        panic!("{what}: no line");
    };
    let fill = fill_of(part, "part").ok().flatten();
    assert!(fill.is_some(), "{what}: no fill");
    // The line's outer edge lies in from the box by its stated inset less
    // half its width (`PartStyle::stroke_inset`), at the box without one.
    let outer = match part.stroke_inset {
        Some(inset) => inset - width / 2.,
        None => 0.,
    };
    let share = match align {
        StrokeAlign::Center => outer + width / 2.,
        StrokeAlign::Outside => outer + width,
        _ => outer,
    };
    crate::widgets::frame::take_paths();
    repaint(cx);
    let paths = crate::widgets::frame::take_paths();
    let (line_fill, ends, bands, scale, device_box) = cx.update(|window, _| {
        let scale = window.scale_factor();
        let b = b.scale(scale);
        let quads = scene_quads(window);
        // gpui lays a line on whole device pixels, at least one, halves
        // toward zero (gpui 0.3.0 `Window::paint_quad`,
        // `round_stroke_to_device_pixel`).
        let device = ((width * scale).abs() - 0.5).ceil().max(1.0);
        let line = quads
            .iter()
            .find(|q| q.bounds == b && q.border_widths.top.0 == device && q.border_color == colour);
        let top = |q: &gpui::Quad| (q.bounds.origin.y.0 - b.origin.y.0) / scale;
        let ends: Vec<f32> = quads
            .iter()
            .filter(|q| q.background.as_solid() == fill && q.border_widths.top.0 == 0.)
            .filter(|q| b.contains(&q.bounds.origin))
            .map(top)
            .collect();
        // The device row the fill ends in, by the share it covers: a ring
        // one device pixel wide in the fill's colour (`Look::paint_fill`).
        let bands: Vec<(f32, f32)> = quads
            .iter()
            .filter(|q| q.background.is_transparent() && q.border_widths.top.0 == 1.)
            .filter(|q| {
                fill.is_some_and(|fill| {
                    let c = q.border_color;
                    (c.h, c.s, c.l) == (fill.h, fill.s, fill.l)
                })
            })
            .filter(|q| b.contains(&q.bounds.origin))
            .map(|q| (top(q), q.border_color.a))
            .collect();
        (
            line.map(|q| q.background.is_transparent()),
            ends,
            bands,
            scale,
            b,
        )
    });
    assert_eq!(line_fill, Some(true), "{what}: a line of its own");
    let at = share * scale;
    // A box painted in its indicator's passes ends a fill that ends within
    // a device pixel there, as a path (`Look::fine`), where a share of the
    // pixel would show outside a line 1 px wide.
    let fine = at.fract() > 0.0
        && paths.iter().any(|(path, width, colour)| {
            let ends_at = [
                path.origin.x.0 - device_box.origin.x.0,
                path.origin.y.0 - device_box.origin.y.0,
                device_box.right().0 - path.right().0,
                device_box.bottom().0 - path.bottom().0,
            ];
            width.is_none()
                && fill == Some(*colour)
                && ends_at.iter().all(|end| (end - at).abs() < 0.01)
        });
    if fine {
        return;
    }
    // Where the line's centre or inner edge falls inside a device pixel, the
    // fill covers the pixels past it whole and that one by its share, as an
    // antialiased rect (kde-more.md K215, K216).
    let whole = at.ceil() / scale;
    assert!(
        ends.contains(&whole),
        "{what}: the fill whole {whole} under the line ({share} at the line), not {ends:?}"
    );
    if at.fract() > 0.0 {
        let alpha = fill.map_or(0.0, |fill| fill.a) * (at.ceil() - at);
        let row = at.floor() / scale;
        assert!(
            bands
                .iter()
                .any(|&(top, a)| top == row && (a - alpha).abs() < 1e-4),
            "{what}: the fill's row at {row} by {alpha}, not {bands:?}"
        );
    }
}

fn contexts() -> [ThemeContext; 2] {
    [ThemeContext::light(), ThemeContext::dark()]
}

/// The groove under the filled part, each with its line (kde.md B3).
#[gpui::test]
fn a_progress_bars_groove_and_its_filled_part_have_their_lines(cx: &mut TestAppContext) {
    for ctx in contexts() {
        let r = preset_resolved(Preset::KdeBreeze, &ctx);
        let cx = breeze(cx, &ctx, || {
            ProgressBar::new("p").value(40.).into_any_element()
        });
        let what = format!("{:?}", ctx.scheme);
        let (track, fill) = (
            r.progress_bar.track(WidgetState::NONE),
            r.progress_bar.fill(WidgetState::NONE),
        );
        ends_as_stated(cx, "native-progress", &track, &what);
        ends_as_stated(cx, "native-progress-fill", &fill, &what);
    }
}

#[gpui::test]
fn a_disabled_indicators_fill_ends_under_its_line(cx: &mut TestAppContext) {
    for ctx in contexts() {
        let r = preset_resolved(Preset::KdeBreeze, &ctx);
        for (round, checked) in [(false, false), (false, true), (true, false), (true, true)] {
            let cx = breeze(cx, &ctx, move || {
                if round {
                    let radio = Radio::new("r").checked(checked).disabled(true);
                    radio.into_any_element()
                } else {
                    let check = Checkbox::new("c").checked(checked).disabled(true);
                    check.into_any_element()
                }
            });
            let at = crate::widgets::checked_disabled(checked, true);
            let part = if round {
                r.radio.indicator(at)
            } else {
                r.checkbox.indicator(at)
            };
            let what = format!("{:?} round {round} {at:?}", ctx.scheme);
            ends_as_stated(cx, "native-checkbox-indicator", &part, &what);
        }
    }
}

#[gpui::test]
fn a_switchs_fills_end_under_their_lines(cx: &mut TestAppContext) {
    for ctx in contexts() {
        let r = preset_resolved(Preset::KdeBreeze, &ctx);
        for (checked, disabled) in [(false, false), (true, false), (false, true), (true, true)] {
            let cx = breeze(cx, &ctx, move || {
                Switch::new("s")
                    .checked(checked)
                    .disabled(disabled)
                    .into_any_element()
            });
            let at = crate::widgets::checked_disabled(checked, disabled);
            let what = format!("{:?} {at:?}", ctx.scheme);
            ends_as_stated(cx, "native-switch-track", &r.switch.track(at), &what);
            ends_as_stated(cx, "native-switch-thumb", &r.switch.thumb(at), &what);
        }
    }
}

/// kde.md D39, kde-more.md K223: the off track's line and the thumb's turn
/// the Button set's DecorationHover under the pointer, from the Disabled
/// group on a disabled switch, and with the keyboard's focus; the on
/// track's stays.
#[gpui::test]
fn a_switchs_lines_answer_the_pointer_and_the_keyboard(cx: &mut TestAppContext) {
    let ctx = ThemeContext::light();
    let r = preset_resolved(Preset::KdeBreeze, &ctx);
    for (checked, disabled) in [(false, false), (true, false), (false, true), (true, true)] {
        let cx = breeze(cx, &ctx, move || {
            Switch::new("s")
                .checked(checked)
                .disabled(disabled)
                .into_any_element()
        });
        let at = crate::widgets::checked_disabled(checked, disabled);
        let shows = |cx: &mut VisualTestContext, state: WidgetState| {
            let what = format!("{state:?}");
            ends_as_stated(cx, "native-switch-track", &r.switch.track(state), &what);
            ends_as_stated(cx, "native-switch-thumb", &r.switch.thumb(state), &what);
        };
        if !disabled {
            cx.simulate_keystrokes("tab");
            focus_next(cx);
            redraw(cx);
            shows(cx, at | WidgetState::FOCUS_VISIBLE);
            cx.update(|window, cx| window.blur(cx));
            redraw(cx);
        }
        shows(cx, at);
        let on_it = centre(bounds(cx, "native-switch-track"));
        cx.simulate_mouse_move(on_it, None, Modifiers::default());
        redraw(cx);
        shows(cx, at | WidgetState::HOVER);
        cx.simulate_mouse_move(point(px(500.), px(400.)), None, Modifiers::default());
        redraw(cx);
        shows(cx, at);
    }
}

/// The groove has a line of its own, and so has its filled part (kde.md B1,
/// B2; kde-more.md K215); disabled, the groove alone.
#[gpui::test]
fn a_sliders_groove_and_its_filled_part_have_their_lines(cx: &mut TestAppContext) {
    for ctx in contexts() {
        let r = preset_resolved(Preset::KdeBreeze, &ctx);
        for (disabled, vertical) in [(false, false), (false, true), (true, false)] {
            let state = cx
                .update(|cx| cx.new(|_| gpui_base::slider::SliderState::new().default_value(50.)));
            let cx = breeze(cx, &ctx, move || {
                let slider = Slider::new(&state).disabled(disabled);
                let axis = if vertical {
                    gpui::Axis::Vertical
                } else {
                    gpui::Axis::Horizontal
                };
                div()
                    .w(px(200.))
                    .child(slider.axis(axis))
                    .into_any_element()
            });
            let at = crate::widgets::checked_disabled(false, disabled);
            let what = format!("{:?} {at:?} vertical {vertical}", ctx.scheme);
            let query = StyleQuery::new(at).orientation(if vertical {
                native_theme::Orientation::Vertical
            } else {
                native_theme::Orientation::Horizontal
            });
            ends_as_stated(cx, "native-slider-rail", &r.slider.track(query), &what);
            if !disabled {
                let filled = r.slider.active_track(query);
                ends_as_stated(cx, "native-slider-fill", &filled, &what);
            }
        }
    }
}

/// The thumb's fill ends at its line's centre line, as Breeze's handle's
/// (kde-more.md K215: drawn under the whole line, the disabled handle's
/// #e2e2e2 line over its #f0f0f0 fill is 11 steps off on 34 corner pixels
/// at 1 in light, 0 at the centre line), disabled and enabled; kde-breeze
/// states the thumb's line at rest and no fades for a disabled one.
#[gpui::test]
fn a_sliders_thumb_ends_its_fill_under_its_line(cx: &mut TestAppContext) {
    for ctx in contexts() {
        let r = preset_resolved(Preset::KdeBreeze, &ctx);
        for disabled in [true, false] {
            let state = cx
                .update(|cx| cx.new(|_| gpui_base::slider::SliderState::new().default_value(50.)));
            let cx = breeze(cx, &ctx, move || {
                div()
                    .w(px(200.))
                    .child(Slider::new(&state).disabled(disabled))
                    .into_any_element()
            });
            let at = crate::widgets::checked_disabled(false, disabled);
            let part = r.slider.thumb(at);
            if disabled && ctx.scheme == native_theme::Scheme::Light {
                assert_eq!(
                    (
                        fill_of(&part, "part").ok().flatten().map(|c| c.to_rgb()),
                        stroke_sides_of(&part, "part")
                            .ok()
                            .and_then(|sides| sides[0])
                            .map(|(colour, _)| colour.to_rgb()),
                    ),
                    (Some(gpui::rgb(0xf0f0f0)), Some(gpui::rgb(0xe2e2e2))),
                    "K215's disabled handle"
                );
            }
            let what = format!("{:?} {at:?}", ctx.scheme);
            ends_as_stated(cx, "native-slider-thumb", &part, &what);
        }
    }
}

/// A theme that states the thumb's line, as kde-breeze does, and fades a
/// disabled slider by `slider.disabled_opacity` below 1, fades the thumb
/// drawn as its part with the rest: its fill and its line over the filled
/// rail, faded over the window, as the rail and its fill are.
#[gpui::test]
fn a_disabled_framed_thumb_fades_with_the_slider(cx: &mut TestAppContext) {
    let opacity = 0.5;
    let edit = move |r: &mut native_theme::ResolvedTheme| r.slider.disabled_opacity = Some(opacity);
    for ctx in contexts() {
        let mut r = preset_resolved(Preset::KdeBreeze, &ctx);
        edit(&mut r);
        let state =
            cx.update(|cx| cx.new(|_| gpui_base::slider::SliderState::new().default_value(50.)));
        let s = state.clone();
        let cx = window_with_resolved(
            cx,
            Preset::KdeBreeze,
            ctx.clone(),
            edit,
            Box::new(move |_, _| {
                div()
                    .w(px(200.))
                    .child(Slider::new(&s).disabled(true))
                    .into_any_element()
            }),
        );
        redraw(cx);
        let look = SliderLook::of(&r, true).expect("kde-breeze's slider");
        let ground = ground_of(&r).expect("kde-breeze states the window's background");
        assert_eq!(look.opacity, opacity);
        let under = over(over(ground, look.track), look.fill);
        let part = r.slider.thumb(WidgetState::DISABLED);
        let fill = fill_of(&part, "part").ok().flatten();
        let line = stroke_sides_of(&part, "part")
            .ok()
            .and_then(|sides| sides[0]);
        let (Some(fill), Some((line, _))) = (fill, line) else {
            panic!("kde-breeze states the disabled thumb's fill and line");
        };
        let (fill, line) = (
            faded(ground, under, fill, opacity),
            faded(ground, under, line, opacity),
        );
        let thumb = bounds(cx, "native-slider-thumb");
        let quads = super::button::quads_within(cx, thumb);
        let what = format!("{:?}", ctx.scheme);
        assert!(
            quads.iter().any(|q| q
                .background
                .as_solid()
                .is_some_and(|c| super::button::same(c, fill))),
            "{what}: the fill faded: {quads:?}"
        );
        assert!(
            quads
                .iter()
                .any(|q| q.border_widths.top.0 > 0. && super::button::same(q.border_color, line)),
            "{what}: the line faded: {quads:?}"
        );
        drop(state);
    }
}

/// kde-breeze's selected tab with its top side's line all round: kde-breeze
/// states none at its bottom, a tab open to its page (K249), which a
/// [`PartFrame`](crate::widgets::PartFrame) does not draw beside round
/// corners yet (`an_open_tabs_fill_ends_under_its_line`).
#[gpui::test]
fn the_selected_tabs_fill_ends_under_its_line(cx: &mut TestAppContext) {
    use native_theme::{PartPatch, TabRule, ThemePatch};
    for ctx in contexts() {
        let mut r = preset_resolved(Preset::KdeBreeze, &ctx);
        let stated = r.tab.tab(WidgetState::SELECTED).stroke;
        assert!(
            matches!(stated, Stroke::Complex(_)),
            "kde-breeze's selected tab is open at its bottom (K249): {stated:?}"
        );
        let Stroke::Complex(sides) = stated else {
            continue;
        };
        let native_theme::Paint::Solid(colour) = sides.top.paint else {
            continue;
        };
        let all_round = Stroke::uniform_aligned(sides.top.width, colour, sides.align);
        r.apply_patch(
            &ThemePatch::new().tab(
                TabRule::new()
                    .states(WidgetState::SELECTED)
                    .tab(PartPatch::new().stroke(all_round)),
            ),
        );
        let part = r.tab.tab(WidgetState::SELECTED);
        let cx = window_with_preset_resolved(
            cx,
            &r,
            Box::new(|_, _| {
                TabBar::new("t")
                    .child(Tab::new("One").debug_selector(|| "one".into()))
                    .child(Tab::new("Two").debug_selector(|| "two".into()))
                    .selected_index(1)
                    .into_any_element()
            }),
        );
        cx.simulate_mouse_move(point(px(500.), px(400.)), None, Modifiers::default());
        redraw(cx);
        ends_as_stated(cx, "two", &part, &format!("{:?}", ctx.scheme));
    }
}

/// kde-breeze's selected tab as it is stated, open at its bottom (K249), its
/// line at half its opacity: the fill ends at the pen's centre line on the
/// three sides the line is on (K440), and reaches the tab's foot. Filled
/// under the whole line, as before, the line would show the tab's fill
/// through it out to the tab's edge.
#[gpui::test]
fn an_open_tabs_fill_ends_under_its_line(cx: &mut TestAppContext) {
    use native_theme::{Paint, PartPatch, StrokeSide, TabRule, ThemePatch};
    for ctx in contexts() {
        let mut r = preset_resolved(Preset::KdeBreeze, &ctx);
        let Stroke::Complex(stated) = r.tab.tab(WidgetState::SELECTED).stroke else {
            panic!("kde-breeze's selected tab is open at its bottom (K249)");
        };
        let Paint::Solid(colour) = stated.top.paint else {
            panic!("kde-breeze's selected tab has a line of one colour");
        };
        let side = || StrokeSide {
            width: stated.top.width,
            paint: Paint::Solid(native_theme::Color { a: 0.5, ..colour }),
        };
        let open = Stroke::sides(
            side(),
            side(),
            StrokeSide::default(),
            side(),
            StrokeAlign::Center,
        );
        r.apply_patch(
            &ThemePatch::new().tab(
                TabRule::new()
                    .states(WidgetState::SELECTED)
                    .tab(PartPatch::new().stroke(open)),
            ),
        );
        let part = r.tab.tab(WidgetState::SELECTED);
        let cx = window_with_preset_resolved(
            cx,
            &r,
            Box::new(|_, _| {
                TabBar::new("t")
                    .child(Tab::new("One").debug_selector(|| "one".into()))
                    .child(Tab::new("Two").debug_selector(|| "two".into()))
                    .selected_index(1)
                    .into_any_element()
            }),
        );
        cx.simulate_mouse_move(point(px(500.), px(400.)), None, Modifiers::default());
        redraw(cx);
        let what = format!("{:?}", ctx.scheme);
        ends_as_stated(cx, "two", &part, &what);
        let tab = bounds(cx, "two");
        let fill = fill_of(&part, "part").ok().flatten();
        let feet: Vec<f32> = cx.update(|window, _| {
            let b = tab.scale(window.scale_factor());
            scene_quads(window)
                .iter()
                .filter(|q| q.background.as_solid() == fill && b.contains(&q.bounds.origin))
                .map(|q| {
                    q.bounds.origin.y.0 + q.bounds.size.height.0 - b.origin.y.0 - b.size.height.0
                })
                .collect()
        });
        assert!(
            feet.iter().any(|foot| *foot >= 0.0),
            "{what}: the fill does not reach the tab's foot: {feet:?}"
        );
    }
}

/// windows-11 alone outlines the segments' common frame beside its fill.
#[gpui::test]
fn the_segments_frame_ends_its_fill_under_its_line(cx: &mut TestAppContext) {
    for ctx in contexts() {
        let r = preset_resolved(Preset::Windows11, &ctx);
        let cx = window_with(
            cx,
            Some((Preset::Windows11, ctx.clone())),
            Box::new(|_, _| {
                SegmentedControl::new("s")
                    .segments(["One", "Two"].map(Segment::new))
                    .into_any_element()
            }),
        );
        let part = r.segmented_control.track(WidgetState::NONE);
        ends_as_stated(cx, "native-segmented", &part, &format!("{:?}", ctx.scheme));
    }
}
