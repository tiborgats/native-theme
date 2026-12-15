//! G4's tests (0.8.3 spec, the gpui part, G4, Tests): the colours of a text
//! field's glyphs, the text area's text place, the ring, a step button at
//! its bound, read from the painted scene. A glyph's colour is read in the
//! GPUI Fast form alone, whose scene a test reads glyphs from
//! ([`scene_read::scene_glyphs`]), under [`PaintedGlyphs`].

#[cfg(feature = "gpui-fast")]
use gpui::{Hsla, Rgba};
use gpui_component::input::{Input, InputState};
use native_theme::WidgetState;

use super::*;

/// The field's wrapper's debug selector.
const FIELD: &str = "field";

/// A text system that lays text out as gpui's test one does and gives
/// every glyph one device pixel to paint: gpui's test one gives every glyph
/// empty raster bounds, so a frame laid out with it paints no glyph
/// (gpui-fast src/platform.rs, `NoopTextSystem::glyph_raster_bounds`).
/// With this one each glyph is a sprite in its run's colour, at the
/// glyph's origin. The showcase's tests have their own
/// (`examples/showcase-gpui/tests.rs`, `PaintedGlyphs`): an example and the
/// library's tests share no code.
#[cfg(feature = "gpui-fast")]
struct PaintedGlyphs;

#[cfg(feature = "gpui-fast")]
impl gpui::PlatformTextSystem for PaintedGlyphs {
    fn add_fonts(&self, fonts: Vec<std::borrow::Cow<'static, [u8]>>) -> gpui::Result<()> {
        gpui::NoopTextSystem.add_fonts(fonts)
    }
    fn all_font_names(&self) -> Vec<String> {
        gpui::NoopTextSystem.all_font_names()
    }
    fn font_id(&self, descriptor: &gpui::Font) -> gpui::Result<gpui::FontId> {
        gpui::NoopTextSystem.font_id(descriptor)
    }
    fn font_metrics(&self, font_id: gpui::FontId) -> gpui::FontMetrics {
        gpui::NoopTextSystem.font_metrics(font_id)
    }
    fn typographic_bounds(
        &self,
        font_id: gpui::FontId,
        glyph_id: gpui::GlyphId,
    ) -> gpui::Result<Bounds<f32>> {
        gpui::NoopTextSystem.typographic_bounds(font_id, glyph_id)
    }
    fn advance(
        &self,
        font_id: gpui::FontId,
        glyph_id: gpui::GlyphId,
    ) -> gpui::Result<gpui::Size<f32>> {
        gpui::NoopTextSystem.advance(font_id, glyph_id)
    }
    fn glyph_for_char(&self, font_id: gpui::FontId, ch: char) -> Option<gpui::GlyphId> {
        gpui::NoopTextSystem.glyph_for_char(font_id, ch)
    }
    fn glyph_raster_bounds(
        &self,
        _: &gpui::RenderGlyphParams,
    ) -> gpui::Result<Bounds<gpui::DevicePixels>> {
        Ok(Bounds {
            origin: point(gpui::DevicePixels(0), gpui::DevicePixels(0)),
            size: gpui::size(gpui::DevicePixels(1), gpui::DevicePixels(1)),
        })
    }
    fn rasterize_glyph(
        &self,
        _: &gpui::RenderGlyphParams,
        raster_bounds: Bounds<gpui::DevicePixels>,
    ) -> gpui::Result<(gpui::Size<gpui::DevicePixels>, Vec<u8>)> {
        Ok((raster_bounds.size, vec![u8::MAX]))
    }
    fn layout_line(
        &self,
        text: &str,
        font_size: Pixels,
        runs: &[gpui::FontRun],
    ) -> gpui::LineLayout {
        #[allow(
            clippy::disallowed_methods,
            reason = "gpui's no-op test text system, not the Linux or macOS one the ban is for"
        )]
        gpui::NoopTextSystem.layout_line(text, font_size, runs)
    }
    fn recommended_rendering_mode(
        &self,
        font_id: gpui::FontId,
        font_size: Pixels,
    ) -> gpui::TextRenderingMode {
        gpui::NoopTextSystem.recommended_rendering_mode(font_id, font_size)
    }
}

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
/// platform-facts §2.29, measured 6 from the outer edge): the line, the 1
/// `geometry::text_area` adds on the root and the editor's 4 at
/// `Size::XSmall`. Read from the first glyph's origin, GPUI Fast only.
#[cfg(feature = "gpui-fast")]
#[gpui::test]
fn the_text_areas_text_starts_at_5(base: &mut TestAppContext) {
    use gpui_component::StyledExt as _;
    use gpui_component::input::{Textarea, TextareaState};
    let mut app = TestAppContext::build_with_text_system(
        base.dispatcher.clone(),
        None,
        std::sync::Arc::new(PaintedGlyphs),
    );
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let refined = crate::geometry::text_area(&r);
    assert!(refined.is_ok(), "geometry::text_area applies to kde-breeze");
    let Ok(refined) = refined else { return };
    let cx = window_with(
        &mut app,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(move |window, cx| {
            let state = window.use_keyed_state("area-state", cx, |window, cx| {
                TextareaState::new(window, cx).default_value("Text")
            });
            div()
                .debug_selector(|| FIELD.into())
                .child(TextField::area(
                    &state,
                    Textarea::new(&state).refine_style(&refined),
                ))
                .into_any_element()
        }),
    );
    redraw(cx);
    redraw(cx);
    let field = bounds(cx, FIELD);
    let first = cx.update(|window, _| {
        let scale = window.scale_factor();
        let b = field.scale(scale);
        scene_read::scene_glyphs(window)
            .into_iter()
            .filter(|(g, _)| b.contains(&g.center()))
            .map(|(g, _)| (g.origin.x.0 - b.origin.x.0) / scale)
            .fold(f32::MAX, f32::min)
    });
    let field = r.text_area.field(WidgetState::NONE);
    let line = crate::stroke_width_of(&field).unwrap_or_default();
    let padding = crate::padding_of(&field)[3].unwrap_or_default();
    assert_eq!(
        (line, padding),
        (1.0, 5.0),
        "kde-breeze's text area states a 1 px line and 5 of padding"
    );
    assert_eq!(
        first,
        line + padding,
        "the text's first glyph from the frame's outer edge"
    );
}
