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
use native_theme::WidgetState;

use super::*;

/// The field's wrapper's debug selector.
const FIELD: &str = "field";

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
/// kde-breeze, windows-11 and macos-tahoe. The placeholder is read on two
/// frames: the `canvas` before the field sets the editor's style on every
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
    for preset in [Preset::KdeBreeze, Preset::Windows11, Preset::MacosTahoe] {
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
    for preset in [Preset::KdeBreeze, Preset::MacosTahoe, Preset::Windows11] {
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

/// K162: kde-breeze shows a focused field by its line, in DecorationFocus
/// (`input.field(FOCUSED)`'s stroke, #3daee9 in light, platform-facts.md
/// §2.4), after a click and after a key. Whether a ring goes round it
/// follows what the theme states (`the_field_ring_after_a_click_and_a_key`).
#[gpui::test]
fn kde_shows_a_focused_field_by_its_line_alone(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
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
/// the 1 `geometry::text_area` adds on the root and the editor's 4 at
/// `Size::XSmall`; down, the line and the 5 on the root over the editor's 0,
/// the first line's box from there, the glyph on its baseline (gpui-fast
/// `text_system/line.rs`: half of what the line leaves of the layout's
/// ascent and descent above it, then the ascent; gpui's test text system
/// lays an ascent of 1025 and a descent of -275 of 1000, src/platform.rs,
/// `NoopTextSystem::layout_line`). The same for a `Textarea` the application sizes
/// `Size::XSmall` and refines with `geometry::text_area` without the layer,
/// as the README says. Read from the glyphs' origins, GPUI Fast only.
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn the_text_areas_text_sits_6_in_across_and_down(base: &mut TestAppContext) {
    use gpui_component::StyledExt as _;
    use gpui_component::input::{Textarea, TextareaState};
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let refined = crate::geometry::text_area(&r);
    assert!(refined.is_ok(), "geometry::text_area applies to kde-breeze");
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
        let (left, top) = cx.update(|window, _| {
            let scale = window.scale_factor();
            let b = field.scale(scale);
            scene_read::scene_glyphs(window)
                .into_iter()
                .filter(|(g, _)| b.contains(&g.center()))
                .map(|(g, _)| {
                    (
                        (g.origin.x.0 - b.origin.x.0) / scale,
                        (g.origin.y.0 - b.origin.y.0) / scale,
                    )
                })
                .fold((f32::MAX, f32::MAX), |(x, y), (gx, gy)| {
                    (x.min(gx), y.min(gy))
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
        let want = 6.0 + baseline;
        assert!(
            (top - want).abs() <= 1.0,
            "{what}: the first line's baseline {top} from the frame's top, want {want}"
        );
    }
}

/// A number field 84 wide under kde-breeze, in a box 32 high:
/// `input.step_column` places one column of the two step buttons (K161: 20
/// wide, each 10 high, up above down, its right edge 2 from the field's
/// outer edge), centred down the field, which `geometry::input` makes
/// `input.field(NONE).min_size[1]` high.
#[gpui::test]
fn the_step_column_stands_where_input_step_column_places_it(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    assert_eq!(r.input.step_column, Some([2.0, 20.0, 20.0]), "K161");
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
                        .h(px(32.))
                        .child(TextField::number(&state)),
                )
                .into_any_element()
        }),
    );
    redraw(cx);
    let outer = bounds(cx, FIELD);
    let height = r.input.field(WidgetState::NONE).min_size[1].map(px);
    assert!(height.is_some(), "kde-breeze states the field's height");
    let field = gpui::Bounds::new(
        outer.origin,
        gpui::size(outer.size.width, height.unwrap_or_default()),
    );
    let (up, down) = (bounds(cx, "native-step-up"), bounds(cx, "native-step-down"));
    for (b, what) in [(up, "up"), (down, "down")] {
        assert_eq!(b.size.width, px(20.), "{what}: 20 wide: {b:?}");
        assert_eq!(b.size.height, px(10.), "{what}: 10 high: {b:?}");
        assert_eq!(
            field.right() - b.right(),
            px(2.),
            "{what}: 2 from the outer edge: {b:?} in {field:?}"
        );
    }
    assert_eq!(up.bottom(), down.top(), "up above down");
    assert_eq!(
        up.top() - field.top(),
        field.bottom() - down.bottom(),
        "centred down the field: {up:?} {down:?} in {field:?}"
    );
}

/// M9-177 under the connector's number field: no step glyph overflows its
/// step. Under macos-tahoe, which states no `marks.arrow` and whose field
/// leaves each step shorter than `icons.sizes.small`, component's chevrons
/// are a step tall, each inside its step and inside the field.
#[gpui::test]
fn a_step_glyph_fits_its_step(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::MacosTahoe, &ThemeContext::light());
    let field = r.input.field(WidgetState::NONE);
    let step = field.min_size[1]
        .zip(crate::stroke_width_of(&field))
        .map(|(height, line)| (height - line - line) / 2.0);
    assert!(
        r.marks.arrow.is_none()
            && r.input.step_column.is_none()
            && step
                .zip(r.icons.sizes.small)
                .is_some_and(|(step, small)| step < small),
        "macos-tahoe now states an arrow mark or a step column, or a step as tall as a small icon, so this test no longer runs the capped case"
    );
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
        assert_eq!(
            Some(glyph.size.height.as_f32()),
            step,
            "the glyph is not a step tall: {glyph:?}"
        );
    }
}

/// A spell checker that finds the first word misspelled.
struct FirstWordWrong;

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

/// A disabled field's prefix takes the colour the `Input`'s root hands
/// down, which the layer doubles for gpui-base's halving of the editor's
/// text alone; kde-breeze's disabled text is opaque, so the prefix is drawn
/// in it exactly. A translucent one reaches a prefix at twice its alpha, a
/// limit the README names. GPUI Fast only.
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn a_disabled_fields_prefix_takes_the_roots_colour(base: &mut TestAppContext) {
    let mut app = TestAppContext::build_with_text_system(
        base.dispatcher.clone(),
        None,
        std::sync::Arc::new(PaintedGlyphs),
    );
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let off = stated(
        &r.input.text(WidgetState::DISABLED),
        "input.text(DISABLED).color",
    );
    let cx = window_with(
        &mut app,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(|window, cx| {
            let state = window.use_keyed_state("prefixed-state", cx, |window, cx| {
                InputState::new(window, cx).default_value("Text")
            });
            TextField::input(
                &state,
                Input::new(&state).prefix(div().debug_selector(|| "prefix".into()).child("P")),
            )
            .disabled(true)
            .into_any_element()
        }),
    );
    redraw(cx);
    redraw(cx);
    let prefix = bounds(cx, "prefix");
    let painted: Vec<Hsla> = cx.update(|window, _| {
        let b = prefix.scale(window.scale_factor());
        scene_read::scene_glyphs(window)
            .into_iter()
            .filter(|(g, _)| b.contains(&g.center()))
            .map(|(_, colour)| colour)
            .collect()
    });
    assert_eq!(off.a, 1.0, "kde-breeze's disabled text is opaque");
    let want = off;
    assert!(
        !painted.is_empty() && painted.iter().all(|&c| same(c, want)),
        "the prefix in {want:?}: {painted:?}"
    );
}
