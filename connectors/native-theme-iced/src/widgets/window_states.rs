//! [`window_states_unmapped`]: what the theme states of an inactive and of
//! a tiled window, which iced draws neither of.

use native_theme::ResolvedTheme;

use crate::Unmapped;

/// What `r` states of a window's title bar while the window is inactive and
/// of its frame while it is tiled, and iced draws not. The window manager
/// draws both: `iced_core` 0.14's `window::Settings` holds whether the window
/// has them (`decorations`), no colour, opacity or line. The fields are
/// public, for an application that draws its own title bar and frame: it
/// fades its own content of the bar as one group by
/// `window.inactive_content_opacity`, and reads the frame's line from
/// `window.frame` of a tiled `WindowState`.
#[must_use]
pub fn window_states_unmapped(r: &ResolvedTheme) -> Vec<Unmapped> {
    let tiled = r.window.tiled.as_ref();
    [
        (
            r.window.inactive_content_opacity.is_some(),
            "window.inactive_content_opacity",
        ),
        (tiled.is_some(), "window.tiled"),
        (
            tiled.is_some_and(|tiled| tiled.line.is_some()),
            "window.tiled.line",
        ),
        (
            tiled.is_some_and(|tiled| tiled.line_inset.is_some()),
            "window.tiled.line_inset",
        ),
    ]
    .into_iter()
    .filter_map(|(is_stated, home)| is_stated.then_some(Unmapped(home)))
    .collect()
}

#[cfg(test)]
mod tests {
    use native_theme::{Preset, Stroke, Theme, ThemeContext, TiledFrame};

    use super::*;

    /// Each value the theme states is named, and none it does not. Without
    /// the report an application that draws its own title bar learns of none.
    #[test]
    fn what_an_inactive_and_a_tiled_window_state_is_named() {
        let named = |r: &ResolvedTheme| -> Vec<&'static str> {
            (window_states_unmapped(r).iter())
                .map(Unmapped::home)
                .collect()
        };
        let mut r = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
        r.window.inactive_content_opacity = None;
        r.window.tiled = None;
        assert!(named(&r).is_empty());

        r.window.inactive_content_opacity = Some(0.25);
        let mut tiled = TiledFrame::new(true, false);
        r.window.tiled = Some(tiled.clone());
        assert_eq!(
            named(&r),
            ["window.inactive_content_opacity", "window.tiled"]
        );

        tiled.line = Some(Stroke::None);
        tiled.line_inset = Some(-0.5);
        r.window.tiled = Some(tiled);
        assert_eq!(
            named(&r),
            [
                "window.inactive_content_opacity",
                "window.tiled",
                "window.tiled.line",
                "window.tiled.line_inset",
            ]
        );
    }
}
