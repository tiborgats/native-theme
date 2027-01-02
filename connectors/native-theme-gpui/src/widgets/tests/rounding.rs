//! G18's trials (0.8.3 spec, the gpui part, G18): what is left of a stated
//! line, of a box at fractional places and of a centred text's baseline once
//! gpui has rounded them.

use super::*;

/// A button's label under kde-breeze is laid at the line its style states,
/// 18 logical pixels, at scale 1; at 1.25 that is 22.5 device pixels, which
/// gpui lays as 22, halves toward zero (gpui 0.3.0 elements/text.rs,
/// `TextLayout::measurement`, `Window::pixel_snap`), where Qt keeps 18
/// logical pixels (kde-more.md K176).
#[gpui::test]
fn a_stated_whole_line_is_whole_device_pixels(cx: &mut TestAppContext) {
    let cx = window_with(
        cx,
        Some((Preset::KdeBreeze, ThemeContext::light())),
        Box::new(|_, _| Button::new("b").label("Label").into_any_element()),
    );
    for (scale, device) in [(1.0, 18.0), (1.25, 22.0), (2.0, 36.0)] {
        cx.simulate_scale_factor_change(scale);
        redraw(cx);
        let label = bounds(cx, "b-label");
        let [top, height] = [label.top(), label.size.height].map(|v| f32::from(v) * scale);
        assert!(
            (height - device).abs() < 0.001,
            "at {scale}: {height} device pixels"
        );
        assert!(
            (top - top.round()).abs() < 0.001,
            "at {scale}: the label's top at {top}"
        );
    }
}

/// A box at fractional places has each outer edge on the nearest device
/// pixel, halves toward zero, so its length is the difference of two rounded
/// edges (gpui 0.3.0 taffy.rs, `TaffyLayoutEngine::layout_bounds`).
#[gpui::test]
fn a_box_at_fractional_places_has_its_edges_on_device_pixels(cx: &mut TestAppContext) {
    const PLACES: [(f32, f32); 4] = [(10.4, 20.3), (10.5, 20.0), (10.6, 20.3), (11.2, 19.4)];
    let cx = window_with(
        cx,
        None,
        Box::new(|_, _| {
            div()
                .relative()
                .size(px(100.))
                .children(PLACES.into_iter().enumerate().map(|(ix, (at, long))| {
                    div()
                        .debug_selector(move || format!("box-{ix}"))
                        .absolute()
                        .left(px(at))
                        .top(px(at))
                        .w(px(long))
                        .h(px(long))
                }))
                .into_any_element()
        }),
    );
    let snapped = |device: f32| (device - 0.5).ceil();
    for scale in [1.0, 1.25] {
        cx.simulate_scale_factor_change(scale);
        redraw(cx);
        for ((at, long), name) in PLACES.into_iter().zip(["box-0", "box-1", "box-2", "box-3"]) {
            let b = bounds(cx, name);
            // A stated length is on whole device pixels before the layout
            // (`taffy.rs`, pre-layout rounding).
            let near = snapped(at * scale);
            let far = near + snapped(long * scale);
            let drawn = [b.left(), b.right(), b.top(), b.bottom()].map(|v| f32::from(v) * scale);
            let close = drawn
                .into_iter()
                .zip([near, far, near, far])
                .all(|(drawn, rule)| (drawn - rule).abs() < 0.001);
            assert!(
                close,
                "{name} at {scale}: {drawn:?}, the rule {near} to {far}"
            );
        }
    }
}

/// A text's box is its shaped width rounded up to a whole logical pixel
/// (gpui 0.3.0 elements/text.rs and gpui-fast 0.1.23 fast/text.rs, the
/// text's `size.width`), then up to a whole device pixel (taffy.rs,
/// `snap_measured_size_to_device_pixels`), and what follows it starts at
/// that edge: no element the connector builds from gpui's keeps a label's
/// fractional width (the trial of showcase entries 493 and 662).
#[gpui::test]
fn a_texts_width_is_rounded_up_to_whole_pixels(cx: &mut TestAppContext) {
    // gpui's test text system lays each letter 0.6 of the size wide
    // (`NoopTextSystem::layout_line`): three letters at 11 are 19.8.
    const SIZE: f32 = 11.0;
    const TEXT: &str = "Lab";
    let cx = window_with(
        cx,
        None,
        Box::new(|_, _| {
            div()
                .flex()
                .flex_row()
                .text_size(px(SIZE))
                .child(div().debug_selector(|| "text".into()).child(TEXT))
                .child(
                    div()
                        .debug_selector(|| "after".into())
                        .w(px(10.))
                        .h(px(10.)),
                )
                .into_any_element()
        }),
    );
    for scale in [1.0, 1.25, 1.5] {
        cx.simulate_scale_factor_change(scale);
        redraw(cx);
        let shaped = cx.update(|window, _| {
            let runs = [window.text_style().to_run(TEXT.len())];
            #[allow(
                clippy::disallowed_methods,
                reason = "the text holds no newline and its one run is the whole text, so it \
                          neither splits a character nor runs past the text, the cases the ban \
                          names"
            )]
            let line = window
                .text_system()
                .shape_line(TEXT.into(), px(SIZE), &runs, None);
            f32::from(line.width())
        });
        assert!(
            shaped.fract() > 0.0,
            "the shaped width {shaped} is fractional"
        );
        let [text, after] = ["text", "after"].map(|name| bounds(cx, name));
        let [left, right] = [text.left(), text.right()].map(|v| f32::from(v) * scale);
        let rule = (shaped.ceil() * scale).ceil();
        assert!(
            (right - left - rule).abs() < 0.001,
            "at {scale}: {left} to {right} device pixels, the rule {rule} wide"
        );
        assert!(
            (left - left.round()).abs() < 0.001,
            "at {scale}: the text's left edge at {left}"
        );
        assert_eq!(
            after.left(),
            text.right(),
            "at {scale}: what follows starts at the text's edge"
        );
    }
}

/// The baselines of our widgets' labels beside Qt's (kde-more.md K188): read
/// from the scene on GPUI Fast, and on GPUI, whose scene shows no glyph, from
/// the pixels its headless renderer draws, where the machine has a GPU
/// adapter (`NT_NO_GPU=1` says that it has none).
pub(super) mod baselines {
    use gpui::{FontId, FontMetrics, GlyphId, LineLayout};
    use native_theme::{
        FaceLineMetrics, FontSize, OsFont, ResolvedTheme, SystemOverrides, TextStyle, WidgetState,
    };

    use super::*;

    /// Noto Sans' ascent and descent in its 1000 units per em (kde-more.md
    /// K175).
    const ASCENT: u16 = 1069;
    const DESCENT: u16 = 293;

    /// Where the pixel of a glyph lies in the control's box, and where Qt's
    /// baseline does, in device pixels from its top.
    struct Row {
        points: f32,
        scale: f32,
        high: f32,
        drawn: Vec<f32>,
        qt: f32,
    }

    /// A text system that lays a line as gpui's test one does, in a face of
    /// Noto Sans' line metrics, and gives every glyph one device pixel on its
    /// baseline row, at the glyph's origin.
    pub(in crate::widgets::tests) struct NotoSansLines;

    thread_local! {
        /// Each glyph [`NotoSansLines`] was asked the raster bounds of, at
        /// its scale, with its horizontal subpixel variant: both engines ask
        /// as they paint a glyph not yet cached (`Window::paint_glyph`).
        static VARIANTS: std::cell::RefCell<Vec<(GlyphId, f32, u8)>> =
            const { std::cell::RefCell::new(Vec::new()) };
    }

    impl gpui::PlatformTextSystem for NotoSansLines {
        fn add_fonts(&self, fonts: Vec<std::borrow::Cow<'static, [u8]>>) -> gpui::Result<()> {
            gpui::NoopTextSystem.add_fonts(fonts)
        }
        fn all_font_names(&self) -> Vec<String> {
            gpui::NoopTextSystem.all_font_names()
        }
        fn font_id(&self, descriptor: &gpui::Font) -> gpui::Result<FontId> {
            gpui::NoopTextSystem.font_id(descriptor)
        }
        fn font_metrics(&self, font_id: FontId) -> FontMetrics {
            FontMetrics {
                ascent: f32::from(ASCENT),
                descent: -f32::from(DESCENT),
                ..gpui::NoopTextSystem.font_metrics(font_id)
            }
        }
        fn typographic_bounds(
            &self,
            font_id: FontId,
            glyph_id: GlyphId,
        ) -> gpui::Result<Bounds<f32>> {
            gpui::NoopTextSystem.typographic_bounds(font_id, glyph_id)
        }
        fn advance(&self, font_id: FontId, glyph_id: GlyphId) -> gpui::Result<gpui::Size<f32>> {
            gpui::NoopTextSystem.advance(font_id, glyph_id)
        }
        fn glyph_for_char(&self, font_id: FontId, ch: char) -> Option<GlyphId> {
            gpui::NoopTextSystem.glyph_for_char(font_id, ch)
        }
        fn glyph_raster_bounds(
            &self,
            params: &gpui::RenderGlyphParams,
        ) -> gpui::Result<Bounds<gpui::DevicePixels>> {
            VARIANTS.with(|told| {
                told.borrow_mut().push((
                    params.glyph_id,
                    params.scale_factor,
                    params.subpixel_variant.x,
                ))
            });
            Ok(Bounds {
                origin: gpui::point(gpui::DevicePixels(0), gpui::DevicePixels(0)),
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
        fn layout_line(&self, text: &str, font_size: Pixels, runs: &[gpui::FontRun]) -> LineLayout {
            #[allow(
                clippy::disallowed_methods,
                reason = "gpui's no-op test text system, not the Linux or macOS one the ban is for"
            )]
            let mut line = gpui::NoopTextSystem.layout_line(text, font_size, runs);
            // Each glyph by its character, which gpui's no-op system gives one
            // id for every character of one UTF-16 unit: [`VARIANTS`] tells
            // a label's first glyph by it.
            for run in &mut line.runs {
                let mut glyphs = std::mem::take(&mut run.glyphs).into_vec();
                for glyph in &mut glyphs {
                    if let Some(c) = text.get(glyph.index..).and_then(|rest| rest.chars().next()) {
                        glyph.id = GlyphId(u32::from(c));
                    }
                }
                run.glyphs = gpui::ShapedGlyphs::from_vec(glyphs);
            }
            LineLayout {
                ascent: font_size * (f32::from(ASCENT) / 1000.0),
                descent: font_size * (f32::from(DESCENT) / 1000.0),
                ..line
            }
        }
        fn recommended_rendering_mode(
            &self,
            font_id: FontId,
            font_size: Pixels,
        ) -> gpui::TextRenderingMode {
            gpui::NoopTextSystem.recommended_rendering_mode(font_id, font_size)
        }
    }

    /// kde-breeze light with Noto Sans at `points` as the system's UI font.
    fn breeze_at(points: f32) -> ResolvedTheme {
        breeze_spaced(points, 0)
    }

    /// [`breeze_at`] with `gap` of the face's units between two lines.
    pub(in crate::widgets::tests) fn breeze_spaced(points: f32, gap: i32) -> ResolvedTheme {
        breeze_spaced_in(points, gap, &ThemeContext::light())
    }

    /// [`breeze_spaced`] for `ctx`, light or dark.
    pub(in crate::widgets::tests) fn breeze_spaced_in(
        points: f32,
        gap: i32,
        ctx: &ThemeContext,
    ) -> ResolvedTheme {
        let mut system = SystemOverrides::default();
        system.ui_font = Some(
            OsFont::new(
                Some(std::sync::Arc::from("Noto Sans")),
                Some(FontSize::Pt(points)),
                None,
                None,
                None,
            )
            .with_line_metrics(
                FaceLineMetrics::new(1000, i32::from(ASCENT), i32::from(DESCENT))
                    .with_line_gap(gap),
            ),
        );
        native_theme::Theme::preset(Preset::KdeBreeze)
            .with_system_overrides(system)
            .resolve(ctx)
    }

    /// The scales the trial runs at. K188 was measured at 1 and the rows are
    /// asserted at the whole ones; at the others they are printed.
    const SCALES: [f32; 4] = [1.0, 1.25, 1.5, 2.0];

    type Content = fn(&mut Window, &mut App) -> AnyElement;

    /// [`drawn_at`] each of [`SCALES`].
    fn drawn(
        base: &mut TestAppContext,
        r: &ResolvedTheme,
        colour: gpui::Hsla,
        content: Content,
    ) -> Vec<(f32, Vec<f32>)> {
        drawn_at(base, r, colour, content, &SCALES)
    }

    /// How high the box of `content` is under `r` at each of `scales`, in
    /// logical pixels, and the device rows its glyphs are in, from its top.
    #[cfg(feature = "gpui-fast")]
    fn drawn_at(
        base: &mut TestAppContext,
        r: &ResolvedTheme,
        _: gpui::Hsla,
        content: Content,
        scales: &[f32],
    ) -> Vec<(f32, Vec<f32>)> {
        let mut app = TestAppContext::build_with_text_system(
            base.dispatcher.clone(),
            None,
            std::sync::Arc::new(NotoSansLines),
        );
        let cx = window_with_preset_resolved(
            &mut app,
            r,
            Box::new(move |window, cx| {
                div()
                    .debug_selector(|| "control".into())
                    .flex()
                    .flex_col()
                    .child(content(window, cx))
                    .into_any_element()
            }),
        );
        let at_scale = |scale: f32| {
            cx.simulate_scale_factor_change(scale);
            redraw(cx);
            let at = bounds(cx, "control");
            let glyphs = cx.update(|window, _| scene_read::scene_glyphs(window));
            let rows = glyphs
                .into_iter()
                .map(|(glyph, _)| glyph.origin.y.0 - f32::from(at.top()) * scale);
            (f32::from(at.size.height), rows.collect())
        };
        scales.iter().copied().map(at_scale).collect()
    }

    /// The same, the glyphs told by their `colour`, which nothing else in the
    /// box has; empty without a GPU adapter.
    #[cfg(not(feature = "gpui-fast"))]
    fn drawn_at(
        _: &mut TestAppContext,
        r: &ResolvedTheme,
        colour: gpui::Hsla,
        content: Content,
        scales: &[f32],
    ) -> Vec<(f32, Vec<f32>)> {
        use gpui_component::ElementExt as _;
        use std::cell::Cell;
        use std::rc::Rc;

        if std::env::var_os("NT_NO_GPU").is_some_and(|v| v == "1") {
            eprintln!("skipped: NT_NO_GPU=1, this machine has no GPU adapter");
            return Vec::new();
        }
        let mut cx = gpui::HeadlessAppContext::with_platform(
            std::sync::Arc::new(NotoSansLines),
            std::sync::Arc::new(()),
            gpui::platform::current_headless_renderer,
        );
        let applied = cx.update(|cx| {
            gpui_component::init(cx);
            crate::apply(r, cx)
        });
        assert_eq!(applied, Ok(()), "the theme maps");
        let control = Rc::new(Cell::new(Bounds::default()));
        let at = control.clone();
        let build: Build = Box::new(move |window, cx| {
            let at = at.clone();
            div()
                .flex()
                .flex_col()
                .on_prepaint(move |bounds, _, _| at.set(bounds))
                .child(content(window, cx))
                .into_any_element()
        });
        // As high as a tab 34 high 40 below the window's top.
        let handle = cx
            .open_window(gpui::size(px(200.), px(80.)), move |_, cx| {
                cx.new(|_| Harness { build })
            })
            .expect("a headless window");
        let colour = gpui::Rgba::from(colour);
        let colour = [colour.r, colour.g, colour.b].map(|c| (c * 255.0).round() as u8);
        let at_scale = |scale: f32| {
            cx.simulate_window_scale_factor_change(handle.into(), scale);
            cx.run_until_parked();
            cx.update_window(handle.into(), |_, window, cx| {
                window.refresh();
                window.draw(cx).clear(cx);
            })
            .expect("a drawn frame");
            let image = cx
                .capture_screenshot(handle.into())
                .expect("the headless renderer needs a GPU adapter; NT_NO_GPU=1 skips this test");
            let at = control.get();
            let rows = image
                .enumerate_pixels()
                .filter(|(_, _, pixel)| pixel.0[..3] == colour)
                .map(|(_, y, _)| y as f32 - f32::from(at.top()) * scale);
            (f32::from(at.size.height), rows.collect())
        };
        scales.iter().copied().map(at_scale).collect()
    }

    /// The rows of the glyph `build` draws alone in its box, its text in the
    /// style `text` gives, at the fonts kde-more.md K188 was checked at.
    fn rows(
        base: &mut TestAppContext,
        text: fn(&ResolvedTheme) -> TextStyle,
        build: Content,
    ) -> Vec<Row> {
        let mut rows = Vec::new();
        for points in [7.0, 8.0, 9.0, 10.0, 10.5, 11.0, 12.0, 13.5, 14.0] {
            let r = breeze_at(points);
            let text = text(&r);
            let offset = text.centre_baseline.expect("the theme states the offset");
            let drawn = drawn(base, &r, crate::to_hsla(text.color), build);
            rows.extend(
                SCALES
                    .into_iter()
                    .zip(drawn)
                    .map(|(scale, (high, drawn))| Row {
                        points,
                        scale,
                        high,
                        drawn,
                        qt: ((high / 2.0 + offset) * scale + 0.5).floor(),
                    }),
            );
        }
        rows
    }

    /// Asserts each glyph of `rows` on Qt's baseline at the whole scales, and
    /// prints those that are not at the others (`--no-capture`).
    fn on_qts(rows: &[Row]) {
        let (off, between): (Vec<_>, Vec<_>) = rows
            .iter()
            .filter(|row| row.drawn != [row.qt])
            .partition(|row| row.scale.fract() == 0.0);
        let told = |rows: &[&Row]| {
            rows.iter()
                .map(|row| {
                    format!(
                        "{} pt at {}, {} high: row {:?}, Qt's {}",
                        row.points, row.scale, row.high, row.drawn, row.qt
                    )
                })
                .collect::<Vec<_>>()
        };
        eprintln!("of {} rows between: {:#?}", rows.len(), told(&between));
        assert!(off.is_empty(), "{:#?}", told(&off));
    }

    #[gpui::test]
    fn the_button_labels_baseline_is_qts(base: &mut TestAppContext) {
        on_qts(&rows(
            base,
            |r| r.button.label(WidgetState::NONE),
            |_, _| Button::new("b").label("L").into_any_element(),
        ));
    }

    /// kde-more.md K180 (measured): the size hint of a push button with one
    /// line and with two, our button's box, its visible frame 1 inside it at
    /// the top and at the bottom (`button.body`'s margin), and the box of
    /// three lines, whose height is the next even number; its width is even
    /// too.
    #[gpui::test]
    fn a_push_buttons_label_stands_in_an_even_box(base: &mut TestAppContext) {
        for (points, one, two, box_of_three) in [
            (9.0, 34.0, 50.0, 52.0),
            (10.0, 34.0, 52.0, 54.0),
            (11.0, 38.0, 58.0, 64.0),
            (13.5, 42.0, 66.0, 76.0),
        ] {
            let r = breeze_at(points);
            assert_eq!(r.button.even_label_box, Some(true), "kde-breeze states it");
            let cx = window_with_preset_resolved(
                base,
                &r,
                Box::new(|_, _| {
                    div()
                        .flex()
                        .items_start()
                        .child(Button::new("one").label("abc"))
                        .child(Button::new("two").label("abcd\nb"))
                        .child(Button::new("three").label("a\nabcde\nc"))
                        .into_any_element()
                }),
            );
            let high = |cx: &mut VisualTestContext, name| bounds(cx, name).size.height;
            assert_eq!(high(cx, "one"), px(one), "one line at {points} pt");
            assert_eq!(high(cx, "two"), px(two), "two lines at {points} pt");
            let boxed = high(cx, "three-label");
            assert_eq!(boxed, px(box_of_three), "three at {points} pt");
            for name in ["one-label", "two-label", "three-label"] {
                let wide = f32::from(bounds(cx, name).size.width);
                assert!(wide > 0.0 && wide % 2.0 == 0.0, "{name}: {wide} wide");
            }
        }
    }

    /// The label's bounds a push button hands its observer are its text's,
    /// centred in the even box up to a device pixel, not the box: as wide as
    /// gpui lays the text out and as high as its lines, once a frame.
    #[gpui::test]
    fn a_push_buttons_label_part_is_its_text(base: &mut TestAppContext) {
        let r = breeze_at(9.0);
        assert_eq!(r.button.even_label_box, Some(true), "kde-breeze states it");
        let seen: Rc<RefCell<Vec<Bounds<Pixels>>>> = Rc::default();
        let kept = seen.clone();
        let cx = window_with_preset_resolved(
            base,
            &r,
            Box::new(move |_, _| {
                let kept = kept.clone();
                let observer: PartBounds = Rc::new(move |part, bounds, _, _| {
                    if part == Part::Label {
                        kept.borrow_mut().push(bounds);
                    }
                });
                div()
                    .flex()
                    .items_start()
                    .child(Button::new("one").label("a").on_part_bounds(observer))
                    .into_any_element()
            }),
        );
        repaint(cx);
        seen.borrow_mut().clear();
        repaint(cx);
        let boxed = bounds(cx, "one-label");
        let texts = seen.borrow().clone();
        assert_eq!(texts.len(), 1, "one label a frame: {texts:?}");
        let Some(&text) = texts.first() else { return };
        assert_eq!(
            (text.size.height, boxed.size.height),
            (px(17.), px(18.)),
            "a line of 17 at 9 pt in an even box"
        );
        assert!(text.size.width <= boxed.size.width);
        let [x, y] = [text.center(), boxed.center()].map(|at| (f32::from(at.x), f32::from(at.y)));
        assert_eq!(x.1, y.1, "centred in the box");
        // Its pen is Qt's, on no device pixel, where the box is on one.
        assert!((x.0 - y.0).abs() < 1.0, "centred in the box: {x:?}, {y:?}");
    }

    /// The even box is counted from the stated line, not from the line gpui
    /// puts on a device pixel: at scales 1.1 and 1.2 the line of 18 at 10 pt
    /// snaps to more than 18 logical pixels, and the box stays 18 (K180).
    #[gpui::test]
    fn a_push_buttons_even_box_follows_the_stated_line_at_fractional_scales(
        base: &mut TestAppContext,
    ) {
        let r = breeze_at(10.0);
        let cx = window_with_preset_resolved(
            base,
            &r,
            Box::new(|_, _| {
                div()
                    .flex()
                    .items_start()
                    .child(Button::new("one").label("abc"))
                    .into_any_element()
            }),
        );
        for scale in [1.1, 1.2] {
            cx.simulate_scale_factor_change(scale);
            redraw(cx);
            let high = f32::from(bounds(cx, "one-label").size.height);
            assert!(
                (high - 18.0).abs() < 0.5,
                "at {scale}: the box {high} high, not 18"
            );
        }
    }

    /// `line_gap`: lines of a label of ours follow each other at the line
    /// and the gap, 3 or -1, the label as high as the lines and the gaps
    /// between them; a push button's box is the next even number, and the
    /// toolbar's button, of one line only, has none.
    #[gpui::test]
    fn a_labels_lines_are_a_gap_apart(base: &mut TestAppContext) {
        for (units, gap) in [(250, 3.0), (0, 0.0), (-100, -1.0)] {
            let r = breeze_spaced(9.0, units);
            let label = r.checkbox.label(WidgetState::NONE);
            assert_eq!((label.line_height, label.line_gap), (17.0, Some(gap)));
            let cx = window_with_preset_resolved(
                base,
                &r,
                Box::new(|_, _| {
                    div()
                        .flex()
                        .flex_col()
                        .items_start()
                        .child(Checkbox::new("c").label("a\nb\nc"))
                        .child(Switch::new("s").label("a\nb"))
                        .child(Button::new("b").label("a\nb\nc"))
                        .into_any_element()
                }),
            );
            for (name, high) in [
                ("native-checkbox-label", 51.0 + 2.0 * gap),
                ("native-switch-label", 34.0 + gap),
                ("b-label", if gap > 0.0 { 58.0 } else { 52.0 + 2.0 * gap }),
            ] {
                let drawn = bounds(cx, name).size.height;
                assert_eq!(drawn, px(high), "{name} with a gap of {gap}");
            }
        }
    }

    /// The first line of a label stands where it does alone, at any gap, and
    /// every next one the line and the gap below it, to the device pixel at
    /// the whole scales.
    #[gpui::test]
    fn a_gap_leaves_the_first_line_where_it_is(base: &mut TestAppContext) {
        fn sample(gap: f32, text: &'static str, cx: &App) -> AnyElement {
            let r = cx.native_theme().and_then(|t| t.resolved(cx));
            let label = r.map(|r| r.checkbox.label(WidgetState::NONE));
            let label = label.expect("the theme is installed");
            let font = LabelFont::of(&label, 1.0, "checkbox.label").expect("the font maps");
            div()
                .flex()
                .flex_col()
                .text_color(crate::to_hsla(label.color))
                .child(font.text().child(super::super::paragraph::paragraph(
                    text.into(),
                    Some(px(gap)),
                )))
                .into_any_element()
        }
        let samples: [(f32, f32, Content); 6] = [
            (3.0, 2.0, |_, cx| sample(3.0, "L\nL", cx)),
            (3.0, 3.0, |_, cx| sample(3.0, "L\nL\nL", cx)),
            (2.0, 3.0, |_, cx| sample(2.0, "L\nL\nL", cx)),
            (-1.0, 2.0, |_, cx| sample(-1.0, "L\nL", cx)),
            (-1.0, 3.0, |_, cx| sample(-1.0, "L\nL\nL", cx)),
            (3.0, 1.0, |_, cx| sample(3.0, "L", cx)),
        ];
        for points in [8.0, 9.0] {
            let r = breeze_at(points);
            let label = r.checkbox.label(WidgetState::NONE);
            let colour = crate::to_hsla(label.color);
            let alone = drawn(base, &r, colour, |_, cx| {
                let r = cx.native_theme().and_then(|t| t.resolved(cx));
                let label = r.map(|r| r.checkbox.label(WidgetState::NONE));
                let label = label.expect("the theme is installed");
                let font = LabelFont::of(&label, 1.0, "checkbox.label").expect("the font maps");
                let text = font.text().text_color(crate::to_hsla(label.color));
                text.child("L").into_any_element()
            });
            for (gap, lines, build) in samples {
                let got = drawn(base, &r, colour, build);
                for ((scale, (_, first)), (high, rows)) in SCALES.into_iter().zip(&alone).zip(got) {
                    let want = lines * label.line_height + (lines - 1.0) * gap;
                    if scale.fract() != 0.0 {
                        continue;
                    }
                    assert_eq!(high, want, "{lines} lines, a gap of {gap}");
                    let pitch = (label.line_height + gap) * scale;
                    let want: Vec<f32> = (0..lines as usize)
                        .flat_map(|line| first.iter().map(move |at| at + pitch * line as f32))
                        .collect();
                    assert_eq!(rows, want, "{points} pt, {lines} lines, {gap}, at {scale}");
                }
            }
        }
    }

    #[gpui::test]
    fn the_toolbar_buttons_labels_baseline_is_qts(base: &mut TestAppContext) {
        on_qts(&rows(
            base,
            |r| r.toolbar.button_label(WidgetState::NONE),
            |_, _| Button::new("b").toolbar().label("L").into_any_element(),
        ));
    }

    #[gpui::test]
    fn the_segments_labels_baseline_is_qts(base: &mut TestAppContext) {
        on_qts(&rows(
            base,
            |r| r.segmented_control.label(WidgetState::NONE),
            |_, _| {
                SegmentedControl::new("s")
                    .segments(["L"])
                    .into_any_element()
            },
        ));
    }

    /// A tab's label stands on Qt's baseline (K188), also where the spare
    /// height round its line is an odd number of device pixels (9 pt at
    /// scale 1: a line of 17 in a tab of 30).
    #[gpui::test]
    fn the_tabs_labels_baseline_is_qts(base: &mut TestAppContext) {
        on_qts(&rows(
            base,
            |r| r.tab.label(WidgetState::NONE),
            |_, _| TabBar::new("t").child(Tab::new("L")).into_any_element(),
        ));
    }

    /// K259's baseline rows, measured (kde-measure/tab-label-rows,
    /// `out_light_x{1,1.25,1.5,2}.txt`, the same for each of the three
    /// tabs): at 7, 8, 9, 10, 10.5, 11, 12, 13.5 and 14 pt, at scales 1,
    /// 1.25, 1.5 and 2 ([`SCALES`]), the device row of the label's baseline
    /// with the tab's top at y 0, 37, 38, 39 and 40 of the window.
    const K259: [(f32, [[f32; 5]; 4]); 9] = [
        (
            7.0,
            [
                [18., 55., 56., 57., 58.],
                [23., 69., 71., 72., 73.],
                [28., 83., 85., 86., 88.],
                [37., 111., 113., 115., 117.],
            ],
        ),
        (
            8.0,
            [
                [19., 56., 57., 58., 59.],
                [24., 70., 72., 73., 74.],
                [29., 84., 86., 87., 89.],
                [39., 113., 115., 117., 119.],
            ],
        ),
        (
            9.0,
            [
                [20., 57., 58., 59., 60.],
                [25., 71., 72., 73., 75.],
                [29., 85., 86., 88., 89.],
                [39., 113., 115., 117., 119.],
            ],
        ),
        (
            10.0,
            [
                [20., 57., 58., 59., 60.],
                [25., 71., 73., 74., 75.],
                [30., 86., 87., 89., 90.],
                [40., 114., 116., 118., 120.],
            ],
        ),
        (
            10.5,
            [
                [20., 57., 58., 59., 60.],
                [26., 72., 73., 74., 76.],
                [31., 86., 88., 89., 91.],
                [41., 115., 117., 119., 121.],
            ],
        ),
        (
            11.0,
            [
                [21., 58., 59., 60., 61.],
                [26., 72., 74., 75., 76.],
                [31., 87., 88., 90., 91.],
                [42., 116., 118., 120., 122.],
            ],
        ),
        (
            12.0,
            [
                [21., 58., 59., 60., 61.],
                [27., 73., 74., 75., 77.],
                [32., 87., 89., 90., 92.],
                [42., 116., 118., 120., 122.],
            ],
        ),
        (
            13.5,
            [
                [23., 60., 61., 62., 63.],
                [29., 75., 76., 77., 79.],
                [34., 90., 91., 93., 94.],
                [46., 120., 122., 124., 126.],
            ],
        ),
        (
            14.0,
            [
                [24., 61., 62., 63., 64.],
                [30., 77., 78., 79., 80.],
                [37., 92., 94., 95., 97.],
                [49., 123., 125., 127., 129.],
            ],
        ),
    ];

    /// A tab bar of one tab whose top is `TOP` below the window's, selected;
    /// where `RESTING`, of two, the second selected, so the first rests.
    fn tab_at<const TOP: u8, const RESTING: bool>(_: &mut Window, _: &mut App) -> AnyElement {
        let bar = TabBar::new("t").child(Tab::new("L"));
        let bar = if RESTING {
            bar.child(Tab::new("L")).selected_index(1)
        } else {
            bar
        };
        div()
            .flex()
            .flex_col()
            .pt(px(f32::from(TOP)))
            .child(bar)
            .into_any_element()
    }

    /// K259's baseline below the tab's top in logical pixels, (H + A - Ds) /
    /// 2, at the points of [`K259`] (kde-measure/tab-label-rows, `table.txt`,
    /// Qt's own metrics).
    const K259_BELOW: [f32; 9] = [
        18.492_188, 19.265_625, 19.648_438, 20.046_875, 20.429_688, 20.820_312, 21.203_125,
        22.984_375, 24.367_188,
    ];

    /// K259: a kde-breeze tab's label stands on the device row Qt puts it on,
    /// floor(D x (y + (H + A - Ds) / 2) + 1/2), y the tab's top in the window.
    /// At 7 to 14 pt, scales 1, 1.25, 1.5 and 2 and the tab's top asked at y
    /// 0, 37, 38, 39 and 40: the measured row where gpui lays the tab's top
    /// there, D x y a whole device pixel, else the row of the rule at the top
    /// gpui lays, D x y on the nearest device pixel, halves toward zero (see
    /// `a_box_at_fractional_places_has_its_edges_on_device_pixels`); the rule
    /// itself is checked to give each measured row at the top asked. The
    /// selected tab and a resting one alike, as every tab keeps the room of
    /// the selected one's line (`TabWidget`).
    #[gpui::test]
    fn a_tabs_label_stands_on_k259s_row(base: &mut TestAppContext) {
        let selected: [(f32, Content); 5] = [
            (0.0, tab_at::<0, false>),
            (37.0, tab_at::<37, false>),
            (38.0, tab_at::<38, false>),
            (39.0, tab_at::<39, false>),
            (40.0, tab_at::<40, false>),
        ];
        let resting: [(f32, Content); 5] = [
            (0.0, tab_at::<0, true>),
            (37.0, tab_at::<37, true>),
            (38.0, tab_at::<38, true>),
            (39.0, tab_at::<39, true>),
            (40.0, tab_at::<40, true>),
        ];
        let rule = |top: f32, below: f32, scale: f32| (top + below * scale + 0.5).floor();
        let mut off = Vec::new();
        for ((points, rows), below) in K259.into_iter().zip(K259_BELOW) {
            let r = breeze_at(points);
            let colour = crate::to_hsla(r.tab.label(WidgetState::NONE).color);
            for (two, tops) in [(false, selected), (true, resting)] {
                for (at, (top, content)) in tops.into_iter().enumerate() {
                    let drawn = drawn(base, &r, colour, content);
                    for ((scale, (_, drawn)), rows) in SCALES.into_iter().zip(drawn).zip(rows) {
                        let measured = rows.get(at).copied();
                        let asked = top * scale;
                        assert_eq!(
                            Some(rule(asked, below, scale)),
                            measured,
                            "the rule at {points} pt, {scale}, top {top}"
                        );
                        let laid = (asked - 0.5).ceil();
                        let row = if laid == asked {
                            measured
                        } else {
                            Some(rule(laid, below, scale))
                        };
                        // Two tabs draw a glyph each, on one row.
                        let on_row = |row: f32| {
                            !drawn.is_empty()
                                && drawn.iter().all(|d| *d == row)
                                && (two || drawn.len() == 1)
                        };
                        if row.is_none_or(|row| !on_row(row)) {
                            off.push(format!(
                                "{points} pt at {scale}, the tab's top {top}, two tabs {two}: \
                             row {drawn:?}, {row:?} (measured {measured:?})"
                            ));
                        }
                    }
                }
            }
        }
        assert!(off.is_empty(), "{off:#?}");
    }

    /// A drop-down's label stands on Qt's baseline (K188), also where the
    /// spare height round its line is an odd number of device pixels.
    #[gpui::test]
    fn the_drop_downs_labels_baseline_is_qts(base: &mut TestAppContext) {
        on_qts(&rows(
            base,
            |r| r.combo_box.label(WidgetState::NONE),
            |window, cx| {
                let state = window.use_keyed_state("state", cx, |window, cx| {
                    DropDownState::new(
                        gpui_component::searchable_list::SearchableVec::new(vec!["L"]),
                        vec![gpui_component::IndexPath::default()],
                        window,
                        cx,
                    )
                });
                DropDown::new(&state).into_any_element()
            },
        ));
    }

    /// kde-more.md K182 (measured): a tab is `max(font height + 8, 30)`
    /// high, 30 up to 12 pt, 32 at 13.5 and 34 at 14, the selected one,
    /// which alone has an outline, as the others; the label's line stands
    /// in its middle.
    #[gpui::test]
    fn a_tab_is_as_high_as_breezes(base: &mut TestAppContext) {
        for (points, high) in [
            (9.0, 30.0),
            (10.0, 30.0),
            (12.0, 30.0),
            (13.5, 32.0),
            (14.0, 34.0),
        ] {
            let cx = window_with_preset_resolved(
                base,
                &breeze_at(points),
                Box::new(|_, _| {
                    TabBar::new("tabs")
                        .children(
                            ["tab-a", "tab-b"]
                                .map(|name| Tab::new("L").debug_selector(move || name.into())),
                        )
                        .selected_index(0)
                        .into_any_element()
                }),
            );
            for (name, label) in [("tab-a", "tab-a-label"), ("tab-b", "tab-b-label")] {
                let (tab, label) = (bounds(cx, name), bounds(cx, label));
                assert_eq!(tab.size.height, px(high), "{name} at {points} pt");
                let off = f32::from(centre(label).y) - f32::from(centre(tab).y);
                assert!(
                    off.abs() <= 0.5,
                    "{name} at {points} pt: the label {off} off"
                );
            }
        }
    }

    /// What the field tests fill a field with.
    #[derive(Clone, Copy)]
    enum Shown {
        Text,
        Placeholder,
    }

    /// A single-line field's baselines beside Qt's (kde-more.md K240): the
    /// text stands in a box `input.text_box_height` high whose top is on a
    /// whole logical pixel, its baseline `centre_baseline` below that box's
    /// middle, then scaled and rounded; asserted at every scale, and below 1
    /// at 0.75 and 0.5, where K240 holds too (K403: 360 of 360 with the
    /// pointer away; the ruling on scales below 1, part 2).
    fn fields_on_qts(base: &mut TestAppContext, shown: Shown, build: Content) {
        let mut off = Vec::new();
        let mut read = 0;
        for points in [7.0, 8.0, 9.0, 10.0, 10.5, 11.0, 12.0, 13.5, 14.0] {
            let r = breeze_at(points);
            let text = match shown {
                Shown::Text => r.input.text(WidgetState::NONE),
                Shown::Placeholder => r.input.placeholder(WidgetState::NONE),
            };
            let offset = text.centre_baseline.expect("the theme states the offset");
            let text_box = r.input.text_box_height.expect("the theme states the box");
            let scales = [SCALES.as_slice(), &[0.75, 0.5]].concat();
            let drawn = drawn_at(base, &r, crate::to_hsla(text.color), build, &scales);
            for (scale, (high, mut drawn)) in scales.into_iter().zip(drawn) {
                drawn.dedup();
                read += 1;
                let high = high.round();
                let top = ((high - text_box) / 2.0).ceil();
                let qt = ((top + text_box / 2.0 + offset) * scale + 0.5).floor();
                if drawn != [qt] {
                    off.push(format!(
                        "{points} pt at {scale}, {high} high: row {drawn:?}, Qt's {qt}"
                    ));
                }
            }
        }
        assert!(off.is_empty(), "of {read}: {off:#?}");
    }

    /// An `Input` over `state` with the theme's refinement, `more` logical
    /// pixels higher than it states.
    fn input_higher(
        state: &Entity<gpui_component::input::InputState>,
        more: f32,
        cx: &App,
    ) -> gpui_component::input::Input {
        let ThemeSource::Next(r) = ThemeSource::of(cx).expect("a theme is installed");
        let style = crate::geometry::input(r).expect("the field maps");
        // As high as Breeze's: the text's line, the padding and the two
        // lines, the least height a floor (K174).
        let part = r.input.field(WidgetState::NONE);
        let line = crate::stated_line(&r.input.text(WidgetState::NONE)).expect("a stated line");
        let band = crate::stroke_width_of(&part).expect("a stated frame line");
        let least = part.min_size[1].expect("a stated least height");
        let high = (line + part.padding.top + part.padding.bottom + band + band).max(least);
        let mut input = gpui_component::input::Input::new(state);
        gpui::Refineable::refine(input.style(), &style);
        input.h(px(high + more))
    }

    /// A [`TextField`] 100 wide, `MORE` logical pixels higher than stated,
    /// holding "L" or, where `!TEXT`, its placeholder "L".
    fn field<const MORE: u8, const TEXT: bool>(window: &mut Window, cx: &mut App) -> AnyElement {
        let state = window.use_keyed_state("state", cx, |window, cx| {
            let state = gpui_component::input::InputState::new(window, cx);
            if TEXT {
                state.default_value("L")
            } else {
                state.placeholder("L")
            }
        });
        let input = input_higher(&state, f32::from(MORE), cx);
        div()
            .w(px(100.))
            .child(TextField::input(&state, input))
            .into_any_element()
    }

    #[gpui::test]
    fn a_fields_texts_baseline_is_qts(base: &mut TestAppContext) {
        fields_on_qts(base, Shown::Text, field::<0, true>);
        fields_on_qts(base, Shown::Text, field::<1, true>);
    }

    #[gpui::test]
    fn a_fields_placeholders_baseline_is_qts(base: &mut TestAppContext) {
        fields_on_qts(base, Shown::Placeholder, field::<0, false>);
        fields_on_qts(base, Shown::Placeholder, field::<1, false>);
    }

    /// Every single-line field is as high as Breeze's: the text's line and
    /// the padding and lines, 28 the least (kde-more.md K174, measured with
    /// Noto Sans; K253's corrected rule, max(font height, 14) + 14: 28 at
    /// 7 pt, the font height 13, and 29 at 8 pt, 15). A combo box is
    /// max(text line + 2, 20) + 12 high (K254: 32, 32, 32, 32, 34, 35, 36,
    /// 39, 40 at 7, 8, 9, 10, 10.5, 11, 12, 13.5 and 14 pt): an editable
    /// one's frame the whole widget, a plain one's 2 less, at least 30
    /// (kde.md U80), 1 inside the widget (`combo_box.field`'s margin, K250),
    /// so a plain one's box is the widget too, the drop-down's and kit's
    /// select's through `geometry::select`. At a fractional scale gpui
    /// puts the height on a whole device pixel.
    #[gpui::test]
    fn the_fields_are_as_high_as_breezes(base: &mut TestAppContext) {
        fn height(h: f32) -> (f32, [(&'static str, Content); 4]) {
            (
                h,
                [
                    ("text", |window, cx| {
                        let state = window.use_keyed_state("state", cx, |window, cx| {
                            gpui_component::input::InputState::new(window, cx).default_value("L")
                        });
                        let ThemeSource::Next(r) = ThemeSource::of(cx).expect("a theme");
                        let style = crate::geometry::input(r).expect("the field maps");
                        let mut input = gpui_component::input::Input::new(&state);
                        gpui::Refineable::refine(input.style(), &style);
                        TextField::input(&state, input).into_any_element()
                    }),
                    ("number", |window, cx| {
                        let state = window.use_keyed_state("state", cx, |window, cx| {
                            gpui_component::input::InputState::new(window, cx).default_value("5")
                        });
                        TextField::number(&state).into_any_element()
                    }),
                    ("time", |window, cx| {
                        let state =
                            window.use_keyed_state("state", cx, gpui_base::TimeFieldState::new);
                        TextField::time(&state).into_any_element()
                    }),
                    ("kit's alone", |window, cx| {
                        let state = window.use_keyed_state("state", cx, |window, cx| {
                            gpui_component::input::InputState::new(window, cx).default_value("L")
                        });
                        let ThemeSource::Next(r) = ThemeSource::of(cx).expect("a theme");
                        let style = crate::geometry::input(r).expect("the field maps");
                        let mut input = gpui_component::input::Input::new(&state);
                        gpui::Refineable::refine(input.style(), &style);
                        input.into_any_element()
                    }),
                ],
            )
        }
        let mut off = Vec::new();
        for (points, (high, fields)) in [
            (7.0, height(28.0)),
            (8.0, height(29.0)),
            (9.0, height(31.0)),
            (10.0, height(32.0)),
            (10.5, height(33.0)),
            (11.0, height(34.0)),
            (12.0, height(36.0)),
            (13.5, height(38.0)),
            (14.0, height(40.0)),
        ] {
            let r = breeze_at(points);
            let colour = crate::to_hsla(r.input.text(WidgetState::NONE).color);
            for (name, field) in fields {
                for (scale, (drawn, _)) in SCALES.into_iter().zip(drawn(base, &r, colour, field)) {
                    if (drawn - high).abs() * scale > 0.51 {
                        off.push(format!(
                            "{name}, {points} pt at {scale}: {drawn}, Breeze's {high}"
                        ));
                    }
                }
            }
        }
        for (points, widget) in [
            (7.0, 32.0),
            (8.0, 32.0),
            (9.0, 32.0),
            (10.0, 32.0),
            (10.5, 34.0),
            (11.0, 35.0),
            (12.0, 36.0),
            (13.5, 39.0),
            (14.0, 40.0),
        ] {
            let r = breeze_at(points);
            let editable: Content = |window, cx| {
                let state = window.use_keyed_state("state", cx, |window, cx| {
                    DropDownState::new(
                        gpui_component::searchable_list::SearchableVec::new(vec!["L"]),
                        vec![gpui_component::IndexPath::default()],
                        window,
                        cx,
                    )
                });
                let input = window.use_keyed_state("input", cx, |window, cx| {
                    gpui_component::input::InputState::new(window, cx).default_value("L")
                });
                EditableDropDown::new(&state, &input).into_any_element()
            };
            let colour = crate::to_hsla(r.input.text(WidgetState::NONE).color);
            for (scale, (drawn, _)) in SCALES.into_iter().zip(drawn(base, &r, colour, editable)) {
                if (drawn - widget).abs() * scale > 0.51 {
                    off.push(format!(
                        "editable, {points} pt at {scale}: {drawn}, Breeze's {widget}"
                    ));
                }
            }
            // The box: the frame and `combo_box.field(NONE).margin` round
            // it, the drop-down's own and kit's select's through
            // `geometry::select`. gpui lays each side of a style's margin, and
            // the least height, on a device pixel before layout, halves toward
            // zero (gpui 0.3.0 `taffy.rs`, `to_taffy`, util.rs
            // `round_to_device_pixel`), which at 1.25 and 1.5 leaves kit's
            // select up to one and a half device pixels from Breeze's
            // fractional height (limits.md, the combo box's margin); at 1 and
            // 2 every side is whole.
            let room = |name: &str, scale: f32| {
                if name == "drop-down" || scale.fract() == 0.0 {
                    0.51
                } else {
                    1.51
                }
            };
            let colour = crate::to_hsla(r.combo_box.label(WidgetState::NONE).color);
            let combos: [(&str, Content); 2] = [
                ("drop-down", |window, cx| {
                    let state = window.use_keyed_state("state", cx, |window, cx| {
                        DropDownState::new(
                            gpui_component::searchable_list::SearchableVec::new(vec!["L"]),
                            vec![gpui_component::IndexPath::default()],
                            window,
                            cx,
                        )
                    });
                    DropDown::new(&state).into_any_element()
                }),
                ("kit's select", |window, cx| {
                    let state = window.use_keyed_state("state", cx, |window, cx| {
                        gpui_component::select::SelectState::new(
                            gpui_component::searchable_list::SearchableVec::new(vec!["L"]),
                            Some(gpui_component::IndexPath::default()),
                            window,
                            cx,
                        )
                    });
                    let ThemeSource::Next(r) = ThemeSource::of(cx).expect("a theme");
                    let style = crate::geometry::select(r).expect("the combo box maps");
                    let mut select = gpui_component::select::Select::new(&state);
                    gpui::Refineable::refine(select.style(), &style);
                    select.into_any_element()
                }),
            ];
            for (name, field) in combos {
                for (scale, (drawn, _)) in SCALES.into_iter().zip(drawn(base, &r, colour, field)) {
                    if (drawn - widget).abs() * scale > room(name, scale) {
                        off.push(format!(
                            "{name}, {points} pt at {scale}: {drawn}, Breeze's {widget}"
                        ));
                    }
                }
            }
        }
        assert!(off.is_empty(), "{off:#?}");
    }

    /// A field between device pixels: centred in a row that leaves it an odd
    /// spare height.
    #[gpui::test]
    fn a_field_centred_in_a_row_keeps_its_texts_baseline(base: &mut TestAppContext) {
        fn centred<const MORE: u8>(window: &mut Window, cx: &mut App) -> AnyElement {
            div()
                .relative()
                .top(gpui::relative(0.5))
                .child(field::<MORE, true>(window, cx))
                .into_any_element()
        }
        fields_on_qts(base, Shown::Text, centred::<0>);
        fields_on_qts(base, Shown::Text, centred::<1>);
    }

    #[gpui::test]
    fn a_number_fields_texts_baseline_is_qts(base: &mut TestAppContext) {
        fields_on_qts(base, Shown::Text, |window, cx| {
            let state = window.use_keyed_state("state", cx, |window, cx| {
                gpui_component::input::InputState::new(window, cx).default_value("5")
            });
            div()
                .w(px(100.))
                .child(TextField::number(&state))
                .into_any_element()
        });
    }

    #[gpui::test]
    fn a_time_fields_texts_baseline_is_qts(base: &mut TestAppContext) {
        fields_on_qts(base, Shown::Text, |window, cx| {
            let state = window.use_keyed_state("state", cx, gpui_base::TimeFieldState::new);
            div()
                .w(px(100.))
                .child(TextField::time(&state))
                .into_any_element()
        });
    }

    #[gpui::test]
    fn an_editable_drop_downs_texts_baseline_is_qts(base: &mut TestAppContext) {
        fields_on_qts(base, Shown::Text, |window, cx| {
            let state = window.use_keyed_state("state", cx, |window, cx| {
                DropDownState::new(
                    gpui_component::searchable_list::SearchableVec::new(vec!["L"]),
                    vec![gpui_component::IndexPath::default()],
                    window,
                    cx,
                )
            });
            let input = window.use_keyed_state("input", cx, |window, cx| {
                gpui_component::input::InputState::new(window, cx).default_value("L")
            });
            EditableDropDown::new(&state, &input).into_any_element()
        });
    }

    /// A text area's line stands at the text line of its style (K173), the
    /// baseline by K188 in that line: no theme states it a text box (K240 is
    /// a single-line field's).
    #[gpui::test]
    fn a_text_areas_first_baseline_is_its_lines(base: &mut TestAppContext) {
        let mut off = Vec::new();
        for points in [7.0, 8.0, 9.0, 10.0, 10.5, 11.0, 12.0, 13.5, 14.0] {
            let r = breeze_at(points);
            let (text, part) = (
                r.text_area.text(WidgetState::NONE),
                r.text_area.field(WidgetState::NONE),
            );
            assert_eq!(r.text_area.text_box_height, None, "precondition");
            let offset = text.centre_baseline.expect("the theme states the offset");
            let line = crate::stated_line(&text).expect("the theme states the line");
            let drawn = drawn(base, &r, crate::to_hsla(text.color), |window, cx| {
                let state = window.use_keyed_state("state", cx, |window, cx| {
                    gpui_component::input::TextareaState::new(window, cx).default_value("L")
                });
                let ThemeSource::Next(r) = ThemeSource::of(cx).expect("a theme is installed");
                let style = crate::geometry::text_area_xsmall(r).expect("the field maps");
                let mut area = gpui_component::input::Textarea::new(&state);
                gpui::Refineable::refine(area.style(), &style);
                div()
                    .w(px(100.))
                    .child(TextField::area(&state, area))
                    .into_any_element()
            });
            let band = crate::stroke_width_of(&part).expect("the theme states the line");
            let top = part.padding.top + band;
            for (scale, (_, drawn)) in SCALES.into_iter().zip(drawn) {
                let qt = ((top + line / 2.0 + offset) * scale + 0.5).floor();
                if scale.fract() == 0.0 && drawn != [qt] {
                    off.push(format!(
                        "{points} pt at {scale}: {drawn:?}, the rule's {qt}"
                    ));
                }
            }
        }
        assert!(off.is_empty(), "{off:#?}");
    }

    /// K325: a kde-breeze tab's label starts where Qt starts the pen of a
    /// text it centres across the tab, the core's `qt_centred_pen_x` on the
    /// label's advance as Qt lays it (`bounding::advance`) in the tab's outer
    /// bounds, at each of [`SCALES`], for K325's texts "H", "Ok", "Apply" and
    /// "First" in 10 pt Noto Sans, within a quarter device pixel on both
    /// engines: the first glyph's subpixel variant (the quarter step within
    /// its pixel) is the step both engines quantise that pen to (the pixel at
    /// or below it, the nearest of four steps within it, ties toward the
    /// pixel, the last carried into the next: gpui 0.3.0 `Window::paint_glyph`,
    /// `round_half_toward_zero`; gpui-fast 0.1.24 fast/glyphs.rs,
    /// `quantize_axis`), and on GPUI Fast, whose scene the test reads, the
    /// glyph's pixel is that pixel. The old label started at its box's left
    /// edge, on a whole device pixel, variant 0: at least one case is checked
    /// to lie elsewhere. Skipped without the system's static Noto Sans
    /// Regular, its reason printed after "Noto Sans figures skipped:".
    #[cfg(all(
        feature = "system-fonts",
        any(target_os = "linux", target_os = "freebsd")
    ))]
    #[gpui::test]
    fn a_tabs_label_starts_at_qts_centred_pen(base: &mut TestAppContext) {
        use crate::widgets::bounding::tests::noto_sans;
        if let Err(reason) = noto_sans() {
            println!("Noto Sans figures skipped: {reason}");
            return;
        }
        let r = breeze_at(10.0);
        let text = r.tab.label(WidgetState::NONE);
        let mut apart = 0;
        for label in ["H", "Ok", "Apply", "First"] {
            let Some(advance) = crate::widgets::bounding::advance(
                (&text.family, text.weight, text.style),
                text.size_px,
                label,
            ) else {
                panic!("Noto Sans gives {label:?} no advance");
            };
            let mut app = TestAppContext::build_with_text_system(
                base.dispatcher.clone(),
                None,
                std::sync::Arc::new(NotoSansLines),
            );
            let shown = gpui::SharedString::from(label);
            VARIANTS.with(|told| told.borrow_mut().clear());
            let cx = window_with_preset_resolved(
                &mut app,
                &r,
                Box::new(move |_, _| {
                    TabBar::new("t")
                        .child(Tab::new(shown.clone()).debug_selector(|| "tab".into()))
                        .into_any_element()
                }),
            );
            let first_glyph = label.chars().next().map(|c| GlyphId(u32::from(c)));
            for scale in SCALES {
                cx.simulate_scale_factor_change(scale);
                redraw(cx);
                let tab = bounds(cx, "tab");
                let pen = native_theme::fonts::qt_centred_pen_x(
                    f32::from(tab.left()),
                    f32::from(tab.size.width),
                    advance,
                ) * scale;
                if starts_at(cx, tab, first_glyph, pen, scale, label) != 0 {
                    apart += 1;
                }
            }
        }
        assert!(
            apart > 0,
            "no case tells Qt's pen from the label box's left edge"
        );
    }

    /// Asserts that the label of `control`, its first glyph `first_glyph`,
    /// starts at `pen`, in device pixels from the window's left edge at
    /// `scale`, as both engines quantise it
    /// ([`a_tabs_label_starts_at_qts_centred_pen`]), and gives the quarter
    /// step; `what` names the case.
    #[cfg(all(
        feature = "system-fonts",
        any(target_os = "linux", target_os = "freebsd")
    ))]
    fn starts_at(
        cx: &mut gpui::VisualTestContext,
        control: Bounds<Pixels>,
        first_glyph: Option<GlyphId>,
        pen: f32,
        scale: f32,
        what: &str,
    ) -> u8 {
        let whole = pen.floor();
        let steps = ((pen - whole) * 4.0 - 0.5).ceil();
        let variant = if steps >= 4.0 {
            0
        } else {
            #[allow(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "a step of 0 to 3"
            )]
            {
                steps as u8
            }
        };
        // Each glyph is asked once per scale and variant (both engines cache
        // its raster), the window's first frame at 2 included: every variant
        // the label's first glyph took at this scale.
        let mut variants: Vec<u8> = VARIANTS.with(|told| {
            told.borrow()
                .iter()
                .filter(|(glyph, at, _)| Some(*glyph) == first_glyph && *at == scale)
                .map(|(_, _, variant)| *variant)
                .collect()
        });
        variants.dedup();
        assert_eq!(
            variants,
            [variant],
            "{what:?} at {scale}: Qt's pen at {pen} device px, its quarter step"
        );
        #[cfg(feature = "gpui-fast")]
        {
            let expected = if steps >= 4.0 { whole + 1.0 } else { whole };
            let [left, right] = [control.left(), control.right()].map(|v| f32::from(v) * scale);
            let first = cx
                .update(|window, _| scene_read::scene_glyphs(window))
                .into_iter()
                .map(|(glyph, _)| glyph.origin.x.0)
                .filter(|x| (left..right).contains(x))
                .reduce(f32::min);
            assert_eq!(
                first,
                Some(expected),
                "{what:?} at {scale}: Qt's pen at {pen} device px, its pixel"
            );
        }
        #[cfg(not(feature = "gpui-fast"))]
        let _ = (cx, control);
        variant
    }

    /// K325, K350: a kde-breeze push button's label alone, its label beside
    /// an icon and a toolbar button's beside one start where KDE's Qt starts
    /// them in the button's box, its margin in it, in buttons of K350's
    /// widths 100 and, odd, 81, and the icon lies on the device pixel nearest
    /// its place, for the texts and at the scales of
    /// [`a_tabs_label_starts_at_qts_centred_pen`]; skipped as it. Laid by
    /// gpui alone each label starts on a whole device pixel, its quarter step
    /// 0, and the contents are centred on the device pixel, not on the
    /// logical one: at least one case of each kind is checked to lie
    /// elsewhere.
    #[cfg(all(
        feature = "system-fonts",
        any(target_os = "linux", target_os = "freebsd")
    ))]
    #[gpui::test]
    fn a_buttons_icon_and_label_start_at_qts_places(base: &mut TestAppContext) {
        use crate::widgets::bounding::{self, tests::noto_sans};
        use gpui::prelude::FluentBuilder as _;
        if let Err(reason) = noto_sans() {
            println!("Noto Sans figures skipped: {reason}");
            return;
        }
        let r = breeze_at(10.0);
        for (kind, toolbar, with_icon) in [
            ("a push button's label", false, false),
            ("a push button's icon and label", false, true),
            ("a toolbar button's icon and label", true, true),
        ] {
            let (text, size) = if toolbar {
                (
                    r.toolbar.button_label(WidgetState::NONE),
                    r.toolbar.button_icon(WidgetState::NONE).size,
                )
            } else {
                let query = native_theme::ButtonQuery::default();
                (r.button.label(query), r.button.icon(query).size)
            };
            let face = (&text.family, text.weight, text.style);
            let mut apart = 0;
            for label in ["H", "Ok", "Apply", "First"] {
                let Some(advance) = bounding::advance(face, text.size_px, label) else {
                    panic!("Noto Sans gives {label:?} no advance");
                };
                let first_glyph = label.chars().next().map(|c| GlyphId(u32::from(c)));
                for width in [81.0, 100.0] {
                    let mut app = TestAppContext::build_with_text_system(
                        base.dispatcher.clone(),
                        None,
                        std::sync::Arc::new(NotoSansLines),
                    );
                    let shown = gpui::SharedString::from(label);
                    VARIANTS.with(|told| told.borrow_mut().clear());
                    let cx = window_with_preset_resolved(
                        &mut app,
                        &r,
                        Box::new(move |_, _| {
                            div()
                                .flex()
                                .items_start()
                                .child(
                                    Button::new("b")
                                        .label(shown.clone())
                                        .when(with_icon, |button| {
                                            button.icon(gpui_component::IconName::Check)
                                        })
                                        .when(toolbar, Button::toolbar)
                                        .flex_none()
                                        .w(px(width)),
                                )
                                .into_any_element()
                        }),
                    );
                    for scale in SCALES {
                        cx.simulate_scale_factor_change(scale);
                        redraw(cx);
                        let what = format!("{kind}, {label:?}, {width} wide");
                        let button = bounds(cx, "b");
                        let (left, wide) = (f32::from(button.left()), f32::from(button.size.width));
                        let pen = if with_icon {
                            let Some(natural) =
                                bounding::natural_width(face, text.size_px, label, scale)
                            else {
                                panic!("Noto Sans gives {label:?} no natural width");
                            };
                            #[allow(
                                clippy::cast_possible_truncation,
                                clippy::cast_sign_loss,
                                reason = "a whole number of pixels"
                            )]
                            let natural = natural as u32;
                            let gap = r.button.icon_text_gap;
                            let (icon_x, pen) = if toolbar {
                                native_theme::fonts::qt_tool_button_with_icon_x(
                                    wide, size, gap, natural,
                                )
                            } else {
                                native_theme::fonts::qt_push_button_with_icon_x(
                                    wide, size, gap, natural, advance,
                                )
                            };
                            let drawn = f32::from(bounds(cx, "b-icon").left()) * scale;
                            let qt = ((left + icon_x) * scale + 0.5).floor();
                            assert!(
                                (drawn - qt).abs() < 0.01,
                                "{what} at {scale}: the icon at {drawn} device px, Qt's {qt}"
                            );
                            left + pen
                        } else {
                            native_theme::fonts::qt_centred_pen_x(left, wide, advance)
                        };
                        if starts_at(cx, button, first_glyph, pen * scale, scale, &what) != 0 {
                            apart += 1;
                        }
                    }
                }
            }
            assert!(apart > 0, "{kind}: no case tells Qt's pen from gpui's");
        }
    }

    #[gpui::test]
    fn the_list_rows_baseline_is_qts(base: &mut TestAppContext) {
        on_qts(&rows(
            base,
            |r| r.list.item_label(WidgetState::NONE),
            |_, _| ListRow::new("row").child("L").into_any_element(),
        ));
    }

    #[gpui::test]
    fn the_toggles_labels_baselines_are_qts(base: &mut TestAppContext) {
        on_qts(&rows(
            base,
            |r| r.checkbox.label(WidgetState::NONE),
            |_, _| Checkbox::new("c").label("L").into_any_element(),
        ));
        on_qts(&rows(
            base,
            |r| r.radio.label(WidgetState::NONE),
            |_, _| Radio::new("r").label("L").into_any_element(),
        ));
        on_qts(&rows(
            base,
            |r| r.switch.label(WidgetState::NONE),
            |_, _| Switch::new("s").label("L").into_any_element(),
        ));
    }
}
