use iced::advanced::renderer::Headless as _;
use iced_core::svg::{Renderer as _, Svg};
use iced_core::{Color, Rectangle, Renderer as _, Size};

use super::*;
use crate::widgets::text_field::tests::{TestResult, renderer};

/// A red square with a half-transparent blue one in its lower right
/// quarter, 16 units across, its upper left quarter left empty; `style` in
/// its root.
fn two_squares(style: &str) -> Vec<u8> {
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16">{style}<path fill="#d42235" d="M8 0h8v8H8zM0 8h8v8H0z"/><path fill="#2235d4" fill-opacity="0.5" d="M8 8h8v8H8z"/></svg>"##
    )
    .into_bytes()
}

/// `icon` in its greys, as [`toned_handle`] makes it.
fn gray_handle(icon: &Handle, side: u32) -> Option<Handle> {
    toned_handle(icon, side, Tone::Gray)
}

/// The pixel in the middle of each quarter of `icon` drawn over white at
/// `side` square.
fn quarters(icon: Handle, side: u32) -> Result<Vec<Vec<u8>>, Box<dyn std::error::Error>> {
    let mut renderer = renderer()?;
    let bounds = Rectangle::with_size(Size::new(side as f32, side as f32));
    renderer.reset(bounds);
    renderer.draw_svg(Svg::new(icon), bounds, bounds);
    let shot = renderer.screenshot(Size::new(side, side), 1.0, Color::WHITE);
    let (low, high) = (side / 4, side * 3 / 4);
    [(low, low), (high, low), (low, high), (high, high)]
        .into_iter()
        .map(|(x, y)| {
            let at = (y * side + x) as usize * 4;
            shot.get(at..at + 3)
                .map(<[u8]>::to_vec)
                .ok_or_else(|| "no pixel".into())
        })
        .collect()
}

/// An icon `lightened_icon` refuses, here for a style sheet's rule for
/// every element, is drawn from its pixels lightened, in colour, as the
/// filter lightens the icon it takes: each quarter's middle within 2 of
/// it, the red and the blue squares not grey.
#[test]
fn a_refused_icon_is_lightened_pixel_by_pixel() -> TestResult {
    let refused = two_squares("<style>* { stroke: none }</style>");
    assert!(lightened_icon(&IconData::Svg(refused.clone().into())).is_err());
    let plain = Handle::from_memory(two_squares(""));
    let refused = Handle::from_memory(refused);
    for side in [16, 22] {
        let want = toned_handle(&plain, side, Tone::Lightened).ok_or("no lightened icon")?;
        let got = toned_handle(&refused, side, Tone::Lightened).ok_or("no lightened pixels")?;
        let (want, got) = (quarters(want, side)?, quarters(got, side)?);
        for (i, (got, want)) in got.iter().zip(&want).enumerate() {
            assert!(
                got.iter().zip(want).all(|(a, b)| a.abs_diff(*b) <= 2),
                "quarter {i} at {side}: {got:?}, not {want:?}"
            );
        }
        for i in [1, 2, 3] {
            let pixel = got.get(i).ok_or("no quarter")?;
            assert!(
                pixel.windows(2).any(|pair| pair.first() != pair.last()),
                "quarter {i} at {side} is grey: {pixel:?}"
            );
        }
    }
    Ok(())
}

/// `gray`, the grey of [`two_squares`], drawn over white at `side` square,
/// is in each quarter's middle the same squares written in their greys: 98
/// (#62) for #d42235 and 70 (#46) for #2235d4, `(11 r + 16 g + 5 b) / 32`.
/// Both are drawn by the one renderer, as iced_wgpu 0.14.0 lays an SVG's
/// translucent pixels darker than they are (`src/image/vector.rs`, `upload`
/// uploads resvg's premultiplied pixels as straight ones).
fn greys_of_two_squares(gray: Option<Handle>, side: u32) -> TestResult {
    let gray = gray.ok_or("no grey")?;
    let written = String::from_utf8(two_squares(""))?
        .replace("#d42235", "#626262")
        .replace("#2235d4", "#464646");
    let mut renderer = renderer()?;
    let bounds = Rectangle::with_size(Size::new(side as f32, side as f32));
    let mut drawn = |icon: Handle| {
        renderer.reset(bounds);
        renderer.draw_svg(Svg::new(icon), bounds, bounds);
        renderer.screenshot(Size::new(side, side), 1.0, Color::WHITE)
    };
    let want = drawn(Handle::from_memory(written.into_bytes()));
    let got = drawn(gray);
    let (low, high) = (side / 4, side * 3 / 4);
    for (x, y) in [(low, low), (high, low), (low, high), (high, high)] {
        let at = (y * side + x) as usize * 4;
        let pixel = |rgba: &[u8]| rgba.get(at..at + 3).map(<[u8]>::to_vec);
        let (got, want) = (
            pixel(&got).ok_or("no pixel")?,
            pixel(&want).ok_or("no pixel")?,
        );
        assert!(
            got.iter().zip(&want).all(|(a, b)| a.abs_diff(*b) <= 1),
            "({x}, {y}) at {side}: {got:?}, not {want:?}"
        );
    }
    Ok(())
}

/// An icon becomes its grey, its alpha kept, at any scale.
#[test]
fn an_icon_turns_to_its_grey() -> TestResult {
    let gray = gray_handle(&Handle::from_memory(two_squares("")), 16);
    greys_of_two_squares(gray.clone(), 16)?;
    greys_of_two_squares(gray, 48)
}

/// An icon `gray_icon` refuses, here for a style sheet's rule for every
/// element, is drawn from its pixels at the side asked for, each in its
/// grey: neither in its own colours nor not at all.
#[test]
fn a_refused_icon_is_greyed_pixel_by_pixel() -> TestResult {
    let bytes = two_squares("<style>* { stroke: none }</style>");
    assert!(gray_icon(&IconData::Svg(bytes.clone().into())).is_err());
    let icon = Handle::from_memory(bytes);
    for side in [16, 22, 33] {
        greys_of_two_squares(gray_handle(&icon, side), side)?;
    }
    Ok(())
}

/// An icon in a file turns to its grey too; a file that is not there, or
/// holds no SVG, has none.
#[test]
fn an_icon_in_a_file_turns_to_its_grey() -> TestResult {
    let name = format!("native-theme-iced-gray-{}.svg", std::process::id());
    let path = std::env::temp_dir().join(name);
    assert!(gray_handle(&Handle::from_path(&path), 16).is_none());
    std::fs::write(&path, two_squares(""))?;
    let gray = gray_handle(&Handle::from_path(&path), 17);
    std::fs::write(&path, "no svg")?;
    let no_svg = gray_handle(&Handle::from_path(&path), 18);
    std::fs::remove_file(&path)?;
    assert!(no_svg.is_none());
    greys_of_two_squares(gray, 17)
}

/// A thread keeps at most [`KEPT`] greys and drops the one not asked for
/// longest; one it keeps is not made again.
#[test]
fn the_greys_kept_are_bounded() {
    let mut grays = Kept::new();
    let mut made = 0;
    let mut ask = |grays: &mut Kept<Handle>, id: u64| {
        let before = made;
        let _ = grays.get((id, 16), || {
            made += 1;
            None
        });
        made > before
    };
    for id in 0..KEPT as u64 {
        assert!(ask(&mut grays, id), "{id} was kept");
    }
    assert!(!ask(&mut grays, 0), "0 was made again");
    assert!(ask(&mut grays, KEPT as u64));
    assert_eq!(grays.entries.len(), KEPT);
    assert!(!ask(&mut grays, 0), "the one used last was dropped");
    assert!(ask(&mut grays, 1), "the one used first was kept");
}
