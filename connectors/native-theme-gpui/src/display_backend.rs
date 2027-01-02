//! What draws gpui's windows on Linux, for a theme's context.

use gpui::App;
use native_theme::DisplayBackend;

/// What gpui draws its windows through on Linux: an X server, Xwayland in a
/// Wayland session too, or a Wayland compositor. `None` on macOS and
/// Windows, and headless.
///
/// Put it into the context the theme is resolved in
/// ([`ThemeContext::display_backend`](native_theme::ThemeContext::display_backend)),
/// as in the crate's quick start: a program drawn through X11 is given a
/// font size that holds GNOME's text scale already, which the theme then
/// does not apply once more.
///
/// ```no_run
/// # fn f(cx: &mut gpui_kit::App) -> Result<(), Box<dyn std::error::Error>> {
/// use native_theme_gpui::native_theme::Theme;
///
/// let theme = Theme::from_system()?;
/// let mut os = theme.context().clone();
/// os.display_backend = native_theme_gpui::display_backend(cx);
/// native_theme_gpui::apply(&theme.resolve(&os), cx)?;
/// # Ok(())
/// # }
/// ```
#[must_use]
pub fn display_backend(cx: &App) -> Option<DisplayBackend> {
    backend_named(cx.compositor_name())
}

/// The backend of `App::compositor_name`'s `name`: "X11" and "Wayland" are
/// gpui's Linux clients', "headless" the one without a display, and the
/// empty name every other platform's (on both engines:
/// gpui_platform_linux 0.3.0 and gpui-fast-linux 0.1.25,
/// src/linux/x11/client.rs, src/linux/wayland/client.rs and
/// src/linux/display_connection.rs, `compositor_name`).
fn backend_named(name: &str) -> Option<DisplayBackend> {
    match name {
        "X11" => Some(DisplayBackend::X11),
        "Wayland" => Some(DisplayBackend::Wayland),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use native_theme::{Preset, Theme, ThemeContext};

    /// Each name gpui gives is its backend, and a name that says nothing of
    /// a display is none; a wrong name would leave the session's type to
    /// decide, which is Wayland for a program on Xwayland.
    #[test]
    fn gpui_s_names_are_their_backends() {
        for (name, backend) in [
            ("X11", Some(DisplayBackend::X11)),
            ("Wayland", Some(DisplayBackend::Wayland)),
            ("headless", None),
            ("", None),
        ] {
            assert_eq!(backend_named(name), backend, "{name:?}");
        }
    }

    /// gpui's test platform names no compositor: no backend is told then,
    /// and the context is the one without the call.
    #[gpui::test]
    fn a_platform_without_a_compositor_tells_none(cx: &mut gpui::TestAppContext) {
        let told = cx.update(|cx| display_backend(cx));
        assert_eq!(told, None);
        let mut ctx = ThemeContext::light();
        ctx.display_backend = told;
        assert_eq!(ctx, ThemeContext::light());
    }

    /// Told X11, a theme applies a text scale its font size holds already no
    /// second time; told Wayland, it does. Without the name the session's
    /// type decides, and the two would be one.
    #[test]
    fn the_backend_decides_whether_the_held_text_scale_counts() {
        let body = |name: &str| {
            let mut ctx = ThemeContext::light().with_text_scale(1.5);
            ctx.x11_font_text_scale = Some(1.5);
            ctx.display_backend = backend_named(name);
            Theme::preset(Preset::Adwaita)
                .resolve(&ctx)
                .typography
                .body
                .size_px
        };
        let unscaled = Theme::preset(Preset::Adwaita)
            .resolve(&ThemeContext::light())
            .typography
            .body
            .size_px;
        assert_eq!(body("X11"), unscaled);
        assert!(body("Wayland") > unscaled);
    }
}
