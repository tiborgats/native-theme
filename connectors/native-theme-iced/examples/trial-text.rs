//! The text trial (the iced part's I20): what iced's renderers do with a
//! text line and a thin ring where the theme states them to the pixel.
//!
//! - `lines` (O9): the rows a kde-breeze label's baseline falls on, centred
//!   in boxes of 30, 32 and 34, against Qt's (kde-more.md K188), and the
//!   rows of three lines at a stated line.
//! - `hinting` (O11): the same text with cosmic-text's `DISABLE_HINTING`
//!   flag, given through `fill_raw`: how many pixels change.
//! - `ring` (exception 698): the pixels across a ring one pixel wide.
//!
//! Each runs on `wgpu` and `tiny-skia`, the renderers iced_test's simulator
//! takes, made by `Headless::new` and read back by `Headless::screenshot`.
//!
//! ```text
//! cargo run -p native-theme-iced --example trial-text -- lines
//! cargo run -p native-theme-iced --example trial-text -- hinting
//! cargo run -p native-theme-iced --example trial-text -- ring
//! ```

use std::error::Error;
use std::sync::Arc;

use iced::advanced::Renderer as _;
use iced::advanced::graphics::text::{self as raw, Renderer as _, cosmic_text};
use iced::advanced::renderer::{Headless, Quad};
use iced::advanced::text::{Alignment, LineHeight, Renderer as _, Shaping, Text, Wrapping};
use iced::{Border, Color, Font, Pixels, Point, Rectangle, Size, alignment};
use native_theme::{FontSize, OsFont, Preset, SystemOverrides, TextStyle, Theme, ThemeContext};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// The renderers iced_test's `ICED_TEST_BACKEND` names.
const BACKENDS: [&str; 2] = ["wgpu", "tiny-skia"];

/// The scales of O9; K188 was measured at the first.
const SCALES: [f32; 3] = [1.0, 1.25, 2.0];

/// The picture drawn on, in logical pixels.
const CANVAS: Size = Size::new(200.0, 100.0);

/// A colour above or below which a pixel counts as ink on white.
const INK: u8 = 128;

/// kde-breeze's body text with the system's font at `points`.
fn body(points: f32) -> TextStyle {
    let mut system = SystemOverrides::default();
    system.ui_font = Some(OsFont::new(
        None,
        Some(FontSize::Pt(points)),
        None,
        None,
        None,
    ));
    Theme::preset(Preset::KdeBreeze)
        .with_system_overrides(system)
        .resolve(&ThemeContext::light())
        .typography
        .body
}

fn text(content: &str, style: &TextStyle, font: Font, bounds: Size) -> Text {
    Text {
        content: content.to_owned(),
        bounds,
        size: Pixels(style.size_px),
        line_height: LineHeight::Absolute(Pixels(style.line_height)),
        font,
        align_x: Alignment::Left,
        align_y: alignment::Vertical::Center,
        shaping: Shaping::Advanced,
        wrapping: Wrapping::None,
    }
}

/// What `draw` leaves on a white canvas at `scale`.
fn picture(
    renderer: &mut iced::Renderer,
    scale: f32,
    draw: impl FnOnce(&mut iced::Renderer, Rectangle),
) -> (Size<u32>, Vec<u8>) {
    let canvas = Rectangle::with_size(CANVAS);
    renderer.reset(canvas);
    renderer.with_layer(canvas, |renderer| draw(renderer, canvas));
    let size = Size::new(
        (CANVAS.width * scale).round() as u32,
        (CANVAS.height * scale).round() as u32,
    );
    let rgba = renderer.screenshot(size, scale, Color::WHITE);
    (size, rgba)
}

/// The rows of `rgba` that hold ink, first and last of each run.
fn ink_rows(size: Size<u32>, rgba: &[u8]) -> Vec<(usize, usize)> {
    let mut runs: Vec<(usize, usize)> = Vec::new();
    for (y, row) in rgba.chunks(size.width as usize * 4).enumerate() {
        let inked = row
            .chunks(4)
            .any(|pixel| pixel.first().is_some_and(|red| *red < INK));
        if !inked {
            continue;
        }
        match runs.last_mut() {
            Some((_, last)) if *last + 1 == y => *last = y,
            _ => runs.push((y, y)),
        }
    }
    runs
}

fn run_lines(backend: &str, renderer: &mut iced::Renderer) -> Result<()> {
    for points in [7.0, 9.0, 10.0, 13.5] {
        let style = body(points);
        let font = native_theme_iced::font(&style)?;
        let centre = style.centre_baseline.ok_or("no baseline stated")?;
        println!(
            "{backend:9} {points} pt: {font:?}, {} px, line {}, centre_baseline {centre}",
            style.size_px, style.line_height
        );
        for height in [30.0_f32, 32.0, 34.0] {
            // The baseline's row, the one under "H"'s last (K188).
            let qt = (height / 2.0 + centre + 0.5).floor();
            for scale in SCALES {
                let (size, rgba) = picture(renderer, scale, |renderer, canvas| {
                    renderer.fill_text(
                        text("H", &style, font, Size::new(canvas.width, height)),
                        Point::new(0.0, height / 2.0),
                        Color::BLACK,
                        canvas,
                    );
                });
                let rows = ink_rows(size, &rgba);
                let base = rows.last().map(|(_, last)| last + 1);
                println!("{backend:9}   box {height} x{scale:<4} baseline {base:?}, Qt {qt} at x1");
            }
        }
        for scale in SCALES {
            let (size, rgba) = picture(renderer, scale, |renderer, canvas| {
                renderer.fill_text(
                    Text {
                        align_y: alignment::Vertical::Top,
                        ..text("H\nH\nH", &style, font, canvas.size())
                    },
                    Point::ORIGIN,
                    Color::BLACK,
                    canvas,
                );
            });
            println!(
                "{backend:9}   lines x{scale:<4} {:?}",
                ink_rows(size, &rgba)
            );
        }
    }
    Ok(())
}

fn run_hinting(backend: &str, renderer: &mut iced::Renderer) -> Result<()> {
    let style = body(10.0);
    let font = native_theme_iced::font(&style)?;
    for scale in SCALES {
        let drawn = [
            cosmic_text::CacheKeyFlags::empty(),
            cosmic_text::CacheKeyFlags::DISABLE_HINTING,
        ]
        .map(|flags| -> Result<Vec<u8>> {
            let buffer = {
                let mut system = raw::font_system()
                    .write()
                    .map_err(|_| "the font system is poisoned")?;
                let mut buffer = cosmic_text::Buffer::new(
                    system.raw(),
                    cosmic_text::Metrics::new(style.size_px, style.line_height),
                );
                buffer.set_size(system.raw(), Some(CANVAS.width), Some(CANVAS.height));
                buffer.set_text(
                    system.raw(),
                    "Hamburgefonstiv 0123",
                    &raw::to_attributes(font).cache_key_flags(flags),
                    cosmic_text::Shaping::Advanced,
                    None,
                );
                Arc::new(buffer)
            };
            let (_, rgba) = picture(renderer, scale, |renderer, canvas| {
                renderer.fill_raw(raw::Raw {
                    buffer: Arc::downgrade(&buffer),
                    position: Point::ORIGIN,
                    color: Color::BLACK,
                    clip_bounds: canvas,
                });
            });
            Ok(rgba)
        });
        let [hinted, unhinted] = drawn;
        let (hinted, unhinted) = (hinted?, unhinted?);
        let inked = hinted
            .chunks(4)
            .filter(|pixel| pixel.first() != Some(&u8::MAX))
            .count();
        let moved = hinted
            .chunks(4)
            .zip(unhinted.chunks(4))
            .filter(|(a, b)| a != b)
            .count();
        println!("{backend:9} x{scale:<4} {moved} pixels differ, {inked} inked when hinted");
    }
    Ok(())
}

fn run_ring(backend: &str, renderer: &mut iced::Renderer) {
    for scale in SCALES {
        let (size, rgba) = picture(renderer, scale, |renderer, _| {
            renderer.fill_quad(
                Quad {
                    bounds: Rectangle::new(Point::new(10.0, 10.0), Size::new(100.0, 30.0)),
                    border: Border {
                        color: Color::BLACK,
                        width: 1.0,
                        radius: 5.0.into(),
                    },
                    ..Quad::default()
                },
                Color::TRANSPARENT,
            );
        });
        let red = |x: u32, y: u32| rgba.get(((y * size.width + x) * 4) as usize).copied();
        let edge = (10.0 * scale) as u32;
        let middle = (25.0 * scale) as u32;
        let across: Vec<_> = (edge - 2..edge + 4).map(|x| red(x, middle)).collect();
        println!("{backend:9} x{scale:<4} side, from 2 px outside: {across:?}");
        for y in edge..edge + (5.0 * scale).ceil() as u32 {
            let corner: Vec<_> = (edge..edge + (5.0 * scale).ceil() as u32)
                .map(|x| red(x, y))
                .collect();
            println!("{backend:9} x{scale:<4} corner {corner:?}");
        }
    }
}

fn main() -> Result<()> {
    let what = std::env::args().nth(1);
    for backend in BACKENDS {
        let made = <iced::Renderer as Headless>::new(Font::DEFAULT, Pixels(16.0), Some(backend));
        let Some(mut renderer) = iced::futures::executor::block_on(made) else {
            println!("{backend}: no renderer");
            continue;
        };
        match what.as_deref() {
            Some("lines") => run_lines(backend, &mut renderer)?,
            Some("hinting") => run_hinting(backend, &mut renderer)?,
            Some("ring") => run_ring(backend, &mut renderer),
            _ => return Err("usage: trial-text lines | hinting | ring".into()),
        }
    }
    Ok(())
}
