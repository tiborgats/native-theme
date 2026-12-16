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
        let mut system = SystemOverrides::default();
        system.ui_font = Some(
            OsFont::new(
                Some(std::sync::Arc::from("Noto Sans")),
                Some(FontSize::Pt(points)),
                None,
                None,
                None,
            )
            .with_line_metrics(FaceLineMetrics::new(
                1000,
                i32::from(ASCENT),
                i32::from(DESCENT),
            )),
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
