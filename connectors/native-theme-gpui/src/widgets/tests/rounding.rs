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

/// The baselines of our widgets' labels beside Qt's (kde-more.md K188): read
/// from the scene on GPUI Fast, and on GPUI, whose scene shows no glyph, from
/// the pixels its headless renderer draws, where the machine has a GPU
/// adapter (`NT_NO_GPU=1` says that it has none).
mod baselines {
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
    struct NotoSansLines;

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
            _: &gpui::RenderGlyphParams,
        ) -> gpui::Result<Bounds<gpui::DevicePixels>> {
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
            let line = gpui::NoopTextSystem.layout_line(text, font_size, runs);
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
    fn breeze_spaced(points: f32, gap: i32) -> ResolvedTheme {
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
            .resolve(&ThemeContext::light())
    }

    /// The scales the trial runs at. K188 was measured at 1 and the rows are
    /// asserted at the whole ones; at the others they are printed.
    const SCALES: [f32; 4] = [1.0, 1.25, 1.5, 2.0];

    type Content = fn(&mut Window, &mut App) -> AnyElement;

    /// How high the box of `content` is under `r` at each of [`SCALES`], in
    /// logical pixels, and the device rows its glyphs are in, from its top.
    #[cfg(feature = "gpui-fast")]
    fn drawn(
        base: &mut TestAppContext,
        r: &ResolvedTheme,
        _: gpui::Hsla,
        content: Content,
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
        SCALES.map(at_scale).to_vec()
    }

    /// The same, the glyphs told by their `colour`, which nothing else in the
    /// box has; empty without a GPU adapter.
    #[cfg(not(feature = "gpui-fast"))]
    fn drawn(
        _: &mut TestAppContext,
        r: &ResolvedTheme,
        colour: gpui::Hsla,
        content: Content,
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
        let handle = cx
            .open_window(gpui::size(px(200.), px(60.)), move |_, cx| {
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
        SCALES.map(at_scale).to_vec()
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
    /// line and with two, whose visible frame, our button, is 1 inside it at
    /// the top and at the bottom, and the box of three lines, whose height is
    /// the next even number; its width is even too.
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
            assert_eq!(high(cx, "one"), px(one - 2.0), "one line at {points} pt");
            assert_eq!(high(cx, "two"), px(two - 2.0), "two lines at {points} pt");
            let boxed = high(cx, "three-label");
            assert_eq!(boxed, px(box_of_three), "three at {points} pt");
            for name in ["one-label", "two-label", "three-label"] {
                let wide = f32::from(bounds(cx, name).size.width);
                assert!(wide > 0.0 && wide % 2.0 == 0.0, "{name}: {wide} wide");
            }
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
