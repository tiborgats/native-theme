//! G4's tests (0.8.3 spec, the gpui part, G4, Tests): the colours of a text
//! field's glyphs, the text area's text place, the ring, a step button at
//! its bound, read from the painted scene. A glyph's colour is read in the
//! GPUI Fast form alone, whose scene a test reads glyphs from
//! ([`scene_read::scene_glyphs`]), under [`scene_read::PaintedGlyphs`]; a
//! misspelled word's wave and the decorations the layer keeps, on both.

#[cfg(feature = "gpui-fast")]
use gpui::prelude::FluentBuilder as _;
#[cfg(feature = "gpui-fast")]
use gpui::{Hsla, Rgba};
use gpui_base::input::TextDecoration;
use gpui_component::ActiveTheme as _;
#[cfg(feature = "gpui-fast")]
use gpui_component::Sizable as _;
use gpui_component::input::{Input, InputState};
use native_theme::{StepButtons, WidgetState};

use super::*;

/// The field's wrapper's debug selector.
const FIELD: &str = "field";

/// The box a number field's value is laid in.
const NUMBER_TEXT: &str = "native-number-value";

#[cfg(feature = "gpui-fast")]
use scene_read::PaintedGlyphs;

/// Whether `a` and `b` are the same colour within a step of 255.
#[cfg(feature = "gpui-fast")]
fn same(a: Hsla, b: Hsla) -> bool {
    let (a, b): (Rgba, Rgba) = (a.to_rgb(), b.to_rgb());
    [(a.r, b.r), (a.g, b.g), (a.b, b.b), (a.a, b.a)]
        .iter()
        .all(|(x, y)| (x - y).abs() <= 1.0 / 255.0)
}

/// The colours of the glyphs painted inside the field's box.
#[cfg(feature = "gpui-fast")]
fn glyph_colours(cx: &mut VisualTestContext) -> Vec<Hsla> {
    let field = bounds(cx, FIELD);
    cx.update(|window, _| {
        let b = field.scale(window.scale_factor());
        scene_read::scene_glyphs(window)
            .into_iter()
            .filter(|(g, _)| b.contains(&g.center()))
            .map(|(_, colour)| colour)
            .collect()
    })
}

/// A window under `preset` for `ctx` drawing a [`TextField::input`] 200
/// wide, its state holding `text` (none: the placeholder "Name"),
/// `disabled` or not; the state.
fn field_window<'a>(
    cx: &'a mut TestAppContext,
    preset: Preset,
    ctx: ThemeContext,
    text: Option<&'static str>,
    disabled: bool,
) -> (&'a mut VisualTestContext, Entity<InputState>) {
    let held: Rc<RefCell<Option<Entity<InputState>>>> = Rc::default();
    let kept = held.clone();
    let cx = window_with(
        cx,
        Some((preset, ctx)),
        Box::new(move |window, cx| {
            let state = window.use_keyed_state("field-state", cx, |window, cx| {
                let state = InputState::new(window, cx).placeholder("Name");
                match text {
                    Some(text) => state.default_value(text),
                    None => state,
                }
            });
            *kept.borrow_mut() = Some(state.clone());
            div()
                .debug_selector(|| FIELD.into())
                .child(TextField::input(&state, Input::new(&state)).disabled(disabled))
                .into_any_element()
        }),
    );
    redraw(cx);
    let state = held.borrow().clone();
    let Some(state) = state else {
        panic!("the field was not built");
    };
    (cx, state)
}

/// Every glyph in `want`, and at least one painted.
#[cfg(feature = "gpui-fast")]
fn all_in(cx: &mut VisualTestContext, want: Hsla, what: &str) {
    let painted = glyph_colours(cx);
    assert!(
        !painted.is_empty() && painted.iter().all(|&c| same(c, want)),
        "{what}: {painted:?}, want {want:?}"
    );
}

/// The colour of the text style `text` under `preset` and `ctx`, which the
/// preset states.
#[cfg(feature = "gpui-fast")]
fn stated(text: &native_theme::TextStyle, home: &str) -> Hsla {
    let colour = crate::text_color_of(text);
    assert!(colour.is_some(), "{home} is stated");
    colour.unwrap_or_default()
}

/// The placeholder in `input.placeholder`, the text in `input.text`, the
/// selected text in `colors.text_selection.foreground`, a disabled field's
/// text in `input.text(DISABLED)` at its stated alpha, light and dark, under
/// kde-breeze, windows-11, macos-tahoe and macos-golden-gate. The placeholder
/// is read on two frames: the `canvas` before the field sets the editor's style on every
/// frame, after component's `Input::render` and before the text is shaped
/// (*Open* 11).
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn field_glyphs_take_the_themes_colours(base: &mut TestAppContext) {
    let mut app = TestAppContext::build_with_text_system(
        base.dispatcher.clone(),
        None,
        std::sync::Arc::new(PaintedGlyphs),
    );
    let cx = &mut app;
    for preset in [
        Preset::KdeBreeze,
        Preset::Windows11,
        Preset::MacosTahoe,
        Preset::MacosGoldenGate,
    ] {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let r = preset_resolved(preset, &ctx);
            let what = format!("{preset:?} {:?}", ctx.scheme);
            let placeholder = stated(
                &r.input.placeholder(WidgetState::NONE),
                "input.placeholder(NONE).color",
            );
            let (cx, _) = field_window(cx, preset, ctx.clone(), None, false);
            for frame in 0..2 {
                all_in(
                    cx,
                    placeholder,
                    &format!("{what} placeholder, frame {frame}"),
                );
                redraw(cx);
            }

            let text = stated(&r.input.text(WidgetState::NONE), "input.text(NONE).color");
            let (cx, state) = field_window(cx, preset, ctx.clone(), Some("Text"), false);
            all_in(cx, text, &format!("{what} text"));
            cx.update(|window, cx| {
                state.update(cx, |s, cx| {
                    s.focus(window, cx);
                    s.select_all(window, cx);
                })
            });
            redraw(cx);
            redraw(cx);
            let selected = crate::hsla(r.colors.text_selection.foreground);
            all_in(cx, selected, &format!("{what} selected"));

            let off = stated(
                &r.input.text(WidgetState::DISABLED),
                "input.text(DISABLED).color",
            );
            let (cx, _) = field_window(cx, preset, ctx.clone(), Some("Text"), true);
            redraw(cx);
            all_in(cx, off, &format!("{what} disabled"));
        }
    }
}

/// *Open* 12's trial: a masked field draws no decoration (gpui-base), so
/// its whole text takes `colors.text_selection.foreground` while all of it
/// is selected, under kde-breeze light (in dark the two colours are one);
/// with a part of it selected every bullet keeps `input.text`'s colour.
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn a_password_all_selected_takes_the_selected_colour(base: &mut TestAppContext) {
    let mut app = TestAppContext::build_with_text_system(
        base.dispatcher.clone(),
        None,
        std::sync::Arc::new(PaintedGlyphs),
    );
    let cx = &mut app;
    let ctx = ThemeContext::light();
    let r = preset_resolved(Preset::KdeBreeze, &ctx);
    let text = stated(&r.input.text(WidgetState::NONE), "input.text(NONE).color");
    let selected = crate::hsla(r.colors.text_selection.foreground);
    assert!(
        !same(text, selected),
        "the text's colour is the selected text's, so the trial proves nothing"
    );
    let held: Rc<RefCell<Option<Entity<InputState>>>> = Rc::default();
    let kept = held.clone();
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ctx)),
        Box::new(move |window, cx| {
            let state = window.use_keyed_state("password-state", cx, |window, cx| {
                InputState::new(window, cx)
                    .masked(true)
                    .default_value("secret")
            });
            *kept.borrow_mut() = Some(state.clone());
            div()
                .debug_selector(|| FIELD.into())
                .child(TextField::input(&state, Input::new(&state)))
                .into_any_element()
        }),
    );
    redraw(cx);
    let state = held.borrow().clone();
    let Some(state) = state else {
        panic!("the field was not built");
    };
    all_in(cx, text, "at rest");
    cx.update(|window, cx| {
        state.update(cx, |s, cx| {
            s.focus(window, cx);
            s.select_all(window, cx);
        })
    });
    redraw(cx);
    redraw(cx);
    all_in(cx, selected, "all selected");
    cx.update(|_, cx| state.update(cx, |s, cx| s.set_selected_range(1..3, cx)));
    redraw(cx);
    redraw(cx);
    all_in(cx, text, "a part selected");
}

/// The ring round a focused field: where the theme gives the focused field
/// a ring (`input.field(FOCUSED)`'s own, else the global one), drawn for a
/// focus that followed a key, and for one that followed a click unless its
/// trigger is keyboard-only; none where it gives none (kde-breeze: the
/// field's line takes DecorationFocus instead, K162).
#[gpui::test]
fn the_field_ring_after_a_click_and_a_key(cx: &mut TestAppContext) {
    use native_theme::FocusTrigger;
    for preset in [
        Preset::KdeBreeze,
        Preset::MacosTahoe,
        Preset::MacosGoldenGate,
        Preset::Windows11,
    ] {
        let r = preset_resolved(preset, &ThemeContext::light());
        let focused = r.input.field(WidgetState::FOCUS_VISIBLE);
        let ring = part_focus(&r, &focused, RingHomes::INPUT).and_then(|(f, homes)| {
            FocusRing::indicator(f, &homes)
                .ok()
                .flatten()
                .map(|_| f.trigger)
        });
        let by_key = ring.is_some();
        let by_click = ring.is_some_and(|trigger| trigger != Some(FocusTrigger::KeyboardOnly));

        // The focus given while the last input is a key's, as Tab gives it.
        let (cx, state) = field_window(cx, preset, ThemeContext::light(), Some("Text"), false);
        cx.simulate_keystrokes("right");
        cx.update(|window, cx| state.update(cx, |s, cx| s.focus(window, cx)));
        redraw(cx);
        redraw(cx);
        assert_eq!(
            cx.debug_bounds(FOCUS_RING_SELECTOR).is_some(),
            by_key,
            "{preset:?}: a ring after a key"
        );

        let (cx, _) = field_window(cx, preset, ThemeContext::light(), Some("Text"), false);
        let field = bounds(cx, FIELD);
        cx.simulate_click(centre(field), Modifiers::default());
        redraw(cx);
        redraw(cx);
        assert_eq!(
            cx.debug_bounds(FOCUS_RING_SELECTOR).is_some(),
            by_click,
            "{preset:?}: a ring after a click"
        );
    }
}

/// A time field has the single-line field's frame, line and height; the
/// part being edited is filled as selected text, and the keys edit it.
#[gpui::test]
fn a_time_field_is_framed_as_a_text_field(cx: &mut TestAppContext) {
    use gpui_component::time_field::TimeFieldState;

    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let r = preset_resolved(Preset::KdeBreeze, &ctx);
        let held: Rc<RefCell<Option<Entity<TimeFieldState>>>> = Rc::default();
        let kept = held.clone();
        let cx = window_with(
            cx,
            Some((Preset::KdeBreeze, ctx)),
            Box::new(move |window, cx| {
                let time = window.use_keyed_state("time", cx, TimeFieldState::new);
                let text = window.use_keyed_state("text", cx, InputState::new);
                *kept.borrow_mut() = Some(time.clone());
                let mut input = Input::new(&text);
                if let Some(Ok(style)) =
                    ThemeSource::of(cx).map(|ThemeSource::Next(r)| crate::geometry::input(r))
                {
                    gpui::Refineable::refine(gpui::Styled::style(&mut input), &style);
                }
                div()
                    .w(px(200.))
                    .child(
                        div()
                            .debug_selector(|| FIELD.into())
                            .child(TextField::time(&time)),
                    )
                    .child(
                        div()
                            .debug_selector(|| "text".into())
                            .child(TextField::input(&text, input)),
                    )
                    .into_any_element()
            }),
        );
        redraw(cx);
        let state = held.borrow().clone().expect("the field was built");
        let (field, text) = (bounds(cx, FIELD), bounds(cx, "text"));
        assert_eq!(field.size, text.size, "as high as a text field");
        let part = r.input.field(WidgetState::NONE);
        let fill = crate::fill_color(&part);
        let selection = crate::hsla(r.colors.text_selection.background);
        let quads = |cx: &mut VisualTestContext| {
            cx.update(|window, _| {
                let b = field.scale(window.scale_factor());
                scene_quads(window)
                    .into_iter()
                    .filter(|q| b.contains(&q.bounds.center()))
                    .filter_map(|q| q.background.as_solid())
                    .collect::<Vec<_>>()
            })
        };
        let rest = quads(cx);
        assert!(rest.iter().any(|c| Some(*c) == fill), "{rest:?}");
        assert!(!rest.contains(&selection), "no part is edited");

        cx.simulate_click(centre(field), Modifiers::default());
        redraw(cx);
        assert!(quads(cx).contains(&selection), "the first part is edited");
        cx.simulate_keystrokes("0 9 3 0");
        assert_eq!(
            cx.update(|_, cx| state.read(cx).time()),
            jiff::civil::time(9, 30, 0, 0)
        );
    }
}

/// K162, K948: kde-breeze shows a focused field by its line, in
/// DecorationFocus (`input.field(FOCUSED)`'s stroke, #3daee9 in light,
/// platform-facts.md §2.4), after a click and after a key; the ring
/// `input.field` states, `FocusTrigger::KeyboardOnly` (core round 67), goes
/// round it after a key alone.
#[gpui::test]
fn kde_shows_a_focused_field_by_its_line_and_a_keys_by_its_ring(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let ring = r.input.field(WidgetState::FOCUS_VISIBLE).focus;
    assert!(
        ring.as_ref()
            .is_some_and(|f| f.trigger == Some(native_theme::FocusTrigger::KeyboardOnly)),
        "precondition: K948, input.field states a ring by the keyboard alone: {ring:?}"
    );
    let line = crate::stroke_color_of(&r.input.field(WidgetState::FOCUSED));
    let rest = crate::stroke_color_of(&r.input.field(WidgetState::NONE));
    assert!(
        line.is_some_and(|line| {
            let (got, want) = (line.to_rgb(), gpui::rgb(0x3daee9));
            [(got.r, want.r), (got.g, want.g), (got.b, want.b)]
                .iter()
                .all(|(a, b)| (a - b).abs() <= 1.0 / 255.0)
        }) && line != rest,
        "precondition: K162's focused line, unlike the line at rest: {line:?} {rest:?}"
    );
    let Some(line) = line else { return };
    for by_key in [false, true] {
        let (cx, state) = field_window(
            cx,
            Preset::KdeBreeze,
            ThemeContext::light(),
            Some("Text"),
            false,
        );
        cx.update(|_, cx| cx.set_reduce_motion(true));
        let field = bounds(cx, FIELD);
        if by_key {
            cx.simulate_keystrokes("right");
            cx.update(|window, cx| state.update(cx, |s, cx| s.focus(window, cx)));
        } else {
            cx.simulate_click(centre(field), Modifiers::default());
        }
        redraw(cx);
        redraw(cx);
        let edged = cx.update(|window, _| {
            let b = field.scale(window.scale_factor());
            scene_quads(window).into_iter().any(|q| {
                q.border_color == line && q.bounds.intersects(&b) && q.border_widths.top.0 > 0.
            })
        });
        assert!(
            edged,
            "by key {by_key}: the focused field's line is not {line:?}"
        );
        assert_eq!(
            cx.debug_bounds(FOCUS_RING_SELECTOR).is_some(),
            by_key,
            "by key {by_key}: the ring round the focused field"
        );
    }
}

/// kde-breeze's number field at its upper bound: the increment's arrow,
/// above, in `input.step_arrow(DISABLED)`'s colour, the decrement's in
/// `input.step_arrow(NONE)`'s (K46). Read from the painted paths, GPUI
/// Fast only.
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn a_step_button_at_its_bound_is_lettered_disabled(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let colour = |state: WidgetState| {
        let icon = r.input.step_arrow(state);
        assert!(
            icon.stated.contains(native_theme::IconStated::COLOR),
            "kde-breeze states the step arrow's colour at {state:?}"
        );
        crate::hsla(icon.color)
    };
    let (rest, bound) = (colour(WidgetState::NONE), colour(WidgetState::DISABLED));
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(|window, cx| {
            let state = window.use_keyed_state("number-state", cx, |window, cx| {
                InputState::new(window, cx)
                    .min(0.)
                    .max(10.)
                    .default_value("10")
            });
            div()
                .debug_selector(|| FIELD.into())
                .h(px(32.))
                .child(TextField::number(&state))
                .into_any_element()
        }),
    );
    redraw(cx);
    redraw(cx);
    let field = bounds(cx, FIELD);
    let mut arrows: Vec<([f32; 4], Hsla)> = cx.update(|window, _| {
        let b = field.scale(window.scale_factor());
        scene_read::scene_paths(window)
            .into_iter()
            .filter(|(p, _)| b.contains(&p.center()))
            .filter_map(|(p, c)| {
                let c = c?;
                Some((
                    [p.origin.x.0, p.origin.y.0, p.size.width.0, p.size.height.0],
                    c,
                ))
            })
            .collect()
    });
    arrows.sort_by(|a, b| a.0[1].total_cmp(&b.0[1]));
    let colours: Vec<Hsla> = arrows.iter().map(|(_, c)| *c).collect();
    assert!(
        colours.len() == 2
            && colours.first().is_some_and(|&c| same(c, bound))
            && colours.get(1).is_some_and(|&c| same(c, rest)),
        "the increment at its bound in {bound:?}, the decrement in {rest:?}: {arrows:?}"
    );
}

/// kde-breeze's text area: its text starts 6 in from the frame's outer
/// edge, its padding 5 inside the 1 px line (`text_area.field`,
/// platform-facts §2.29, measured 6 from the outer edge): across, the line,
/// the 1 `geometry::text_area_xsmall` adds on the root and the editor's 4 at
/// `Size::XSmall`; down, the line and the 5 on the root over the editor's 0,
/// the first line's box from there, the glyph on its baseline (gpui-fast
/// `text_system/line.rs`: half of what the line leaves of the layout's
/// ascent and descent above it, then the ascent; gpui's test text system
/// lays an ascent of 1025 and a descent of -275 of 1000, src/platform.rs,
/// `NoopTextSystem::layout_line`). The same for a `Textarea` the application sizes
/// `Size::XSmall` and refines with `geometry::text_area_xsmall` without the layer,
/// as the README says. Read from the glyphs' origins, GPUI Fast only.
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn the_text_areas_text_sits_6_in_across_and_down(base: &mut TestAppContext) {
    use gpui_component::StyledExt as _;
    use gpui_component::input::{Textarea, TextareaState};
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let refined = crate::geometry::text_area_xsmall(&r);
    assert!(
        refined.is_ok(),
        "geometry::text_area_xsmall applies to kde-breeze"
    );
    let Ok(refined) = refined else { return };
    let field = r.text_area.field(WidgetState::NONE);
    let line = crate::stroke_width_of(&field).unwrap_or_default();
    let padding = crate::padding_of(&field);
    assert_eq!(
        (line, padding[0], padding[3]),
        (1.0, Some(5.0), Some(5.0)),
        "kde-breeze's text area states a 1 px line and 5 of padding"
    );
    let text = r.input.text(WidgetState::NONE);
    let size = text.size_px;
    let line_box = crate::stated_line(&r.text_area.text(WidgetState::NONE))
        .unwrap_or(size * r.typography.line_height_multiplier);
    let baseline = (line_box - size * (1.025 - 0.275)) / 2. + size * 1.025;
    for layered in [true, false] {
        let mut app = TestAppContext::build_with_text_system(
            base.dispatcher.clone(),
            None,
            std::sync::Arc::new(PaintedGlyphs),
        );
        let refined = refined.clone();
        let cx = window_with(
            &mut app,
            Some((Preset::KdeBreeze, ThemeContext::light())),
            Box::new(move |window, cx| {
                let state = window.use_keyed_state("area-state", cx, |window, cx| {
                    TextareaState::new(window, cx).default_value("Text")
                });
                let area = Textarea::new(&state).refine_style(&refined);
                div()
                    .debug_selector(|| FIELD.into())
                    .map(|frame| {
                        if layered {
                            frame.child(TextField::area(&state, area))
                        } else {
                            frame.child(area.with_size(gpui_component::Size::XSmall))
                        }
                    })
                    .into_any_element()
            }),
        );
        redraw(cx);
        redraw(cx);
        let field = bounds(cx, FIELD);
        let (left, top, (scale, oy)) = cx.update(|window, _| {
            let scale = window.scale_factor();
            let b = field.scale(scale);
            let at = (scale, b.origin.y.0);
            scene_read::scene_glyphs(window)
                .into_iter()
                .filter(|(g, _)| b.contains(&g.center()))
                .map(|(g, _)| {
                    (
                        (g.origin.x.0 - b.origin.x.0) / scale,
                        (g.origin.y.0 - b.origin.y.0) / scale,
                    )
                })
                .fold((f32::MAX, f32::MAX, at), |(x, y, at), (gx, gy)| {
                    (x.min(gx), y.min(gy), at)
                })
        });
        let what = if layered {
            "TextField::area"
        } else {
            "Textarea"
        };
        assert_eq!(
            left, 6.0,
            "{what}: the first glyph from the frame's outer edge"
        );
        // A glyph's baseline is put on the nearest device pixel, a half
        // toward zero (gpui-fast `fast/glyphs.rs`, `quantize_origin`, with
        // `SUBPIXEL_VARIANTS_Y` 1).
        let exact = oy + (6.0 + baseline) * scale;
        let snapped = exact.floor() + if exact.fract() > 0.5 { 1.0 } else { 0.0 };
        let want = (snapped - oy) / scale;
        assert_eq!(
            top, want,
            "{what}: the first line's baseline from the frame's top"
        );
    }
}

/// A number field 84 wide under kde-breeze, in a box 32 high:
/// `input.step_buttons` places one column of the two step buttons (K161: 20
/// wide, each 10 high, up above down, its right edge 2 from the field's
/// outer edge), centred down the field, which `geometry::input` makes
/// `input.field(NONE).min_size[1]` high.
#[gpui::test]
fn a_column_of_step_buttons_stands_where_the_theme_places_it(cx: &mut TestAppContext) {
    column_at_the_trailing_end(cx, false);
}

/// Right to left the column of step buttons stands at the field's left, its
/// left edge 2 from the field's outer edge, as Breeze mirrors a spin box's
/// sub-controls (`spinBoxSubControlRect` gives `visualRect`), and the text
/// keeps clear of it.
#[gpui::test]
fn right_to_left_a_column_of_step_buttons_stands_at_the_left(cx: &mut TestAppContext) {
    cx.update(|cx| gpui_base::LayoutDirection::Rtl.set_global(cx));
    column_at_the_trailing_end(cx, true);
}

/// K246: a line edit's and a spin box's text stands at the side of its own
/// direction, by its first strong letter, in either layout direction: Latin
/// and an empty field at the left, Hebrew at the right; an empty field's
/// caret at the left whatever its placeholder, the field drawing a Hebrew
/// placeholder at the right itself
/// ([`an_empty_fields_hebrew_placeholder_stands_where_hebrew_text_does`]);
/// a text area's (`QPlainTextEdit`) at the left, Hebrew too.
#[gpui::test]
fn the_text_keeps_to_its_own_direction(cx: &mut TestAppContext) {
    use gpui::TextAlign;
    use gpui_component::input::{Textarea, TextareaState};
    const HEBREW: &str = "\u{05e9}\u{05dc}\u{05d5}\u{05dd}";
    let cases: [(&str, &str, bool, TextAlign); 6] = [
        ("Latin", "", false, TextAlign::Left),
        (HEBREW, "", false, TextAlign::Right),
        ("", "Latin", false, TextAlign::Left),
        ("", HEBREW, false, TextAlign::Left),
        ("42", "", false, TextAlign::Left),
        (HEBREW, "", true, TextAlign::Left),
    ];
    let mut faults = Vec::new();
    for rtl in [false, true] {
        for (text, placeholder, area, want) in cases {
            cx.update(|cx| {
                let direction = if rtl {
                    gpui_base::LayoutDirection::Rtl
                } else {
                    gpui_base::LayoutDirection::Ltr
                };
                direction.set_global(cx);
            });
            let shown: Rc<std::cell::Cell<Option<TextAlign>>> = Rc::default();
            let keep = shown.clone();
            let vcx = window_with(
                cx,
                Some((Preset::KdeBreeze, ThemeContext::light())),
                Box::new(move |window, cx| {
                    if area {
                        let state = window.use_keyed_state("area", cx, |window, cx| {
                            TextareaState::new(window, cx).default_value(text)
                        });
                        keep.set(Some(state.read(cx).presentation().text_align()));
                        return TextField::area(&state, Textarea::new(&state)).into_any_element();
                    }
                    let state = window.use_keyed_state("line", cx, |window, cx| {
                        InputState::new(window, cx)
                            .placeholder(placeholder)
                            .default_value(text)
                    });
                    keep.set(Some(state.read(cx).presentation().text_align()));
                    TextField::input(&state, refined_input(&state, cx)).into_any_element()
                }),
            );
            redraw(vcx);
            redraw(vcx);
            let got = shown.get();
            if got != Some(want) {
                faults.push(format!(
                    "rtl {rtl}, {text:?} / {placeholder:?}, area {area}: {got:?}, not {want:?}"
                ));
            }
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
}

/// Qt's line edit is kde-breeze's alone (`input.interaction`, K246, K264):
/// with it unstated a Hebrew text left to right keeps gpui-base's own side,
/// the left, where the line edit puts it at the right.
#[gpui::test]
fn without_qts_line_edit_the_text_keeps_gpui_bases_side(cx: &mut TestAppContext) {
    use gpui::TextAlign;
    const HEBREW: &str = "\u{05e9}\u{05dc}\u{05d5}\u{05dd}";
    cx.update(|cx| gpui_base::LayoutDirection::Ltr.set_global(cx));
    let mut r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    assert!(r.input.interaction.is_some(), "precondition");
    r.input.interaction = None;
    let shown: Rc<std::cell::Cell<Option<TextAlign>>> = Rc::default();
    let keep = shown.clone();
    let vcx = window_with_preset_resolved(
        cx,
        &r,
        Box::new(move |window, cx| {
            let state = window.use_keyed_state("line", cx, |window, cx| {
                InputState::new(window, cx).default_value(HEBREW)
            });
            keep.set(Some(state.read(cx).presentation().text_align()));
            TextField::input(&state, refined_input(&state, cx)).into_any_element()
        }),
    );
    redraw(vcx);
    redraw(vcx);
    assert_eq!(shown.get(), Some(TextAlign::Left));
}

/// component's `Input` over `state` with `geometry::input`'s refinement, as
/// `TextField` asks for it, under the installed 0.8.0 theme.
fn refined_input(state: &Entity<InputState>, cx: &App) -> Input {
    let mut input = Input::new(state);
    if let Some(ThemeSource::Next(r)) = ThemeSource::of(cx) {
        let style = crate::geometry::input(r);
        assert!(style.is_ok(), "the field maps: {style:?}");
        if let Ok(style) = style {
            gpui::Refineable::refine(input.style(), &style);
        }
    }
    input
}

/// K246: an empty field's Hebrew placeholder stands at the right, where the
/// same word as the field's text stands, as Qt's line edit draws its
/// placeholder by its own direction, in `input.placeholder`'s colour;
/// gpui-base draws none of its own in the field, whose caret stays at the
/// left. Read from the glyphs, GPUI Fast only, in both layout directions.
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn an_empty_fields_hebrew_placeholder_stands_where_hebrew_text_does(base: &mut TestAppContext) {
    const HEBREW: &str = "\u{05e9}\u{05dc}\u{05d5}\u{05dd}";
    const SHOWN: &str = "placeholder-shown";
    const TYPED: &str = "text-typed";
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let (Some(placeholder), Some(text)) = (
        crate::text_color_of(&r.input.placeholder(WidgetState::NONE)),
        crate::text_color_of(&r.input.text(WidgetState::NONE)),
    ) else {
        panic!("kde-breeze states the field's text and placeholder colours");
    };
    assert!(!same(placeholder, text), "precondition: two colours");
    for rtl in [false, true] {
        let mut app = TestAppContext::build_with_text_system(
            base.dispatcher.clone(),
            None,
            std::sync::Arc::new(PaintedGlyphs),
        );
        app.update(|cx| {
            let direction = if rtl {
                gpui_base::LayoutDirection::Rtl
            } else {
                gpui_base::LayoutDirection::Ltr
            };
            direction.set_global(cx);
        });
        let cx = window_with(
            &mut app,
            Some((Preset::KdeBreeze, ThemeContext::light())),
            Box::new(|window, cx| {
                let shown = window.use_keyed_state("shown", cx, |window, cx| {
                    InputState::new(window, cx).placeholder(HEBREW)
                });
                let typed = window.use_keyed_state("typed", cx, |window, cx| {
                    InputState::new(window, cx).default_value(HEBREW)
                });
                div()
                    .flex()
                    .flex_col()
                    .w(px(200.))
                    .child(
                        div()
                            .debug_selector(|| SHOWN.into())
                            .child(TextField::input(&shown, refined_input(&shown, cx))),
                    )
                    .child(
                        div()
                            .debug_selector(|| TYPED.into())
                            .child(TextField::input(&typed, refined_input(&typed, cx))),
                    )
                    .into_any_element()
            }),
        );
        redraw(cx);
        redraw(cx);
        let glyphs = |cx: &mut VisualTestContext, field: &'static str| {
            let field = bounds(cx, field);
            cx.update(|window, _| {
                let s = window.scale_factor();
                let b = field.scale(s);
                scene_read::scene_glyphs(window)
                    .into_iter()
                    .filter(|(g, c)| c.a > 0.0 && b.contains(&g.center()))
                    .map(|(g, c)| ((g.origin.x - b.origin.x).0, (g.origin.y - b.origin.y).0, c))
                    .collect::<Vec<_>>()
            })
        };
        let (shown, typed) = (glyphs(cx, SHOWN), glyphs(cx, TYPED));
        assert!(
            !typed.is_empty() && typed.iter().all(|&(_, _, c)| same(c, text)),
            "rtl {rtl}: the typed word in the text's colour: {typed:?}"
        );
        assert!(
            shown.iter().all(|&(_, _, c)| same(c, placeholder)),
            "rtl {rtl}: the placeholder in its colour, and nothing else: {shown:?}"
        );
        let place = |glyphs: &[(f32, f32, Hsla)]| -> Vec<(f32, f32)> {
            glyphs.iter().map(|&(x, y, _)| (x, y)).collect()
        };
        assert_eq!(
            place(&shown),
            place(&typed),
            "rtl {rtl}: the placeholder's glyphs where the typed word's are"
        );
    }
}

/// The place of the column of step buttons under kde-breeze, at the trailing
/// end: the right, or the left where `rtl`.
fn column_at_the_trailing_end(cx: &mut TestAppContext, rtl: bool) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let stated = StepButtons::Column {
        inset: 2.0,
        width: 20.0,
        height: 20.0,
    };
    assert_eq!(r.input.step_buttons, Some(stated), "K161");
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(|window, cx| {
            let state = window.use_keyed_state("number-state", cx, |window, cx| {
                InputState::new(window, cx)
                    .min(0.)
                    .max(100.)
                    .default_value("50")
            });
            div()
                .flex()
                .child(
                    div()
                        .debug_selector(|| FIELD.into())
                        .w(px(84.))
                        .child(TextField::number(&state)),
                )
                .into_any_element()
        }),
    );
    redraw(cx);
    let field = bounds(cx, FIELD);
    assert_eq!(field.size.height, px(32.), "Breeze's field at 10 pt (K174)");
    let (up, down) = (bounds(cx, "native-step-up"), bounds(cx, "native-step-down"));
    for (b, what) in [(up, "up"), (down, "down")] {
        assert_eq!(b.size.width, px(20.), "{what}: 20 wide: {b:?}");
        assert_eq!(b.size.height, px(10.), "{what}: 10 high: {b:?}");
        let from_edge = if rtl {
            b.left() - field.left()
        } else {
            field.right() - b.right()
        };
        assert_eq!(
            from_edge,
            px(2.),
            "{what}: 2 from the outer edge, rtl {rtl}: {b:?} in {field:?}"
        );
    }
    assert_eq!(up.bottom(), down.top(), "up above down");
    assert_eq!(up.left(), down.left(), "one column");
    assert_eq!(
        up.top() - field.top(),
        field.bottom() - down.bottom(),
        "centred down the field: {up:?} {down:?} in {field:?}"
    );
    let text = bounds(cx, NUMBER_TEXT);
    let clear = if rtl {
        text.left() >= up.right()
    } else {
        text.right() <= up.left()
    };
    assert!(
        clear,
        "the value clear of the column, rtl {rtl}: {text:?} {up:?}"
    );
}

/// M9-177 under the connector's number field: no step glyph overflows its
/// step. Under macos-tahoe, which states no size of a step arrow and whose
/// field leaves each step shorter than `icons.sizes.small`, component's
/// chevrons are at most a step tall, each inside its step and inside the
/// field.
#[gpui::test]
fn a_step_glyph_fits_its_step(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::MacosTahoe, &ThemeContext::light());
    let field = r.input.field(WidgetState::NONE);
    let step = field.min_size[1]
        .zip(crate::stroke_width_of(&field))
        .map(|(height, line)| (height - line - line) / 2.0);
    assert!(
        !TextField::step_arrow_unmapped(&r).is_empty()
            && r.input.step_buttons.is_none()
            && step
                .zip(r.icons.sizes.small)
                .is_some_and(|(step, small)| step < small),
        "macos-tahoe now states its step arrows or its step buttons' place, or a step as tall as a small icon, so this test no longer runs the capped case"
    );
    step_glyphs_fit(cx, step, |_| {});
}

/// The gpui sweep's F5 and the review of round 37j, M2: the step arrows
/// take only what the theme states for them. Under material-3, which states no
/// `marks.arrow`, with `icons.sizes.small` made 4, component's chevrons are
/// their own size, at most a step tall, not 4; given kde-breeze's
/// `marks.arrow` and a `combo_box.chevron` size and stroke patched in, but
/// no `input.step_arrow` size or stroke, the steps are still component's
/// chevrons, not the mark at the combo box's size; with steps 40 tall
/// (a column of `input.step_buttons` 80 high) the chevrons stay their own size, under the
/// step's height. Each case is named by `TextField::step_arrow_unmapped`;
/// kde-breeze names none.
#[gpui::test]
fn the_step_arrows_are_their_own_size_within_the_step(cx: &mut TestAppContext) {
    assert!(
        TextField::step_arrow_unmapped(&preset_resolved(Preset::KdeBreeze, &ThemeContext::light()))
            .is_empty(),
        "kde-breeze states the step arrows (K46)"
    );
    let mut small = preset_resolved(Preset::Material3, &ThemeContext::light());
    let field = small.input.field(WidgetState::NONE);
    let step = field.min_size[1]
        .zip(crate::stroke_width_of(&field))
        .map(|(height, line)| (height - line - line) / 2.0);
    assert!(
        small.marks.arrow.is_none()
            && small.input.step_buttons.is_none()
            && step.is_some_and(|step| step > 4.0),
        "material-3 states an arrow mark, its step buttons or no step taller than 4: {step:?}"
    );
    small.icons.sizes.small = Some(4.0);
    let mut marked = small.clone();
    let kde = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    marked.marks.arrow = kde.marks.arrow.clone();
    marked.apply_patch(
        &native_theme::ThemePatch::new().combo_box(
            native_theme::ComboBoxRule::new().chevron(
                native_theme::IconPatch::new()
                    .size(3.0)
                    .stroke_width(Some(1.0)),
            ),
        ),
    );
    let chevron = marked.combo_box.chevron(WidgetState::NONE);
    assert!(
        marked.marks.arrow.is_some()
            && chevron.stated.contains(native_theme::IconStated::SIZE)
            && chevron
                .stated
                .contains(native_theme::IconStated::STROKE_WIDTH)
            && chevron.size != step.unwrap_or_default(),
        "the patched combo box states no chevron size and stroke apart from the step's: {chevron:?}"
    );
    let mut tall = small.clone();
    tall.input.step_buttons = Some(StepButtons::Column {
        inset: 0.0,
        width: 16.0,
        height: 80.0,
    });
    let own = [
        "marks.arrow",
        "input.step_arrow(NONE).size",
        "input.step_arrow(NONE).stroke_width",
    ];
    for (r, unmapped, step) in [
        (&small, &own[..], step),
        (&marked, &own[1..], step),
        (&tall, &own[..], Some(40.0)),
    ] {
        let homes: Vec<_> = TextField::step_arrow_unmapped(r)
            .iter()
            .map(crate::Unmapped::home)
            .collect();
        assert_eq!(homes, unmapped);
        let mut app = cx.clone();
        let cx = window_with_preset_resolved(
            &mut app,
            r,
            Box::new(|window, cx| {
                let state = window.use_keyed_state("number-state", cx, |window, cx| {
                    InputState::new(window, cx).default_value("5")
                });
                div()
                    .w(px(120.))
                    .child(TextField::number(&state))
                    .into_any_element()
            }),
        );
        redraw(cx);
        redraw(cx);
        let Some(step) = step else {
            panic!("{unmapped:?}: no step height");
        };
        // gpui-component's `Icon`: as large as the text it is drawn in.
        let text = cx.update(|window, _| {
            f32::from(window.text_style().font_size.to_pixels(window.rem_size()))
        });
        for glyph in ["native-step-up-glyph", "native-step-down-glyph"] {
            let high = bounds(cx, glyph).size.height.as_f32();
            assert!(
                high > 0.0 && high <= step && high != 4.0 && high != 3.0,
                "{unmapped:?}: the glyph {high} high in a step {step} high"
            );
            if step > 30.0 {
                assert!(
                    high < step,
                    "{unmapped:?}: the glyph {high} high, a step tall, not its own size \
                     (the window's text {text})"
                );
            }
        }
    }
}

/// M9-002 under the connector's number field: with a chosen icon set served
/// by an installed `WidgetIcons` handle, the step buttons draw the set's
/// chevrons (Material's, a mask), each at most a step tall inside its step, as
/// `a_step_glyph_fits_its_step` draws component's. A set that gives a
/// chevron as a picture (M9-163) is drawn by the same `WidgetIcons::icon`
/// element as an image at the same side
/// (`icons::widget::tests::freedesktop::an_icon_of_several_colours_is_an_image`).
#[cfg(all(feature = "svg-rasterize", feature = "material-icons"))]
#[gpui::test]
fn a_chosen_sets_step_glyph_fits_its_step(cx: &mut TestAppContext) {
    use crate::icons::{ThemeIcons, WidgetIcons};
    let r = preset_resolved(Preset::MacosTahoe, &ThemeContext::light());
    let field = r.input.field(WidgetState::NONE);
    let step = field.min_size[1]
        .zip(crate::stroke_width_of(&field))
        .map(|(height, line)| (height - line - line) / 2.0);
    let icons = WidgetIcons::new();
    let _assets = icons.assets(());
    step_glyphs_fit(cx, step, move |cx| {
        cx.update(|_, cx| {
            icons.install(cx);
            icons.fix(
                ThemeIcons::new(native_theme::icons::IconSet::Material, None, None),
                cx,
            );
        });
        let served = matches!(
            icons.report(),
            crate::icons::WidgetIconsReport::Loaded(set)
                if set.served() && set.set == native_theme::icons::IconSet::Material
        );
        assert!(served, "Material is served: {:?}", icons.report());
    });
}

/// A number field 120 wide under macos-tahoe, after `install` ran on its
/// window: each step glyph inside its step and the field, at most `step`
/// tall.
fn step_glyphs_fit(
    cx: &mut TestAppContext,
    step: Option<f32>,
    install: impl FnOnce(&mut VisualTestContext),
) {
    let cx = window_with(
        cx,
        Some((Preset::MacosTahoe, ThemeContext::light())),
        Box::new(|window, cx| {
            let state = window.use_keyed_state("number-state", cx, |window, cx| {
                InputState::new(window, cx).default_value("5")
            });
            div()
                .debug_selector(|| FIELD.into())
                .w(px(120.))
                .child(TextField::number(&state))
                .into_any_element()
        }),
    );
    install(cx);
    redraw(cx);
    redraw(cx);
    let field = bounds(cx, FIELD);
    for (button, glyph) in [
        ("native-step-up", "native-step-up-glyph"),
        ("native-step-down", "native-step-down-glyph"),
    ] {
        let (button, glyph) = (bounds(cx, button), bounds(cx, glyph));
        let inside = |inner: gpui::Bounds<gpui::Pixels>, outer: gpui::Bounds<gpui::Pixels>| {
            inner.left() >= outer.left()
                && inner.right() <= outer.right()
                && inner.top() >= outer.top()
                && inner.bottom() <= outer.bottom()
        };
        assert!(
            inside(glyph, button) && inside(glyph, field),
            "{glyph:?} is not inside its step {button:?} and the field {field:?}"
        );
        assert!(
            step.is_some_and(|step| glyph.size.height.as_f32() <= step)
                && glyph.size.height > px(0.),
            "the glyph is taller than a step {step:?}: {glyph:?}"
        );
    }
}

/// A spell checker that finds the first word misspelled.
pub(super) struct FirstWordWrong;

impl gpui_base::input::SpellChecker for FirstWordWrong {
    fn misspelled_words(&self, text: &str, _: &gpui::App) -> Vec<std::ops::Range<usize>> {
        let end = text.find(' ').unwrap_or(text.len());
        std::iter::once(0..end).collect()
    }
    fn guesses(&self, _: &str, _: &gpui::App) -> Vec<gpui::SharedString> {
        Vec::new()
    }
    fn learn(&self, _: &str, _: &mut gpui::App) {}
}

/// 2502: a misspelled word's wave is drawn in `colors.spelling_error`
/// (kde-breeze `#ff0000`, K96), and in the error role's colour that
/// gpui-component's highlight theme carries where a theme states none
/// (adwaita); both engines, read from the scene's underlines.
#[gpui::test]
fn a_misspelled_word_is_marked_in_the_spelling_colour(cx: &mut TestAppContext) {
    for preset in [Preset::KdeBreeze, Preset::Adwaita] {
        let r = preset_resolved(preset, &ThemeContext::light());
        let cx = window_with(
            cx,
            Some((preset, ThemeContext::light())),
            Box::new(|window, cx| {
                let state = window.use_keyed_state("spelled-state", cx, |window, cx| {
                    InputState::new(window, cx)
                        .spell_checker(FirstWordWrong)
                        .default_value("Wrogn text")
                });
                div()
                    .debug_selector(|| FIELD.into())
                    .w(px(200.))
                    .child(TextField::input(&state, Input::new(&state)))
                    .into_any_element()
            }),
        );
        redraw(cx);
        redraw(cx);
        let want = match r.colors.spelling_error {
            Some(colour) => crate::hsla(colour),
            None => cx.update(|_, cx| cx.theme().highlight_theme.style.status.error(cx)),
        };
        if preset == Preset::KdeBreeze {
            assert_eq!(
                r.colors.spelling_error.map(crate::hsla),
                Some(gpui::red()),
                "K96"
            );
        }
        let field = bounds(cx, FIELD);
        let painted: Vec<gpui::Hsla> = cx.update(|window, _| {
            let b = field.scale(window.scale_factor());
            scene_read::scene_underlines(window)
                .into_iter()
                .filter(|u| b.contains(&u.bounds.center()))
                .map(|u| u.color)
                .collect()
        });
        assert!(
            !painted.is_empty() && painted.iter().all(|&c| c == want),
            "{preset:?}: the wave in {want:?}: {painted:?}"
        );
    }
}

/// The layer keeps one decoration over the selection in
/// `colors.text_selection.foreground` beside the application's own, read
/// from the state on either engine after select-all, and none once the
/// selection is gone.
#[gpui::test]
fn the_selection_is_one_decoration_beside_the_applications(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let selected = crate::hsla(r.colors.text_selection.foreground);
    let own = TextDecoration::new(
        0..1,
        gpui::HighlightStyle {
            color: Some(gpui::blue()),
            ..gpui::HighlightStyle::default()
        },
    );
    let kept = own.clone();
    let held: Rc<RefCell<Option<Entity<InputState>>>> = Rc::default();
    let into = held.clone();
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |window, cx| {
            let state = window.use_keyed_state("decorated-state", cx, |window, cx| {
                InputState::new(window, cx).default_value("Text")
            });
            *into.borrow_mut() = Some(state.clone());
            TextField::input(&state, Input::new(&state))
                .decorations(vec![kept.clone()])
                .into_any_element()
        }),
    );
    redraw(cx);
    let state = held.borrow().clone();
    let Some(state) = state else {
        panic!("the field was not built");
    };
    let decorations =
        |cx: &mut VisualTestContext| cx.update(|_, cx| state.read(cx).decorations().to_vec());
    assert_eq!(
        decorations(cx),
        std::slice::from_ref(&own),
        "the application's alone"
    );
    cx.update(|window, cx| {
        state.update(cx, |s, cx| {
            s.focus(window, cx);
            s.select_all(window, cx);
        })
    });
    redraw(cx);
    redraw(cx);
    let all = decorations(cx);
    assert!(
        all.len() == 2
            && all.contains(&own)
            && all
                .iter()
                .any(|d| d.range == (0..4) && d.style.color == Some(selected)),
        "the selection in {selected:?} beside the application's: {all:?}"
    );
}

/// A disabled field's prefix and suffix are faded once: they take the
/// colour the `Input`'s root hands down, which the layer doubles for
/// gpui-base's halving of the editor's text, and component fades each by
/// half in its own box (`input/input.rs`, `RenderOnce for Input`), so they
/// are drawn in `input.text(DISABLED)`'s colour, faded by
/// `input.disabled_opacity` where stated, exactly: kde-breeze's opaque
/// colour and material-3's translucent one alike. GPUI Fast only.
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn a_disabled_fields_prefix_and_suffix_are_faded_once(base: &mut TestAppContext) {
    let mut app = TestAppContext::build_with_text_system(
        base.dispatcher.clone(),
        None,
        std::sync::Arc::new(PaintedGlyphs),
    );
    let mut alphas = Vec::new();
    for preset in [Preset::KdeBreeze, Preset::Material3] {
        let r = preset_resolved(preset, &ThemeContext::light());
        let off = stated(
            &r.input.text(WidgetState::DISABLED),
            "input.text(DISABLED).color",
        );
        let want = r
            .input
            .disabled_opacity
            .map_or(off, |fade| off.opacity(fade));
        alphas.push(want.a);
        let cx = window_with(
            &mut app,
            Some((preset, ThemeContext::light())),
            Box::new(|window, cx| {
                let state = window.use_keyed_state("prefixed-state", cx, |window, cx| {
                    InputState::new(window, cx).default_value("Text")
                });
                TextField::input(
                    &state,
                    Input::new(&state)
                        .prefix(div().debug_selector(|| "prefix".into()).child("P"))
                        .suffix(div().debug_selector(|| "suffix".into()).child("S")),
                )
                .disabled(true)
                .into_any_element()
            }),
        );
        redraw(cx);
        redraw(cx);
        for part in ["prefix", "suffix"] {
            let b = bounds(cx, part);
            let painted: Vec<Hsla> = cx.update(|window, _| {
                let b = b.scale(window.scale_factor());
                scene_read::scene_glyphs(window)
                    .into_iter()
                    .filter(|(g, _)| b.contains(&g.center()))
                    .map(|(_, colour)| colour)
                    .collect()
            });
            assert!(
                !painted.is_empty() && painted.iter().all(|&c| same(c, want)),
                "{preset:?}: the {part} in {want:?}: {painted:?}"
            );
        }
    }
    assert!(
        alphas.contains(&1.0) && alphas.iter().any(|&a| a < 0.5),
        "precondition: one opaque disabled text and one below half: {alphas:?}"
    );
}

/// Under adwaita, whose disabled field is its enabled self at
/// `input.disabled_opacity`, the whole field is faded once by it: the text
/// in `input.text(DISABLED)`'s colour at that opacity, the frame's fill in
/// `input.field(DISABLED)`'s. GPUI Fast only.
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn a_disabled_field_is_faded_once_as_a_whole(base: &mut TestAppContext) {
    let mut app = TestAppContext::build_with_text_system(
        base.dispatcher.clone(),
        None,
        std::sync::Arc::new(PaintedGlyphs),
    );
    let ctx = ThemeContext::light();
    let r = preset_resolved(Preset::Adwaita, &ctx);
    let fade = r.input.disabled_opacity.filter(|fade| *fade < 1.0);
    assert!(
        fade.is_some(),
        "precondition: adwaita fades a disabled field"
    );
    let fade = fade.unwrap_or(1.0);
    let text = stated(
        &r.input.text(WidgetState::DISABLED),
        "input.text(DISABLED).color",
    )
    .opacity(fade);
    let fill = crate::fill_of(&r.input.field(WidgetState::DISABLED), "input.field");
    assert!(
        matches!(fill, Ok(Some(_))),
        "precondition: adwaita fills a disabled field: {fill:?}"
    );
    let fill = fill.ok().flatten().unwrap_or_default().opacity(fade);
    let (cx, _) = field_window(&mut app, Preset::Adwaita, ctx, Some("Text"), true);
    redraw(cx);
    redraw(cx);
    let painted = glyph_colours(cx);
    assert!(
        !painted.is_empty() && painted.iter().all(|&c| same(c, text)),
        "the text in {text:?}: {painted:?}"
    );
    let field = bounds(cx, FIELD);
    let filled = cx.update(|window, _| {
        let b = field.scale(window.scale_factor());
        scene_quads(window)
            .into_iter()
            .filter(|q| q.bounds.intersects(&b))
            .filter_map(|q| q.background.as_solid())
            .any(|c| same(c, fill))
    });
    assert!(filled, "the frame's fill in {fill:?}");
}

/// G7 review: under adwaita, whose disabled field is wrapped in a box
/// faded as a whole, a disabled and an enabled field side by side in a flex
/// row 400 wide are laid alike: their frames the same size.
#[gpui::test]
fn a_disabled_field_is_laid_as_an_enabled_one_in_a_row(cx: &mut TestAppContext) {
    const ROW: &str = "row";
    let ctx = ThemeContext::light();
    let r = preset_resolved(Preset::Adwaita, &ctx);
    assert!(
        r.input.disabled_opacity.is_some_and(|fade| fade < 1.0),
        "precondition: adwaita fades a disabled field, which wraps it"
    );
    let cx = window_with(
        cx,
        Some((Preset::Adwaita, ctx)),
        Box::new(move |window, cx| {
            let field = |key: &'static str, disabled: bool, window: &mut Window, cx: &mut App| {
                let state = window.use_keyed_state(key, cx, |window, cx| {
                    InputState::new(window, cx).default_value("Text")
                });
                TextField::input(&state, Input::new(&state)).disabled(disabled)
            };
            let enabled = field("enabled", false, window, cx);
            let disabled = field("disabled", true, window, cx);
            div()
                .debug_selector(|| ROW.into())
                .flex()
                .w(px(400.))
                .child(enabled)
                .child(disabled)
                .into_any_element()
        }),
    );
    redraw(cx);
    let row = bounds(cx, ROW);
    // The fields' frames: the tallest filled boxes in the row, from the left.
    let mut frames = cx.update(|window, _| {
        let scale = window.scale_factor();
        scene_quads(window)
            .into_iter()
            .filter(|q| {
                q.background.as_solid().is_some_and(|c| c.a > 0.)
                    && q.bounds.intersects(&row.scale(scale))
            })
            .map(|q| q.bounds)
            .collect::<Vec<_>>()
    });
    let tallest = frames
        .iter()
        .map(|b| b.size.height)
        .fold(gpui::ScaledPixels(0.), |a, b| if b > a { b } else { a });
    frames.retain(|b| b.size.height == tallest);
    frames.sort_by(|a, b| a.left().0.total_cmp(&b.left().0));
    let [enabled, disabled] = frames[..] else {
        panic!("not the two fields' frames: {frames:?}");
    };
    assert!(
        disabled.left() >= enabled.right(),
        "the fields overlap: {enabled:?} {disabled:?}"
    );
    assert_eq!(
        enabled.size, disabled.size,
        "the enabled field's frame {enabled:?} and the disabled one's {disabled:?}"
    );
}

/// Draws the frames a menu's fade-in takes.
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn menu_shown(cx: &mut VisualTestContext) {
    redraw(cx);
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(400));
    cx.update(|window, cx| window.simulate_next_frame(cx));
    redraw(cx);
    redraw(cx);
}

/// G9: where the menu is not the system's, a right click on a themed field
/// opens our menu, not component's: component's rows in its order (Cut,
/// Copy, Paste, a separator, Select All), Cut and Copy disabled with
/// nothing selected, and a chosen row's action dispatched to the field,
/// which Select All selects whole.
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
#[gpui::test]
fn a_right_click_opens_the_themed_menu_with_components_rows(cx: &mut TestAppContext) {
    let (cx, state) = field_window(
        cx,
        Preset::KdeBreeze,
        ThemeContext::light(),
        Some("Hello"),
        false,
    );
    let at = bounds(cx, FIELD).center();
    cx.simulate_mouse_down(at, gpui::MouseButton::Right, gpui::Modifiers::default());
    cx.simulate_mouse_up(at, gpui::MouseButton::Right, gpui::Modifiers::default());
    menu_shown(cx);
    assert!(
        cx.debug_bounds("native-menu-panel-0").is_some(),
        "no themed menu opened"
    );
    for selector in [
        "native-menu-row-0-0",
        "native-menu-row-0-1",
        "native-menu-row-0-2",
        "native-menu-row-0-4",
    ] {
        assert!(cx.debug_bounds(selector).is_some(), "{selector} missing");
    }
    assert!(
        cx.debug_bounds("native-menu-separator").is_some(),
        "no separator before Select All"
    );
    assert!(
        cx.debug_bounds("native-menu-row-0-5").is_none(),
        "more rows than component's"
    );
    let cut = bounds(cx, "native-menu-row-0-0").center();
    cx.simulate_mouse_move(cut, None, gpui::Modifiers::default());
    cx.simulate_click(cut, gpui::Modifiers::default());
    redraw(cx);
    assert!(
        cx.debug_bounds("native-menu-panel-0").is_some(),
        "a click on Cut with nothing selected closed the menu"
    );
    assert_eq!(state.read_with(cx, |s, _| s.value()), "Hello");
    let all = bounds(cx, "native-menu-row-0-4").center();
    cx.simulate_mouse_move(all, None, gpui::Modifiers::default());
    cx.simulate_click(all, gpui::Modifiers::default());
    cx.run_until_parked();
    redraw(cx);
    assert_eq!(
        state.read_with(cx, |s, _| s.selected_range()),
        0..5,
        "Select All did not select the whole text"
    );
    assert!(
        cx.debug_bounds("native-menu-panel-0").is_none(),
        "the menu stayed open after its row ran"
    );
}

/// Review 25 S2: the field's own menu uses up the press outside it where
/// the theme states `layout.context_menu_dismissal` `OutsidePressConsumed`
/// (kde-breeze, K705, K706; adwaita, GN-84.8): a left press on a button
/// beside the field closes the menu and does not click the button, and a
/// right press on the field closes it and opens none. Under material-3, which
/// states no dismissal, the left press closes the menu and clicks the button.
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
#[gpui::test]
fn the_fields_menu_uses_up_the_press_outside_it_where_the_theme_states_it(cx: &mut TestAppContext) {
    use native_theme::ContextMenuDismissal;
    for preset in [Preset::KdeBreeze, Preset::Adwaita, Preset::Material3] {
        let r = preset_resolved(preset, &ThemeContext::light());
        let consumed =
            r.layout.context_menu_dismissal == Some(ContextMenuDismissal::OutsidePressConsumed);
        assert_eq!(
            consumed,
            preset != Preset::Material3,
            "{preset:?}: precondition"
        );
        let clicks = Rc::new(std::cell::Cell::new(0_usize));
        let counted = clicks.clone();
        let cx = window_with_preset_resolved(
            cx,
            &r,
            Box::new(move |window, cx| {
                let state = window.use_keyed_state("field-state", cx, |window, cx| {
                    InputState::new(window, cx).default_value("Hello")
                });
                let counted = counted.clone();
                div()
                    .flex()
                    .flex_col()
                    .w(px(300.))
                    .child(
                        div().debug_selector(|| "beside".into()).child(
                            Button::new("beside")
                                .label("Beside")
                                .on_click(move |_, _, _| counted.set(counted.get() + 1)),
                        ),
                    )
                    .child(
                        div()
                            .debug_selector(|| FIELD.into())
                            .child(TextField::input(&state, Input::new(&state))),
                    )
                    .into_any_element()
            }),
        );
        redraw(cx);
        let field = bounds(cx, FIELD);
        let open = |cx: &mut VisualTestContext, at: gpui::Point<Pixels>| {
            cx.simulate_mouse_down(at, gpui::MouseButton::Right, gpui::Modifiers::default());
            cx.simulate_mouse_up(at, gpui::MouseButton::Right, gpui::Modifiers::default());
            menu_shown(cx);
        };
        open(cx, field.center());
        assert!(
            cx.debug_bounds("native-menu-panel-0").is_some(),
            "{preset:?}: the field's menu did not open"
        );
        let button = bounds(cx, "beside").center();
        cx.simulate_click(button, gpui::Modifiers::default());
        super::overlay::later(cx, 700);
        assert!(
            cx.debug_bounds("native-menu-panel-0").is_none(),
            "{preset:?}: the left press outside left the menu open"
        );
        assert_eq!(
            clicks.get(),
            usize::from(!consumed),
            "{preset:?}: the button's clicks after the press outside the menu"
        );
        // What a right press outside does where no dismissal is stated is
        // gpui-base's, which no theme states.
        if !consumed {
            continue;
        }
        open(cx, field.center());
        let Some(panel) = cx.debug_bounds("native-menu-panel-0") else {
            panic!("{preset:?}: the field's menu did not open again");
        };
        let beside_it = gpui::point(field.left() + px(4.), field.center().y);
        assert!(
            !panel.contains(&beside_it),
            "{preset:?}: the right press lands on the menu"
        );
        open(cx, beside_it);
        super::overlay::later(cx, 700);
        assert!(
            cx.debug_bounds("native-menu-panel-0").is_none(),
            "{preset:?}: a menu open after the right press outside it"
        );
    }
}

/// `TextField::context_menu`: the rows it adds follow component's in the
/// themed menu and run their handlers; it may leave them out; and with no
/// row left no menu opens.
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
#[gpui::test]
fn the_context_menu_hook_decides_the_fields_rows(cx: &mut TestAppContext) {
    use crate::widgets::{MenuBuilder, MenuItem};
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Hook {
        Adds,
        Replaces,
        Empties,
    }
    for hook in [Hook::Adds, Hook::Replaces, Hook::Empties] {
        let ran = Rc::new(std::cell::Cell::new(0));
        let count = ran.clone();
        let cx = window_with(
            cx,
            Some((Preset::KdeBreeze, ThemeContext::light())),
            Box::new(move |window, cx| {
                let state = window.use_keyed_state("hooked", cx, InputState::new);
                let count = count.clone();
                let field =
                    TextField::input(&state, Input::new(&state)).context_menu(move |rows, _, _| {
                        let count = count.clone();
                        let own =
                            MenuItem::new("Own").on_click(move |_, _| count.set(count.get() + 1));
                        match hook {
                            Hook::Adds => rows.separator().item(own),
                            Hook::Replaces => MenuBuilder::new().item(own),
                            Hook::Empties => MenuBuilder::new(),
                        }
                    });
                div()
                    .debug_selector(|| FIELD.into())
                    .child(field)
                    .into_any_element()
            }),
        );
        redraw(cx);
        let at = bounds(cx, FIELD).center();
        cx.simulate_mouse_down(at, gpui::MouseButton::Right, gpui::Modifiers::default());
        cx.simulate_mouse_up(at, gpui::MouseButton::Right, gpui::Modifiers::default());
        menu_shown(cx);
        let (own, after) = match hook {
            Hook::Adds => ("native-menu-row-0-6", "native-menu-row-0-7"),
            Hook::Replaces => ("native-menu-row-0-0", "native-menu-row-0-1"),
            Hook::Empties => {
                assert!(
                    cx.debug_bounds("native-menu-panel-0").is_none(),
                    "a menu of no row opened"
                );
                continue;
            }
        };
        assert!(cx.debug_bounds(after).is_none(), "{hook:?}: more rows");
        let row = bounds(cx, own).center();
        cx.simulate_mouse_move(row, None, gpui::Modifiers::default());
        cx.simulate_click(row, gpui::Modifiers::default());
        redraw(cx);
        assert_eq!(ran.get(), 1, "{hook:?}: the row did not run");
    }
}

/// The labels set are the ones a field's menu letters; English otherwise,
/// as component's `en` labels.
#[gpui::test]
fn the_field_menu_labels_are_english_unless_set(cx: &mut TestAppContext) {
    cx.update(|cx| {
        assert_eq!(
            InputMenuLabels::global(cx).select_all.as_ref(),
            "Select All"
        );
        let labels = InputMenuLabels::default().select_all("Alles auswählen");
        InputMenuLabels::set_global(cx, labels.clone());
        assert_eq!(InputMenuLabels::global(cx), labels);
    });
}

/// A label set reaches the menu a right click opens: Select All lettered
/// past the widest English row widens the menu, whose labels share one
/// column at least its least width wide.
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
#[gpui::test]
fn a_label_set_letters_the_fields_menu(cx: &mut TestAppContext) {
    let (cx, _) = field_window(
        cx,
        Preset::KdeBreeze,
        ThemeContext::light(),
        Some("Hello"),
        false,
    );
    let at = bounds(cx, FIELD).center();
    let long = "Select All of the Text in This Field";
    let mut widths = Vec::new();
    for labels in [None, Some(InputMenuLabels::default().select_all(long))] {
        if let Some(labels) = labels {
            cx.update(|_, cx| InputMenuLabels::set_global(cx, labels));
        }
        cx.simulate_mouse_down(at, gpui::MouseButton::Right, gpui::Modifiers::default());
        cx.simulate_mouse_up(at, gpui::MouseButton::Right, gpui::Modifiers::default());
        menu_shown(cx);
        widths.push(bounds(cx, "native-menu-panel-0").size.width);
        cx.simulate_keystrokes("escape");
        redraw(cx);
        assert!(
            cx.debug_bounds("native-menu-panel-0").is_none(),
            "Escape left the field's menu open"
        );
    }
    let [english, set] = widths[..] else {
        panic!("not two widths: {widths:?}");
    };
    assert!(
        set > english,
        "the menu with the label set ({set:?}) is not wider than the English one ({english:?})"
    );
}

/// A window under kde-breeze light with `edit` applied, drawing a
/// [`TextField::input`] 200 wide over a state holding "Text", read-only
/// where `read_only`, focused; the state.
fn caret_window(
    cx: &mut TestAppContext,
    read_only: bool,
    edit: impl FnOnce(&mut native_theme::ResolvedTheme),
) -> (&mut VisualTestContext, Entity<InputState>) {
    let held: Rc<RefCell<Option<Entity<InputState>>>> = Rc::default();
    let kept = held.clone();
    let cx = window_with_resolved(
        cx,
        Preset::KdeBreeze,
        ThemeContext::light(),
        edit,
        Box::new(move |window, cx| {
            let state = window.use_keyed_state("field-state", cx, |window, cx| {
                InputState::new(window, cx).default_value("Text")
            });
            *kept.borrow_mut() = Some(state.clone());
            div()
                .w(px(200.))
                .debug_selector(|| FIELD.into())
                .child(TextField::input(
                    &state,
                    Input::new(&state).readonly(read_only),
                ))
                .into_any_element()
        }),
    );
    redraw(cx);
    let state = held.borrow().clone();
    let Some(state) = state else {
        panic!("the field was not built");
    };
    activate(cx);
    cx.update(|window, cx| state.update(cx, |s, cx| s.focus(window, cx)));
    redraw(cx);
    (cx, state)
}

/// Whether the field paints its caret, a quad in `colors.caret` no wider
/// than 3 device pixels inside the field's box.
fn caret_shown(cx: &mut VisualTestContext) -> bool {
    let caret = crate::hsla(
        preset_resolved(Preset::KdeBreeze, &ThemeContext::light())
            .colors
            .caret,
    );
    redraw(cx);
    let field = bounds(cx, FIELD);
    cx.update(|window, _| {
        let b = field.scale(window.scale_factor());
        scene_quads(window).into_iter().any(|q| {
            q.bounds.size.width.0 <= 3.0
                && b.contains(&q.bounds.center())
                && q.background.as_solid() == Some(caret)
        })
    })
}

/// K803: a focused read-only field draws no caret where the theme states
/// `caret.shown_in_read_only` false (kde-breeze), and gpui-base's caret
/// where it is unstated; an editable field draws it under both.
#[gpui::test]
fn a_read_only_field_draws_its_caret_as_the_theme_states(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    assert_eq!(r.caret.shown_in_read_only, Some(false), "precondition");
    for (read_only, stated, shown) in [
        (true, true, false),
        (true, false, true),
        (false, true, true),
    ] {
        let cx = &mut cx.clone();
        let (cx, _) = caret_window(cx, read_only, move |r| {
            if !stated {
                r.caret.shown_in_read_only = None;
            }
        });
        assert_eq!(
            caret_shown(cx),
            shown,
            "read-only {read_only}, the datum stated {stated}"
        );
    }
}

/// K954, K955 (core round 67): under kde-breeze's `SolidUntilRelease` a
/// held key blinks from its press, hidden one shown half (500 ms) after it,
/// until it repeats, and stays shown while it repeats; a modifier's press
/// leaves the blink's phase, its release starts it again.
#[gpui::test]
fn a_held_key_and_a_modifier_keep_the_caret_as_kde_does(cx: &mut TestAppContext) {
    use std::time::Duration;
    let (cx, _) = caret_window(cx, false, |_| {});
    let wait = |cx: &mut VisualTestContext, ms: u64| {
        cx.executor().advance_clock(Duration::from_millis(ms));
        cx.run_until_parked();
    };
    super::button::key_down(cx, "a", false);
    cx.run_until_parked();
    wait(cx, 450);
    assert!(caret_shown(cx), "450 ms after the press");
    wait(cx, 150);
    assert!(!caret_shown(cx), "600 ms after the press, before a repeat");
    wait(cx, 60);
    for repeat in 0..20 {
        super::button::key_down(cx, "a", true);
        cx.run_until_parked();
        wait(cx, 40);
        assert!(caret_shown(cx), "repeat {repeat}");
    }
    super::button::key_up(cx, "a");
    cx.run_until_parked();
    wait(cx, 250);
    cx.simulate_modifiers_change(Modifiers::shift());
    cx.run_until_parked();
    wait(cx, 350);
    assert!(!caret_shown(cx), "Shift's press left the phase");
    wait(cx, 500);
    cx.simulate_modifiers_change(Modifiers::default());
    cx.run_until_parked();
    wait(cx, 450);
    assert!(caret_shown(cx), "Shift's release started it again");
    wait(cx, 100);
    assert!(!caret_shown(cx), "one shown half after the release");
}

/// K806: where `input.caret_typing` is `SolidUntilRelease` (kde-breeze) the
/// caret stays shown while a key is held, and its blink starts again,
/// shown, at the key's release, the first hide one shown half (500 ms)
/// later; where it is unstated, gpui-base's caret hides 300 ms after the
/// press.
#[gpui::test]
fn typing_keeps_the_caret_as_the_theme_states(cx: &mut TestAppContext) {
    use std::time::Duration;
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    assert_eq!(
        (r.caret.blink_on_ms, r.caret.blink_off_ms),
        (Some(500), Some(500)),
        "precondition"
    );
    for stated in [true, false] {
        let cx = &mut cx.clone();
        let (cx, _) = caret_window(cx, false, move |r| {
            if !stated {
                r.input.caret_typing = None;
            }
        });
        let wait = |cx: &mut VisualTestContext, ms: u64| {
            cx.executor().advance_clock(Duration::from_millis(ms));
            cx.run_until_parked();
        };
        super::button::key_down(cx, "a", false);
        cx.run_until_parked();
        wait(cx, 400);
        assert_eq!(caret_shown(cx), stated, "stated {stated}: held 400 ms");
        if !stated {
            continue;
        }
        wait(cx, 50);
        super::button::key_up(cx, "a");
        cx.run_until_parked();
        wait(cx, 450);
        assert!(caret_shown(cx), "450 ms after the release");
        wait(cx, 100);
        assert!(!caret_shown(cx), "550 ms after the release");
    }
}

/// kde-more.md K957: under kde-breeze (`input.interaction` `QLineEdit`) Tab
/// into a field selects its whole text; under adwaita, which states no
/// interaction, the field keeps gpui-component's caret with nothing
/// selected.
#[gpui::test]
fn tab_into_a_kde_line_field_selects_its_text(cx: &mut TestAppContext) {
    for (preset, whole) in [(Preset::KdeBreeze, true), (Preset::Adwaita, false)] {
        let mut app = cx.clone();
        let (cx, state) = field_window(&mut app, preset, ThemeContext::light(), Some("abc"), false);
        cx.update(|window, _| window.activate_window());
        // The test window binds no Tab: the key is pressed, and the focus
        // moved as the key would move it.
        cx.simulate_keystrokes("tab");
        cx.update(|window, cx| window.focus_next(cx));
        cx.run_until_parked();
        redraw(cx);
        let (focused, range) = cx.update(|window, cx| {
            (
                gpui::Focusable::focus_handle(state.read(cx), cx).is_focused(window),
                state.read(cx).selected_range(),
            )
        });
        assert!(focused, "{preset:?}: Tab focuses the field");
        assert_eq!(
            range.len() == 3,
            whole,
            "{preset:?}: the selection {range:?}"
        );
    }
}

/// kde-more.md K957 and K1157 measured Tab and Shift+Tab
/// alone: under kde-breeze a focus by Ctrl+Tab, by a click (after a Tab
/// that moved no focus too), after Escape (a popup handing the focus back)
/// or after a mnemonic's Alt+letter (its buddy field) keeps
/// gpui-component's caret, nothing selected.
#[gpui::test]
fn only_a_plain_tab_into_a_kde_line_field_selects_its_text(cx: &mut TestAppContext) {
    for way in ["ctrl-tab", "click", "tab then click", "escape", "alt-f"] {
        let mut app = cx.clone();
        let (cx, state) = field_window(
            &mut app,
            Preset::KdeBreeze,
            ThemeContext::light(),
            Some("abc"),
            false,
        );
        cx.update(|window, _| window.activate_window());
        if way.ends_with("click") {
            if way == "tab then click" {
                // The test window binds no Tab: the key moves no focus.
                cx.simulate_keystrokes("tab");
            }
            let field = bounds(cx, FIELD);
            cx.simulate_click(centre(field), Modifiers::default());
        } else {
            cx.simulate_keystrokes(way);
            cx.update(|window, cx| {
                if way == "ctrl-tab" {
                    window.focus_next(cx);
                } else {
                    let handle = gpui::Focusable::focus_handle(state.read(cx), cx);
                    window.focus(&handle, cx);
                }
            });
        }
        cx.run_until_parked();
        redraw(cx);
        let (focused, range) = cx.update(|window, cx| {
            (
                gpui::Focusable::focus_handle(state.read(cx), cx).is_focused(window),
                state.read(cx).selected_range(),
            )
        });
        assert!(focused, "{way}: the field focused");
        assert!(range.is_empty(), "{way}: the selection {range:?}");
    }
}

/// kde-more.md K1157: under kde-breeze three
/// fields in a column, the middle one focused by code: Shift+Tab focuses
/// the first and selects all its text, Shift+Tab again wraps to the last
/// and selects all of it, and Tab from there wraps to the first and
/// selects all. The field focused by code selects nothing.
#[gpui::test]
fn shift_tab_and_the_wrap_into_a_kde_line_field_select_its_text(cx: &mut TestAppContext) {
    let held: Rc<RefCell<Vec<Entity<InputState>>>> = Rc::default();
    let kept = held.clone();
    let texts = ["alpha one", "beta two", "gamma three"];
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |window, cx| {
            let states = texts.map(|text| {
                window.use_keyed_state(text, cx, |window, cx| {
                    InputState::new(window, cx).default_value(text)
                })
            });
            *kept.borrow_mut() = states.to_vec();
            div()
                .flex()
                .flex_col()
                .children(
                    states
                        .iter()
                        .map(|state| TextField::input(state, Input::new(state))),
                )
                .into_any_element()
        }),
    );
    redraw(cx);
    let states = held.borrow().clone();
    assert_eq!(states.len(), 3, "the three fields built");
    let (Some(first), Some(middle), Some(last)) = (states.first(), states.get(1), states.get(2))
    else {
        return;
    };
    cx.update(|window, _| window.activate_window());
    cx.update(|window, cx| {
        let handle = gpui::Focusable::focus_handle(middle.read(cx), cx);
        window.focus(&handle, cx);
    });
    cx.run_until_parked();
    redraw(cx);
    let selected = |cx: &mut VisualTestContext, state: &Entity<InputState>| {
        cx.update(|window, cx| {
            (
                gpui::Focusable::focus_handle(state.read(cx), cx).is_focused(window),
                state.read(cx).selected_range(),
            )
        })
    };
    let (focused, range) = selected(cx, middle);
    assert!(focused, "code: the middle field focused");
    assert!(range.is_empty(), "code: the selection {range:?}");
    for (keys, from, to, length, what) in [
        ("shift-tab", middle, first, 9, "Shift+Tab to the first"),
        (
            "shift-tab",
            first,
            last,
            11,
            "Shift+Tab wrapping to the last",
        ),
        ("tab", last, first, 9, "Tab wrapping to the first"),
    ] {
        // The test window binds no Tab, so the key reaches the focused
        // field as text, which would replace its selection: left at a caret.
        from.update(cx, |input, cx| input.set_selected_range(0..0, cx));
        to.update(cx, |input, cx| input.set_selected_range(0..0, cx));
        // The key is pressed, and the focus moved as the key would move it.
        cx.simulate_keystrokes(keys);
        cx.update(|window, cx| {
            if keys == "tab" {
                window.focus_next(cx);
            } else {
                window.focus_prev(cx);
            }
        });
        cx.run_until_parked();
        redraw(cx);
        let (focused, range) = selected(cx, to);
        assert!(focused, "{what}: the field focused");
        assert_eq!(range, 0..length, "{what}: the selection");
    }
}

/// Probe Q63, K1171: in KDE's fields Ctrl+Insert copies, Shift+Insert
/// pastes and Shift+Delete cuts, and Shift+Delete with nothing selected
/// does nothing, the clipboard kept; GPUI Kit 1.1.0 binds the three so off
/// macOS (gpui-base `input/base/state.rs`, `init`, and `InputState::cut`,
/// which writes nothing without a selection), and the text field keeps them.
#[cfg(not(target_os = "macos"))]
#[gpui::test]
fn the_text_field_keeps_the_insert_and_delete_clipboard_keys(cx: &mut TestAppContext) {
    let (cx, state) = field_window(
        cx,
        Preset::KdeBreeze,
        ThemeContext::light(),
        Some("alpha beta gamma"),
        false,
    );
    cx.update(|window, cx| {
        let handle = gpui::Focusable::focus_handle(state.read(cx), cx);
        window.focus(&handle, cx);
    });
    redraw(cx);
    let clipboard =
        |cx: &mut VisualTestContext| cx.read_from_clipboard().and_then(|item| item.text());
    let select = |cx: &mut VisualTestContext, range: std::ops::Range<usize>| {
        cx.update(|_, cx| state.update(cx, |state, cx| state.set_selected_range(range, cx)));
    };
    let value = |cx: &mut VisualTestContext| cx.update(|_, cx| state.read(cx).value().to_string());

    select(cx, 6..10);
    cx.simulate_keystrokes("ctrl-insert");
    cx.run_until_parked();
    assert_eq!(clipboard(cx).as_deref(), Some("beta"), "Ctrl+Insert copies");
    assert_eq!(value(cx), "alpha beta gamma", "Ctrl+Insert keeps the text");

    cx.write_to_clipboard(gpui::ClipboardItem::new_string("CLIP".to_string()));
    select(cx, 6..6);
    cx.simulate_keystrokes("shift-delete");
    cx.run_until_parked();
    assert_eq!(
        value(cx),
        "alpha beta gamma",
        "Shift+Delete with nothing selected"
    );
    assert_eq!(clipboard(cx).as_deref(), Some("CLIP"), "the clipboard kept");

    select(cx, 6..10);
    cx.simulate_keystrokes("shift-insert");
    cx.run_until_parked();
    assert_eq!(
        value(cx),
        "alpha CLIP gamma",
        "Shift+Insert pastes over the selection"
    );

    cx.write_to_clipboard(gpui::ClipboardItem::new_string("X".to_string()));
    select(cx, 6..10);
    cx.simulate_keystrokes("shift-delete");
    cx.run_until_parked();
    assert_eq!(value(cx), "alpha  gamma", "Shift+Delete cuts");
    assert_eq!(
        clipboard(cx).as_deref(),
        Some("CLIP"),
        "the cut text on the clipboard"
    );
}

/// A text field's keys by `input.interaction`, the caret in "quick" before:
/// macOS's Home and End do nothing and its Up and Down go to the text's ends
/// (macos-rows.md F2I-1.1, F2I-1.5), and Command with Left and Right, which
/// gpui-base binds on macOS alone, to the line's (F2I-1.2); Escape keeps the
/// text and the focus in
/// macOS's and GNOME's (F2I-1.7; gnome-rows.md GN-23). Under a silent theme
/// Home and End go to the ends.
#[gpui::test]
fn a_text_fields_keys_are_its_toolkits(base: &mut TestAppContext) {
    use native_theme::InputInteraction::{GtkEntry, NsTextField};
    const TEXT: &str = "a quick fox";
    for (toolkit, key, caret) in [
        (Some(NsTextField), "home", 4),
        (Some(NsTextField), "end", 4),
        (Some(NsTextField), "up", 0),
        (Some(NsTextField), "down", TEXT.len()),
        (Some(NsTextField), "escape", 4),
        #[cfg(target_os = "macos")]
        (Some(NsTextField), "cmd-left", 0),
        #[cfg(target_os = "macos")]
        (Some(NsTextField), "cmd-right", TEXT.len()),
        (Some(GtkEntry), "escape", 4),
        (None, "home", 0),
        (None, "end", TEXT.len()),
    ] {
        // `gpui_component::init` binds its keys again at each window, in one
        // application over those the connector takes out once.
        let mut base = base.new_app();
        let held: Rc<RefCell<Option<Entity<InputState>>>> = Rc::default();
        let kept = held.clone();
        let cx = window_with_resolved(
            &mut base,
            Preset::KdeBreeze,
            ThemeContext::light(),
            |r| r.input.interaction = toolkit,
            Box::new(move |window, cx| {
                let state = window.use_keyed_state("field-state", cx, |window, cx| {
                    InputState::new(window, cx).default_value(TEXT)
                });
                *kept.borrow_mut() = Some(state.clone());
                TextField::input(&state, Input::new(&state)).into_any_element()
            }),
        );
        redraw(cx);
        let state = held.borrow().clone().expect("the field was drawn");
        cx.update(|window, cx| {
            state.update(cx, |state, cx| {
                state.focus(window, cx);
                state.set_selected_range(4..4, cx);
            });
        });
        cx.run_until_parked();
        redraw(cx);
        activate_key(cx, key);
        cx.run_until_parked();
        let (text, selected, focused) = cx.update(|window, cx| {
            let focused = gpui::Focusable::focus_handle(state.read(cx), cx).is_focused(window);
            let state = state.read(cx);
            (state.value().to_string(), state.selected_range(), focused)
        });
        assert_eq!(selected, caret..caret, "{toolkit:?}: {key}");
        assert_eq!((text.as_str(), focused), (TEXT, true), "{toolkit:?}: {key}");
    }
}
