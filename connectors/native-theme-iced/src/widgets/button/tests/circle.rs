//! A square tool button whose corners reach half its side is a circle
//! (`toolbar.button`).

use native_theme::{Corners, Edges, Stroke};

use super::*;

/// kde-breeze with black tool buttons 36 high of `corners`, one that shows
/// its icon alone 36 wide.
fn round(corners: Corners) -> ResolvedTheme {
    let black = native_theme::Paint::solid(native_theme::Color::BLACK);
    let none = Stroke::uniform(0.0, native_theme::Color::TRANSPARENT);
    let edges = Edges::new(0.0, 0.0, 0.0, 0.0);
    let button = PartPatch::new()
        .fill(black)
        .stroke(none)
        .corners(corners)
        .padding(edges)
        .margin(edges)
        .min_size([None, Some(36.0)]);
    let mut r = kde();
    r.apply_patch(&ThemePatch::new().toolbar(ToolbarRule::new().button(button)));
    r.toolbar.image_button_width = Some(36.0);
    r
}

/// The button of `r` in its window at a whole pixel, showing its icon alone
/// or, where `text`, "Label".
fn drawn(
    r: &ResolvedTheme,
    text: bool,
) -> Result<(Vec<u8>, Rectangle), Box<dyn std::error::Error>> {
    let button: Ours = if text {
        labelled(r, ButtonKind::Toolbar, true)?
    } else {
        let icon = Icon::in_text_color(svg::Handle::from_memory(SQUARE.as_bytes()));
        Button::icon_only(r, ButtonKind::Toolbar, icon)?.on_press_maybe(Some(()))
    };
    let element = crate::widgets::window_scale(Some(1.0), framed(button));
    let mut window = Window::new(element, SIZE)?;
    let at = bounds(&window).ok_or("no button")?;
    Ok((window.shot(1.0), at))
}

/// macOS 27's button with an image alone (MAC-57.16), 36 by 36 with corners
/// of 18 on the continuous curve, is drawn as with circular ones, pixel for
/// pixel; one that is no square, and a square whose corners end short of its
/// half side, keep the curve. Without the rule the circle is cut off the
/// curve at its four sides.
#[test]
fn a_square_tool_button_is_a_circle() -> TestResult {
    for (radius, text, circle) in [
        (18.0, false, true),
        (18.0, true, false),
        (10.0, false, false),
    ] {
        let (own, at) = drawn(&round(Corners::continuous(radius)), text)?;
        assert_eq!(at.height, 36.0);
        assert_eq!(at.width == 36.0, !text, "{at:?}");
        let (round, _) = drawn(&round(Corners::uniform(radius)), text)?;
        assert_eq!(own == round, circle, "{radius}, text {text}");
    }
    Ok(())
}
