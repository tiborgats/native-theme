use iced_core::Length::Fill;
use iced_widget::Space;
use native_theme::{Preset, ThemeContext};

use super::*;
use crate::widgets::text_field::tests::{El, TestResult, Window, kde};

/// A part `height` high filled with `fill`, opaque.
fn filled(height: impl Into<Length>, fill: Color) -> El<'static> {
    iced_widget::container(Space::new().width(Fill).height(height))
        .style(move |_| iced_widget::container::Style {
            background: Some(fill.into()),
            ..iced_widget::container::Style::default()
        })
        .into()
}

/// The window of `r` with the bars `menu` and `tools` high, over a content
/// that draws nothing, at `scale` under `r`'s raster rule, 200 by 150.
fn laid(
    r: &ResolvedTheme,
    menu: Option<f32>,
    tools: Option<f32>,
    scale: f32,
) -> Result<Window<'static>, Box<dyn std::error::Error>> {
    laid_in(r, menu, tools, scale, None)
}

/// [`laid`], the menu bar, the tool bar and the content filled with the
/// opaque `fills` where given.
fn laid_in(
    r: &ResolvedTheme,
    menu: Option<f32>,
    tools: Option<f32>,
    scale: f32,
    fills: Option<[Color; 3]>,
) -> Result<Window<'static>, Box<dyn std::error::Error>> {
    let part = |height: Length, at: usize| match fills.and_then(|fills| fills.get(at).copied()) {
        Some(fill) => filled(height, fill),
        None => Space::new().width(Fill).height(height).into(),
    };
    let mut main = MainWindow::new(r, part(Fill, 2))?;
    if let Some(height) = menu {
        main = main.menu_bar(part(Length::Fixed(height), 0));
    }
    if let Some(height) = tools {
        main = main.tool_bar(part(Length::Fixed(height), 1));
    }
    let element = crate::window_scale_ruled(Some(scale), r.layout.raster_rule, main);
    Ok(Window::new(element, Size::new(200.0, 150.0))?)
}

fn bytes(color: Color) -> [u8; 3] {
    [color.r, color.g, color.b].map(|c| (c * 255.0).round() as u8)
}

/// kde-breeze's tools area (K950, K951) at scale 1: the line on row F
/// across the width, 30 under a menu bar 30 high, 41 under a tool bar 42
/// high, 71 under both, 0 under neither; the block over the rows above it
/// and none below it (the ground, white, on row F + 1); with neither, no
/// block. At 2 under the menu bar alone, the line on device rows 59 and 60
/// and the block on 61 (rule R, K950); under none, the line on device rows
/// 0 and 1 at 2 and on row 0 alone at 1.25 and 1.5 (K950, K1016). Under no
/// placement nothing is drawn.
#[test]
fn the_tools_area_stands_where_k950_reads_it() -> TestResult {
    let r = kde();
    let look = tools_look(&r)?.ok_or("kde-breeze states a placement")?;
    let fill = bytes(look.fill.ok_or("a fill")?);
    let line = bytes(look.line.ok_or("a line")?.1);
    let ground = [255; 3];
    for (menu, tools, foot) in [
        (Some(30.0), None, 30),
        (None, Some(42.0), 41),
        (Some(30.0), Some(42.0), 71),
        (None, None, 0),
    ] {
        let mut window = laid(&r, menu, tools, 1.0)?;
        let shot = window.shot(1.0);
        for x in [0, 100, 199] {
            let at = |y: u32| window.pixel(&shot, 1.0, x, y);
            assert_eq!(at(foot), Some(line), "{menu:?} {tools:?}: the line, x {x}");
            assert_eq!(
                at(foot + 1),
                Some(ground),
                "{menu:?} {tools:?}: below, x {x}"
            );
            if foot > 0 {
                for y in [0, foot - 1] {
                    assert_eq!(at(y), Some(fill), "{menu:?} {tools:?}: the block, row {y}");
                }
            }
        }
    }
    let mut window = laid(&r, Some(30.0), None, 2.0)?;
    let shot = window.shot(2.0);
    let at = |y: u32| window.pixel(&shot, 2.0, 100, y);
    assert_eq!(at(58), Some(fill), "at 2, row 58");
    assert_eq!(at(59), Some(line), "at 2, row 59");
    assert_eq!(at(60), Some(line), "at 2, row 60");
    assert_eq!(at(61), Some(fill), "at 2, row 61");
    assert_eq!(at(62), Some(ground), "at 2, row 62");
    // A menu bar laid out 0 high is none (K950): no block, the line on
    // device rows 0 and 1 at 2 (K950 as amended), on row 0 alone at 1.25
    // and 1.5 (K1016).
    for (scale, last) in [(2.0, 1), (1.25, 0), (1.5, 0)] {
        let mut window = laid(&r, Some(0.0), None, scale)?;
        let shot = window.shot(scale);
        let at = |y: u32| window.pixel(&shot, scale, 100, y);
        for y in 0..=last {
            assert_eq!(at(y), Some(line), "a hidden menu bar at {scale}: row {y}");
        }
        assert_eq!(
            at(last + 1),
            Some(ground),
            "a hidden menu bar at {scale}: no block"
        );
    }

    let adwaita = native_theme::Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    assert_eq!(adwaita.window.tools_area_placement, None);
    let mut window = laid(&adwaita, Some(30.0), Some(42.0), 1.0)?;
    let shot = window.shot(1.0);
    assert!(
        shot.chunks(4).all(|pixel| pixel[..3] == ground),
        "nothing under no placement"
    );
    Ok(())
}

/// The line lies over the bars' own paint and under the content (K950,
/// K951): with opaque bars and an opaque content, row 41 under a tool bar
/// 42 high is the line over the bar, row 40 the bar's; under a menu bar 30
/// high alone the content covers row 30, the bar's own row 29; under both
/// row 71 is the line, the tool bar's row 70 and the content's row 72.
#[test]
fn the_tools_area_line_lies_over_the_bars_and_under_the_content() -> TestResult {
    let r = kde();
    let look = tools_look(&r)?.ok_or("kde-breeze states a placement")?;
    let line = bytes(look.line.ok_or("a line")?.1);
    let fills = [
        Color::from_rgb8(200, 0, 0),
        Color::from_rgb8(0, 200, 0),
        Color::from_rgb8(0, 0, 200),
    ];
    let [menu, tools, content] = fills.map(bytes);
    for (bars, rows) in [
        ((None, Some(42.0)), [(40, tools), (41, line), (42, content)]),
        (
            (Some(30.0), None),
            [(29, menu), (30, content), (31, content)],
        ),
        (
            (Some(30.0), Some(42.0)),
            [(70, tools), (71, line), (72, content)],
        ),
    ] {
        let mut window = laid_in(&r, bars.0, bars.1, 1.0, Some(fills))?;
        let shot = window.shot(1.0);
        for (y, want) in rows {
            assert_eq!(
                window.pixel(&shot, 1.0, 100, y),
                Some(want),
                "{bars:?}: row {y}"
            );
        }
    }
    Ok(())
}

/// A tool bar at the window's bottom under kde-breeze draws nothing of its
/// own (K971; datums decision §16.4): over the window's fill, #eff0f1 light
/// and #202326 dark, in an active and an inactive window, its padding's
/// rows above its content show that fill, and the row above its top edge
/// too, no line there; the tools area's line stays on row 0.
#[test]
fn a_bottom_tool_bar_shows_the_window_s_fill_as_k971_read() -> TestResult {
    use native_theme::WindowState;
    let marker = Color::from_rgb8(200, 0, 0);
    for (context, ground) in [
        (ThemeContext::light(), [0xef, 0xf0, 0xf1]),
        (ThemeContext::dark(), [0x20, 0x23, 0x26]),
    ] {
        for active in [true, false] {
            let r = native_theme::Theme::preset(Preset::KdeBreeze)
                .resolve(&context.clone().with_window_active(active));
            let at = format!("{:?} {active}", context.scheme);
            let frame = r.window.frame(WindowState::default());
            let fill = crate::mapping::fill(&frame, "window.frame(normal).fill")?;
            assert_eq!(bytes(fill), ground, "{at}: the window's fill");
            let line = tools_look(&r)?
                .and_then(|look| look.line)
                .ok_or("kde-breeze states the tools area's line")?;
            let bar = crate::widgets::tool_bar(&r, filled(30.0, marker))?;
            let body = iced_widget::column![Space::new().width(Fill).height(Fill), bar];
            // The window's ground, as the application's style paints it.
            let main = iced_widget::container(MainWindow::new(&r, body)?)
                .width(Fill)
                .height(Fill)
                .style(move |_| iced_widget::container::Style {
                    background: Some(fill.into()),
                    ..iced_widget::container::Style::default()
                });
            let element = crate::window_scale_ruled(Some(1.0), r.layout.raster_rule, main);
            let mut window = Window::new(element, Size::new(200.0, 150.0))?;
            let shot = window.shot(1.0);
            let pixel = |y: u32| window.pixel(&shot, 1.0, 100, y);
            assert_eq!(pixel(0), Some(bytes(line.1)), "{at}: the line on row 0");
            let top = (1..150)
                .find(|y| pixel(*y) == Some(bytes(marker)))
                .ok_or(format!("{at}: no tool bar laid"))?;
            let padding = crate::toolbar_padding(&r, iced_core::Padding::ZERO).top as u32;
            assert!(padding > 0 && top > padding + 1, "{at}: the bar at {top}");
            for y in (top - padding - 1)..top {
                assert_eq!(pixel(y), Some(ground), "{at}: row {y}");
            }
        }
    }
    Ok(())
}

/// The line on row 0, a `QDialog`'s and a window's with no bars, at 2 on
/// device rows 0 and 1, at 1.25 and 1.5 on row 0 alone (K950 as amended,
/// K1016); a line of another width, not measured, as [`line_at`] lays it.
#[test]
fn the_line_on_row_0_covers_the_device_rows_k950_reads() {
    let bounds = Rectangle::new(iced_core::Point::ORIGIN, Size::new(200.0, 150.0));
    let placement = ToolsAreaPlacement::QtMainWindow;
    for (scale, rows) in [(1.0, 1.0), (1.25, 1.0), (1.5, 1.0), (2.0, 2.0)] {
        let line =
            crate::scale::with_scale(Some(scale), || tools_line_at(bounds, placement, None, 1.0));
        let want = Rectangle {
            height: rows / scale,
            ..Rectangle::new(iced_core::Point::ORIGIN, Size::new(200.0, 0.0))
        };
        assert_eq!(line, Some(want), "at {scale}");
    }
    let wide = crate::scale::with_scale(Some(2.0), || {
        (
            tools_line_at(bounds, placement, None, 2.0),
            line_at(bounds, NO_BARS_ROW, 2.0),
        )
    });
    assert_eq!(wide.0, wide.1, "a line 2 wide");
}
