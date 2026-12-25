use iced_core::Length::Fill;
use iced_widget::Space;
use native_theme::{Preset, ThemeContext};

use super::*;
use crate::widgets::text_field::tests::{El, TestResult, Window, kde};

/// A bar `height` high, drawing nothing of its own.
fn bar(height: f32) -> El<'static> {
    Space::new().width(Fill).height(height).into()
}

/// The window of `r` with the bars `menu` and `tools` high, over a content
/// that draws nothing, at `scale` under `r`'s raster rule, 200 by 150.
fn laid(
    r: &ResolvedTheme,
    menu: Option<f32>,
    tools: Option<f32>,
    scale: f32,
) -> Result<Window<'static>, Box<dyn std::error::Error>> {
    let mut main = MainWindow::new(r, Space::new().width(Fill).height(Fill))?;
    if let Some(height) = menu {
        main = main.menu_bar(bar(height));
    }
    if let Some(height) = tools {
        main = main.tool_bar(bar(height));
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
/// and the block on 61 (rule R, K950). Under no placement nothing is drawn.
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
