//! What the application puts in the title bar of an inactive window
//! (`window.inactive_content_opacity`).

use super::overlay::fills;
use super::*;
use crate::widgets::TitleBar;

const BEFORE: &str = "inactive-before";
const TITLE: &str = "inactive-title";
const AFTER: &str = "inactive-after";

/// The line of a tiled window's frame is named where the theme states one,
/// one of no stroke too, as gpui-component's frame draws its own there, and
/// not where the frame keeps the normal one's.
#[test]
fn a_tiled_windows_own_line_is_named() {
    use native_theme::{Color, Stroke, TiledFrame};
    let mut r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
    let homes = |r: &native_theme::ResolvedTheme| {
        crate::widgets::tiled_line_unmapped(r).map(|unmapped| unmapped.home())
    };
    r.window.tiled = None;
    assert_eq!(homes(&r), None);
    let mut tiled = TiledFrame::new(false, true);
    r.window.tiled = Some(tiled.clone());
    assert_eq!(homes(&r), None);
    for line in [
        Stroke::uniform(1.0, Color::rgb(0.0, 0.0, 0.0)),
        Stroke::None,
    ] {
        tiled.line = Some(line);
        r.window.tiled = Some(tiled.clone());
        assert_eq!(homes(&r), Some("window.tiled.line"));
    }
}

/// The opacity of the red fill of `name`'s box.
fn ink(cx: &mut VisualTestContext, name: &'static str) -> Option<f32> {
    let b = bounds(cx, name);
    let all = fills(cx);
    let red = gpui::red();
    all.into_iter()
        .find(|(at, c)| *at == b && (c.h, c.s, c.l) == (red.h, red.s, red.l))
        .map(|(_, c)| c.a)
}

/// The content of an inactive window's bar is drawn at the stated opacity,
/// 0.5, and the title is not; in an active window, and where the theme
/// states none, each is drawn whole; and nothing moves as the window
/// becomes inactive. Without the reader the content is whole in each.
#[gpui::test]
fn an_inactive_windows_content_fades_and_its_title_does_not(cx: &mut TestAppContext) {
    for stated in [Some(0.5), None] {
        let mut r = preset_resolved(Preset::Adwaita, &ThemeContext::light());
        r.window.inactive_content_opacity = stated;
        let cx = window_with_preset_resolved(
            cx,
            &r,
            Box::new(|_, _| {
                let filled = |name: &'static str, width: f32| {
                    div()
                        .debug_selector(move || name.into())
                        .w(px(width))
                        .h(px(10.))
                        .flex_shrink_0()
                        .bg(gpui::red())
                };
                div()
                    .w(px(640.))
                    .child(
                        TitleBar::new()
                            .child(filled(BEFORE, 40.))
                            .title(filled(TITLE, 60.))
                            .child(filled(AFTER, 100.)),
                    )
                    .into_any_element()
            }),
        );
        cx.update(|window, _| window.activate_window());
        cx.run_until_parked();
        redraw(cx);
        let names = [BEFORE, TITLE, AFTER];
        let places = names.map(|name| bounds(cx, name));
        assert_eq!(names.map(|name| ink(cx, name)), [Some(1.0); 3], "active");
        cx.deactivate_window();
        cx.run_until_parked();
        redraw(cx);
        let content = stated.or(Some(1.0));
        assert_eq!(
            names.map(|name| ink(cx, name)),
            [content, Some(1.0), content],
            "inactive, {stated:?}"
        );
        assert_eq!(names.map(|name| bounds(cx, name)), places, "{stated:?}");
    }
}
