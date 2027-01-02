//! A pixel icon inside gpui-component's `Icon`, drawn by the engine: what
//! `icons::mask_svg` rests on.

use gpui_component::{Icon, Sizable as _};
use native_theme::icons::IconData;

use super::disabled::{assert_close, no_gpu, pixels};
use super::*;

/// The engine draws the PNG an SVG embeds, as a mask in the text colour: the
/// icon's blue half is red and its clear half the ground's white. Were the
/// image left out, as native-theme's rasteriser leaves it, both would be
/// white. The icon and its colours are test data.
#[test]
fn an_svg_with_a_symbols_pixels_is_drawn_in_the_text_colour() {
    if no_gpu() {
        return;
    }
    let half: Vec<u8> = (0..64)
        .flat_map(|at| if at % 8 < 4 { [0, 0, 255, 255] } else { [0; 4] })
        .collect();
    let icon = IconData::rgba(8, 8, half).expect("four bytes a pixel");
    let svg = crate::icons::mask_svg(&icon)
        .expect("one colour")
        .into_owned();
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let build: Build = Box::new(move |_, _| {
        let icon = Icon::default()
            .data(&svg)
            .with_size(px(32.))
            .text_color(gpui::rgb(0xff0000));
        div()
            .size(px(32.))
            .bg(gpui::rgb(0xffffff))
            .child(icon)
            .into_any_element()
    });
    let at = pixels(&r, false, None, build);
    assert_close(at(8, 16), 0xff0000, "the painted half");
    assert_close(at(24, 16), 0xffffff, "the clear half");
}
