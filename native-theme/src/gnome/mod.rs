//! The GNOME settings: accent color, color scheme, contrast, fonts, text
//! scale and rendering, accessibility flags, the caret's blink, the icon and
//! cursor themes, the title bar's buttons and the mouse, read from the XDG
//! Desktop Portal Settings interface (via ashpd) and gsettings
//! into [`GnomePortalData`](crate::gnome::GnomePortalData), which the 0.8.0 portal reader
//! (`reader::portal`) turns into the system's settings.
//!
//! # Sources
//!
//! Each a `namespace key` pair: a portal setting of `org.freedesktop.appearance`,
//! or a gsettings key, which the portal's GNOME and GTK backends forward under
//! its schema's name. The watcher observes each through the portal's
//! `SettingChanged` signal.
//!
//! - `org.freedesktop.appearance color-scheme`: light or dark.
//! - `org.freedesktop.appearance accent-color`: the accent colour.
//! - `org.freedesktop.appearance contrast`: high contrast.
//! - `org.freedesktop.appearance reduced-motion`: reduced motion.
//! - `org.gnome.desktop.interface color-scheme`: light or dark, where the
//!   portal gives none.
//! - `org.gnome.desktop.interface enable-animations`: reduced motion, where
//!   the portal gives none.
//! - `org.gnome.desktop.interface font-name`: the UI font, from whose size
//!   the `adwaita` builder sizes libadwaita's type scale.
//! - `org.gnome.desktop.interface monospace-font-name`: the monospace font.
//! - `org.gnome.desktop.interface text-scaling-factor`: the text scale.
//! - `org.gnome.desktop.interface overlay-scrolling`: overlay scroll bars.
//! - `org.gnome.desktop.interface cursor-blink`: whether the caret blinks.
//! - `org.gnome.desktop.interface cursor-blink-time`: the caret's blink cycle.
//! - `org.gnome.desktop.interface cursor-blink-timeout`: when the caret stops
//!   blinking.
//! - `org.gnome.desktop.interface icon-theme`: the icon theme.
//! - `org.gnome.desktop.interface accent-color`: the accent's name, where the
//!   portal gives no accent.
//! - `org.gnome.desktop.interface font-rendering`: whether GTK takes the
//!   hinting from the setting below ('manual') or its own.
//! - `org.gnome.desktop.interface font-hinting`: the text's hinting, read
//!   where `font-rendering` is 'manual'.
//! - `org.gnome.desktop.interface cursor-theme`: the pointer's theme.
//! - `org.gnome.desktop.interface cursor-size`: the pointer's size.
//! - `org.gnome.desktop.wm.preferences button-layout`: the title bar's
//!   buttons.
//! - `org.gnome.desktop.peripherals.mouse double-click`: the double-click
//!   interval.
//! - `org.gnome.desktop.peripherals.mouse drag-threshold`: the distance that
//!   starts a drag.
//! - `org.gnome.desktop.a11y.interface high-contrast`: high contrast, where
//!   the portal reports none.
//! - `org.gnome.desktop.a11y.interface show-status-shapes`: whether a switch
//!   shows its marks.
//!
//! # Sources not read
//!
//! - `org.gnome.desktop.wm.preferences titlebar-font`: libadwaita's header
//!   bar sets its title in the UI font, bold (gnome.md 4.1).
//! - `org.gnome.desktop.interface font-antialiasing` and `font-rgba-order`:
//!   GTK draws its text grey whatever they say, under 'manual' too
//!   (measured/gnome.md R1; measured/gnome-rows.md GN-6, GN-71).
//!
//! # Sources not watched
//!
//! - `$XDG_SESSION_TYPE`: the session type, which decides whether the
//!   text-scaling factor is reported
//!   ([`toolkit_scale_carries_text_scale`](crate::gnome::toolkit_scale_carries_text_scale)),
//!   fixed for a session.

use ashpd::desktop::Color;
use ashpd::desktop::settings::{ColorScheme, Contrast, ReducedMotion};

use crate::typography::FontHinting;

pub(crate) mod accent;

use accent::Accent;

/// Whether `(r, g, b)` is a colour of the portal's: a component outside
/// 0.0..=1.0 means "unset" (XDG spec).
fn is_set((r, g, b): (f64, f64, f64)) -> bool {
    [r, g, b].iter().all(|c| (0.0..=1.0).contains(c))
}

/// The opaque colour of a portal's `(r, g, b)`, each channel held in 8 bits
/// ([`crate::Color::to_srgb8`]), as 0.7.2's `Rgba::from_f32` held it.
fn opaque_srgb8(r: f64, g: f64, b: f64) -> crate::Color {
    let [r, g, b, a] = crate::Color::new(r as f32, g as f32, b as f32, 1.0).to_srgb8();
    crate::Color::from_srgb8(r, g, b, a)
}

/// Convert an ashpd portal Color to a colour held in 8 bits, returning None
/// if any component is outside the [0.0, 1.0] range (per XDG spec:
/// out-of-range means "unset"). Used by the KDE reader for the portal's
/// accent.
#[cfg(any(feature = "kde", test))]
pub(crate) fn portal_color_to_rgba(color: &Color) -> Option<crate::Color> {
    let r = color.red();
    let g = color.green();
    let b = color.blue();

    is_set((r, g, b)).then(|| opaque_srgb8(r, g, b))
}

/// One deadline for all the gsettings reads of one GNOME read together, so
/// that an unresponsive D-Bus costs it this once rather than once per key.
/// Ruled equal to the bound [`crate::detect`] gives one subprocess.
const GSETTINGS_DEADLINE: std::time::Duration = crate::detect::SUBPROCESS_TIMEOUT;

/// Read a single gsettings value within `timeout`, returning None if
/// gsettings is unavailable, fails or outlives it, or `timeout` is zero.
///
/// Single-quote wrapping (gsettings string output format) is stripped from
/// the result; an empty string, `''`, is a value ([`gnome_data`] says for
/// which key).
fn read_gsetting(schema: &str, key: &str, timeout: std::time::Duration) -> Option<String> {
    if timeout.is_zero() {
        return None;
    }
    let raw = crate::detect::gsettings_get(schema, key, timeout)?;
    Some(raw.trim_matches('\'').to_string())
}

/// Portal + gsettings data using primitive types only.
///
/// Constructed from ashpd portal reads + gsettings in production,
/// or directly in tests for deterministic verification.
/// No ashpd types, no D-Bus access, no gsettings subprocess calls.
pub(crate) struct GnomePortalData {
    /// Whether the user prefers a dark color scheme.
    pub(crate) is_dark: bool,
    /// Accent color as (R, G, B) with components in 0.0..=1.0 (XDG portal spec).
    /// None means no accent color set.
    pub(crate) accent_rgb: Option<(f64, f64, f64)>,
    /// The accent gsettings' `accent-color` names, read only where the portal
    /// gives none. None = not read, not provided, or no name of the nine.
    pub(crate) gsettings_accent: Option<Accent>,
    /// Whether high contrast is requested (from portal Contrast::High).
    pub(crate) high_contrast: bool,
    /// Whether reduced motion is requested: the portal's answer, else
    /// gsettings' ([`crate::detect::gnome_reduce_motion`]). None = neither
    /// gave one.
    pub(crate) reduce_motion: Option<bool>,
    /// Primary UI font string in GNOME/Pango format (e.g. "Cantarell 11").
    pub(crate) font_name: Option<String>,
    /// Monospace font string (e.g. "Source Code Pro 10").
    pub(crate) monospace_font_name: Option<String>,
    /// `font-hinting` where `font-rendering` is 'manual'. None = GTK's own
    /// rendering, which takes no hinting from the setting, or a hinting not
    /// provided.
    pub(crate) font_hinting: Option<FontHinting>,
    /// Text scaling factor (e.g. 1.0, 1.25).
    pub(crate) text_scaling_factor: Option<f32>,
    /// The session type, `$XDG_SESSION_TYPE` (`x11`, `wayland`, …), as
    /// [`crate::detect::session_type`] reads it. None = not set.
    pub(crate) session_type: Option<String>,
    /// Whether overlay scrollbars are enabled. None = not provided.
    pub(crate) overlay_scrolling: Option<bool>,
    /// `cursor-blink`: whether the caret blinks. None = not provided.
    pub(crate) cursor_blink: Option<bool>,
    /// `cursor-blink-time` in milliseconds, within the schema's 100..=2500.
    /// None = not provided or outside it.
    pub(crate) cursor_blink_time: Option<u32>,
    /// `cursor-blink-timeout` in seconds, within 1..=2147483647. None = not
    /// provided or outside it.
    pub(crate) cursor_blink_timeout: Option<u32>,
    /// Icon theme name (e.g. "Adwaita", "Papirus").
    pub(crate) icon_theme: Option<String>,
    /// `cursor-theme`, the pointer's theme (e.g. "Adwaita").
    pub(crate) cursor_theme: Option<String>,
    /// `cursor-size` in logical pixels, above 0. None = not provided or 0.
    pub(crate) cursor_size: Option<u32>,
    /// `button-layout`, the title bar's buttons (e.g. "appmenu:close"; empty,
    /// none). None = not provided.
    pub(crate) button_layout: Option<String>,
    /// `double-click` in milliseconds, above 0. None = not provided or 0.
    pub(crate) double_click: Option<u32>,
    /// `drag-threshold` in logical pixels. None = not provided.
    pub(crate) drag_threshold: Option<u32>,
    /// High contrast from gsettings fallback (for GNOME < 44).
    /// Only used when `high_contrast` is false (portal didn't report high contrast).
    pub(crate) gsettings_high_contrast: Option<bool>,
    /// `show-status-shapes`: whether a switch shows its marks. None = not
    /// provided.
    pub(crate) show_status_shapes: Option<bool>,
}

impl GnomePortalData {
    /// The accent libadwaita shows: the one of its nine for the portal's
    /// colour ([`Accent::shown_for`]), which on GNOME is that colour itself
    /// (gnome.md 4.2), else, where the portal gave none or one that is not
    /// set ([`is_set`]), the one gsettings names (gnome.md 4.3).
    pub(crate) fn accent(&self) -> Option<crate::Color> {
        self.accent_rgb
            .filter(|rgb| is_set(*rgb))
            .map(|(r, g, b)| Accent::shown_for(opaque_srgb8(r, g, b)))
            .or(self.gsettings_accent)
            .map(Accent::color)
    }
}

/// Whether the user asked for high contrast: the portal's `contrast`, or
/// gsettings' `high-contrast` where the portal gives none (GNOME < 44).
pub(crate) fn effective_high_contrast(data: &GnomePortalData) -> bool {
    data.high_contrast || data.gsettings_high_contrast == Some(true)
}

/// The caret's blink `data` states, written into `input`'s
/// `caret_blink_on`, `caret_blink_off` and `caret_blink_timeout`, each only
/// where stated.
///
/// The three keys of gsettings-desktop-schemas 51.0
/// `schemas/org.gnome.desktop.interface.gschema.xml.in:63-85` (read
/// 2026-11-14): `cursor-blink`, a boolean, default true; `cursor-blink-time`,
/// an integer within 100..=2500, default 1200, the whole blink cycle in
/// milliseconds; `cursor-blink-timeout`, an integer within 1..=2147483647,
/// default 10, the seconds after which the caret stops blinking. GTK 4.24.1
/// takes them as its settings `gtk-cursor-blink`, `gtk-cursor-blink-time`
/// and `gtk-cursor-blink-timeout` (`gtk/gtksettings.c`), and its text
/// widget's blink callback (`blink_cb`, `gtk/gtktext.c`) shows the caret
/// and stops the blink once the time-out has passed, which is the model's
/// time-out. The cycle is halved into both durations; a caret that does not
/// blink is stated whatever the cycle; a time-out past `u32::MAX`
/// milliseconds (about 49.7 days) is stated as `u32::MAX`. The settings
/// returned state the caret's fields (`caret_blink_on_ms`,
/// `caret_blink_off_ms`, `caret_blink_timeout_ms`) and nothing else.
pub(crate) fn caret_blink(data: &GnomePortalData) -> crate::SystemOverrides {
    let mut caret = crate::SystemOverrides::default();
    if let Some(time) = data.cursor_blink_time {
        let half = time.checked_div(2);
        caret.caret_blink_on_ms = half;
        caret.caret_blink_off_ms = half;
    }
    if data.cursor_blink == Some(false) {
        caret.caret_blink_off_ms = Some(0);
    }
    if let Some(seconds) = data.cursor_blink_timeout {
        caret.caret_blink_timeout_ms = Some(seconds.saturating_mul(1000));
    }
    caret
}

/// Whether on a session of `session_type` the toolkit's own scale factor
/// carries GNOME's text-scaling factor: an X11 session only.
/// gnome-settings-daemon 51.0 writes the XSETTINGS `Xft/DPI` and the
/// `Xft.dpi` resource as 96 × `text-scaling-factor` × the window scale
/// (`plugins/xsettings/gsd-xsettings-manager.c:666-668`, `:742`,
/// `:797-798`), and on X11 winit 0.30.13 takes its scale factor from that
/// DPI over 96, XSETTINGS first (`src/platform_impl/linux/x11/util/randr.rs:41-53`,
/// `:145-146`), as gpui-pre-linux 0.3.12 does from `Xft.dpi`
/// (`src/linux/x11/client.rs:2674-2681`). Each does so only while its
/// override is unset: winit's `WINIT_X11_SCALE_FACTOR` (`randr.rs:112-154`)
/// and gpui's `GPUI_X11_SCALE_FACTOR` (`client.rs:2623-2669`) set the scale
/// factor instead, and then the application owns the scale and the
/// text-scaling factor is applied nowhere. Neither crate's Wayland backend
/// reads `Xft.dpi` or XSETTINGS (only their `x11` modules do), so a native
/// Wayland client's scale factor does not carry the text-scaling factor.
pub(crate) fn toolkit_scale_carries_text_scale(session_type: Option<&str>) -> bool {
    session_type == Some("x11")
}

/// The settings of a GNOME read: what the portal answered (`None` for a
/// setting it did not give), the session type
/// ([`crate::detect::session_type`]) and the gsettings values `gsetting`
/// reads, one read per key, each parsed as the reader parses it. An empty
/// string is no value but in `button-layout`, whose schema describes it as the
/// names of the title bar's buttons on either side of a colon: an empty one
/// names none.
pub(crate) fn gnome_data(
    scheme: Option<ColorScheme>,
    accent: Option<Color>,
    contrast: Contrast,
    reduced_motion: Option<ReducedMotion>,
    session_type: Option<String>,
    mut gsetting: impl FnMut(&str, &str) -> Option<String>,
) -> GnomePortalData {
    let mut gsetting = |schema: &str, key: &str| {
        gsetting(schema, key).filter(|value| !value.is_empty() || key == "button-layout")
    };
    let flag = |value: Option<String>| value.and_then(|s| s.parse::<bool>().ok());
    // First of all: the reads share one deadline, and a slow bus that spends it costs the keys
    // after it; whoever set high contrast may not be able to read the theme without it.
    let gsettings_high_contrast = flag(gsetting(
        "org.gnome.desktop.a11y.interface",
        "high-contrast",
    ));
    let portal_dark = scheme.map(|scheme| matches!(scheme, ColorScheme::PreferDark));
    let is_dark = crate::detect::color_scheme_is_dark(portal_dark, &mut gsetting).unwrap_or(false);
    let reduce_motion = crate::detect::gnome_reduce_motion(
        reduced_motion.map(portal_reduces_motion),
        &mut gsetting,
    );
    let within = |value: Option<String>, range: std::ops::RangeInclusive<u32>| {
        value
            .and_then(|s| s.parse::<u32>().ok())
            .filter(|n| range.contains(n))
    };
    let accent_rgb = accent
        .map(|c| (c.red(), c.green(), c.blue()))
        .filter(|rgb| is_set(*rgb));
    let gsettings_accent = if accent_rgb.is_none() {
        gsetting("org.gnome.desktop.interface", "accent-color")
            .and_then(|name| Accent::named(&name))
    } else {
        None
    };
    let manual =
        gsetting("org.gnome.desktop.interface", "font-rendering").as_deref() == Some("manual");
    let font_hinting = if manual {
        gsetting("org.gnome.desktop.interface", "font-hinting").and_then(|value| hinting(&value))
    } else {
        None
    };
    GnomePortalData {
        is_dark,
        accent_rgb,
        gsettings_accent,
        high_contrast: matches!(contrast, Contrast::High),
        reduce_motion,
        font_name: gsetting("org.gnome.desktop.interface", "font-name"),
        monospace_font_name: gsetting("org.gnome.desktop.interface", "monospace-font-name"),
        font_hinting,
        text_scaling_factor: gsetting("org.gnome.desktop.interface", "text-scaling-factor")
            .and_then(|s| s.parse::<f32>().ok()),
        session_type,
        overlay_scrolling: flag(gsetting("org.gnome.desktop.interface", "overlay-scrolling")),
        cursor_blink: flag(gsetting("org.gnome.desktop.interface", "cursor-blink")),
        cursor_blink_time: within(
            gsetting("org.gnome.desktop.interface", "cursor-blink-time"),
            100..=2500,
        ),
        cursor_blink_timeout: within(
            gsetting("org.gnome.desktop.interface", "cursor-blink-timeout"),
            1..=2_147_483_647,
        ),
        icon_theme: gsetting("org.gnome.desktop.interface", "icon-theme"),
        cursor_theme: gsetting("org.gnome.desktop.interface", "cursor-theme"),
        cursor_size: within(
            gsetting("org.gnome.desktop.interface", "cursor-size"),
            1..=2_147_483_647,
        ),
        button_layout: gsetting("org.gnome.desktop.wm.preferences", "button-layout"),
        double_click: within(
            gsetting("org.gnome.desktop.peripherals.mouse", "double-click"),
            1..=2_147_483_647,
        ),
        drag_threshold: within(
            gsetting("org.gnome.desktop.peripherals.mouse", "drag-threshold"),
            0..=2_147_483_647,
        ),
        gsettings_high_contrast,
        show_status_shapes: flag(gsetting(
            "org.gnome.desktop.a11y.interface",
            "show-status-shapes",
        )),
    }
}

/// The hinting a `font-hinting` of gsettings names; `None` for another word.
fn hinting(value: &str) -> Option<FontHinting> {
    match value {
        "none" => Some(FontHinting::None),
        "slight" => Some(FontHinting::Slight),
        "medium" => Some(FontHinting::Medium),
        "full" => Some(FontHinting::Full),
        _ => None,
    }
}

/// Whether the portal's `reduced-motion` setting asks for reduced motion.
fn portal_reduces_motion(reduced_motion: ReducedMotion) -> bool {
    matches!(reduced_motion, ReducedMotion::ReducedMotion)
}

/// The portal's `reduced-motion` setting, as the GNOME reader reads it, for
/// [`crate::detect::detect_reduced_motion`]; `None` when the portal does not
/// give it within [`PORTAL_DEADLINE`].
pub(crate) async fn portal_reduce_motion() -> Option<bool> {
    with_deadline(
        async {
            let settings = ashpd::desktop::settings::Settings::new().await.ok()?;
            settings.reduced_motion().await.ok()
        },
        PORTAL_DEADLINE,
    )
    .await
    .flatten()
    .map(portal_reduces_motion)
}

/// The settings of the live GNOME desktop, as the portal reader reads them:
/// the portal's four appearance settings, each of which can fail
/// independently, all within one [`PORTAL_DEADLINE`], then the gsettings
/// keys within one [`GSETTINGS_DEADLINE`] and the session type
/// ([`gnome_data`]).
pub(crate) async fn read_gnome_data() -> GnomePortalData {
    let (scheme, accent, contrast, reduced_motion) = with_deadline(
        async {
            let settings = ashpd::desktop::settings::Settings::new().await.ok()?;
            let scheme = settings.color_scheme().await.ok();
            let accent = settings.accent_color().await.ok();
            let contrast = settings.contrast().await.unwrap_or_default();
            let reduced_motion = settings.reduced_motion().await.ok();
            Some((scheme, accent, contrast, reduced_motion))
        },
        PORTAL_DEADLINE,
    )
    .await
    .flatten()
    .unwrap_or_default();

    let start = std::time::Instant::now();
    gnome_data(
        scheme,
        accent,
        contrast,
        reduced_motion,
        crate::detect::session_type(),
        |schema, key| {
            read_gsetting(
                schema,
                key,
                GSETTINGS_DEADLINE.saturating_sub(start.elapsed()),
            )
        },
    )
}

/// The portal's accent colour (`org.freedesktop.appearance accent-color`),
/// as the KDE-with-portal readers read it: `None` where the portal does not
/// answer within [`PORTAL_DEADLINE`], gives no accent, or gives one with a
/// component outside 0..=1 ([`portal_color_to_rgba`]).
#[cfg(feature = "kde")]
pub(crate) async fn portal_accent() -> Option<crate::Color> {
    let accent = with_deadline(
        async {
            let settings = ashpd::desktop::settings::Settings::new().await.ok()?;
            settings.accent_color().await.ok()
        },
        PORTAL_DEADLINE,
    )
    .await
    .flatten()?;
    portal_color_to_rgba(&accent)
}

/// Detect which desktop portal backend is running from the session bus names.
///
/// Looks for a bus name containing `portal.desktop.kde` or
/// `portal.desktop.gnome` to infer the desktop environment when
/// `XDG_CURRENT_DESKTOP` is ambiguous or unset. A backend that owns its name
/// (running) is preferred over one that is only activatable (installed); see
/// [`choose_portal_backend`].
///
/// Returns `None` if D-Bus is unavailable, does not answer within
/// [`PORTAL_DEADLINE`], or no single portal backend is found.
pub(crate) async fn detect_portal_backend() -> Option<super::LinuxDesktop> {
    let (running, activatable) = with_deadline(
        async {
            let connection = ashpd::zbus::Connection::session().await.ok()?;
            let proxy = ashpd::zbus::fdo::DBusProxy::new(&connection).await.ok()?;
            let running = proxy.list_names().await.ok()?;
            let activatable = proxy.list_activatable_names().await.ok()?;
            Some((running, activatable))
        },
        PORTAL_DEADLINE,
    )
    .await??;

    let running: Vec<&str> = running.iter().map(|n| n.as_str()).collect();
    let activatable: Vec<&str> = activatable.iter().map(|n| n.as_str()).collect();
    choose_portal_backend(&running, &activatable)
}

/// One deadline for all the D-Bus calls of one portal read together.
///
/// zbus sets no method timeout of its own (zbus-5.19.0
/// `src/connection/builder.rs:660`, `method_timeout: None`), and ashpd's
/// shared connection is a plain `zbus::Connection::session()` (ashpd-0.13.13
/// `src/proxy.rs:36-44`), so a hung or slow-starting portal backend would
/// block `from_system` for as long as the bus lets the call wait. Ruled equal
/// to the subprocess bound the same path already gives each gsettings read.
const PORTAL_DEADLINE: std::time::Duration = crate::detect::SUBPROCESS_TIMEOUT;

/// Await `fut`, or return `None` once `deadline` has passed.
async fn with_deadline<F: std::future::Future>(
    fut: F,
    deadline: std::time::Duration,
) -> Option<F::Output> {
    let mut fut = std::pin::pin!(fut);
    let mut timer = async_io::Timer::after(deadline);
    std::future::poll_fn(|cx| {
        if let std::task::Poll::Ready(out) = fut.as_mut().poll(cx) {
            return std::task::Poll::Ready(Some(out));
        }
        if std::pin::Pin::new(&mut timer).poll(cx).is_ready() {
            return std::task::Poll::Ready(None);
        }
        std::task::Poll::Pending
    })
    .await
}

/// Pick the desktop from the portal backends among the bus's names.
///
/// A running backend (`running`, the names with an owner) decides before an
/// activatable one (`activatable`, the installed `.service` files, in no
/// order the D-Bus spec defines). When a KDE and a GNOME backend match at the
/// same level the answer is `None`, and the caller's fallback decides.
fn choose_portal_backend(running: &[&str], activatable: &[&str]) -> Option<super::LinuxDesktop> {
    fn backend_in(names: &[&str]) -> Result<Option<super::LinuxDesktop>, ()> {
        let kde = names.iter().any(|n| n.contains("portal.desktop.kde"));
        let gnome = names.iter().any(|n| n.contains("portal.desktop.gnome"));
        match (kde, gnome) {
            (true, true) => Err(()),
            (true, false) => Ok(Some(super::LinuxDesktop::Kde)),
            (false, true) => Ok(Some(super::LinuxDesktop::Gnome)),
            (false, false) => Ok(None),
        }
    }

    match backend_in(running) {
        Ok(Some(desktop)) => Some(desktop),
        Ok(None) => backend_in(activatable).ok().flatten(),
        Err(()) => None,
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    // === portal_color_to_rgba tests ===

    #[test]
    fn portal_color_valid_converts_to_rgba() {
        let color = Color::new(0.2, 0.4, 0.6);
        // Each channel times 255, rounded: 51, 102, 153.
        assert_eq!(
            portal_color_to_rgba(&color),
            Some(crate::Color::from_srgb8(51, 102, 153, 255))
        );
    }

    #[test]
    fn portal_color_out_of_range_high_returns_none() {
        let color = Color::new(1.5, 0.0, 0.0);
        assert!(portal_color_to_rgba(&color).is_none());
    }

    #[test]
    fn portal_color_out_of_range_negative_returns_none() {
        let color = Color::new(-0.1, 0.5, 0.5);
        assert!(portal_color_to_rgba(&color).is_none());
    }

    #[test]
    fn portal_color_to_rgba_boundary_zero() {
        let color = Color::new(0.0, 0.0, 0.0);
        assert_eq!(
            portal_color_to_rgba(&color),
            Some(crate::Color::from_srgb8(0, 0, 0, 255))
        );
    }

    #[test]
    fn portal_color_to_rgba_boundary_one() {
        let color = Color::new(1.0, 1.0, 1.0);
        assert_eq!(
            portal_color_to_rgba(&color),
            Some(crate::Color::from_srgb8(255, 255, 255, 255))
        );
    }

    // === gnome_data: what the portal answered, then gsettings ===

    fn no_gsettings(_schema: &str, _key: &str) -> Option<String> {
        None
    }

    /// [`gnome_data`] with the portal's scheme `scheme` and contrast
    /// `contrast`, no accent, no motion setting, no session type.
    fn data(
        scheme: Option<ColorScheme>,
        contrast: Contrast,
        gsetting: impl FnMut(&str, &str) -> Option<String>,
    ) -> GnomePortalData {
        gnome_data(scheme, None, contrast, None, None, gsetting)
    }

    #[test]
    fn the_portals_scheme_is_the_scheme() {
        let dark = |scheme| data(Some(scheme), Contrast::NoPreference, no_gsettings).is_dark;
        assert!(dark(ColorScheme::PreferDark));
        assert!(!dark(ColorScheme::PreferLight));
        assert!(!dark(ColorScheme::NoPreference), "no preference is light");
    }

    /// The settings of a read whose portal gave `accent` and whose gsettings
    /// answer `answers`, each `(schema, key, value)`.
    fn answered(accent: Option<Color>, answers: &[(&str, &str, &str)]) -> GnomePortalData {
        gnome_data(
            None,
            accent,
            Contrast::NoPreference,
            None,
            None,
            |schema, key| {
                answers
                    .iter()
                    .find(|(s, k, _)| *s == schema && *k == key)
                    .map(|(_, _, value)| (*value).to_string())
            },
        )
    }

    /// The accent is the one of libadwaita's nine for the portal's colour
    /// (gnome.md 4.2), gsettings' where the portal gives none or one out of
    /// range (4.3), and none where neither names one. Without the fallback
    /// the second and third are `None`.
    #[test]
    fn the_accent_is_the_portals_one_of_nine_then_gsettings() {
        let named = |word: &'static str| [("org.gnome.desktop.interface", "accent-color", word)];
        let purple = named("purple");
        let free = Color::new(0.2, 0.4, 0.8);
        assert_eq!(
            answered(Some(free), &purple).accent(),
            Some(Accent::Blue.color())
        );
        for unset in [None, Some(Color::new(-1.0, 0.0, 0.0))] {
            assert_eq!(
                answered(unset, &purple).accent(),
                Some(Accent::Purple.color())
            );
        }
        assert_eq!(answered(None, &named("mauve")).accent(), None);
        assert_eq!(answered(None, &[]).accent(), None);
    }

    /// `font-hinting` is the text's only where `font-rendering` is 'manual'
    /// (measured/gnome.md R1); without the condition GNOME's default session, which has both
    /// keys, would state its setting.
    #[test]
    fn the_hinting_is_read_under_manual_rendering_alone() {
        const INTERFACE: &str = "org.gnome.desktop.interface";
        let read = |rendering: &'static str, hinting: &'static str| {
            let answers = [
                (INTERFACE, "font-rendering", rendering),
                (INTERFACE, "font-hinting", hinting),
            ];
            answered(None, &answers).font_hinting
        };
        for (word, hinting) in [
            ("none", FontHinting::None),
            ("slight", FontHinting::Slight),
            ("medium", FontHinting::Medium),
            ("full", FontHinting::Full),
        ] {
            assert_eq!(read("manual", word), Some(hinting));
            assert_eq!(read("automatic", word), None);
        }
        assert_eq!(read("manual", "strong"), None);
    }

    /// The pointer's, the title bar's and the switch's settings are read from
    /// their keys, and a number that is none, or 0 where 0 says nothing, is
    /// not.
    #[test]
    fn the_pointer_the_buttons_and_the_shapes_are_read() {
        const INTERFACE: &str = "org.gnome.desktop.interface";
        const MOUSE: &str = "org.gnome.desktop.peripherals.mouse";
        let read = answered(
            None,
            &[
                (INTERFACE, "cursor-theme", "Adwaita"),
                (INTERFACE, "cursor-size", "48"),
                (
                    "org.gnome.desktop.wm.preferences",
                    "button-layout",
                    "appmenu:close",
                ),
                (MOUSE, "double-click", "600"),
                (MOUSE, "drag-threshold", "0"),
                (
                    "org.gnome.desktop.a11y.interface",
                    "show-status-shapes",
                    "true",
                ),
            ],
        );
        assert_eq!(read.cursor_theme.as_deref(), Some("Adwaita"));
        assert_eq!(read.cursor_size, Some(48));
        assert_eq!(read.button_layout.as_deref(), Some("appmenu:close"));
        assert_eq!(read.double_click, Some(600));
        assert_eq!(read.drag_threshold, Some(0));
        assert_eq!(read.show_status_shapes, Some(true));
        let bad = answered(
            None,
            &[
                (INTERFACE, "cursor-size", "0"),
                (MOUSE, "double-click", "fast"),
                (MOUSE, "drag-threshold", "-1"),
            ],
        );
        assert_eq!(
            (bad.cursor_size, bad.double_click, bad.drag_threshold),
            (None, None, None)
        );
    }

    #[test]
    fn high_contrast_is_the_portals_then_gsettings() {
        let high = |contrast, gsetting: fn(&str, &str) -> Option<String>| {
            effective_high_contrast(&data(Some(ColorScheme::NoPreference), contrast, gsetting))
        };
        assert!(high(Contrast::High, no_gsettings));
        assert!(!high(Contrast::NoPreference, no_gsettings));
        // Without the portal's high contrast the reader reads gsettings'
        // `org.gnome.desktop.a11y.interface high-contrast`, and only that key.
        let high_contrast = |schema: &str, key: &str| {
            (schema == "org.gnome.desktop.a11y.interface" && key == "high-contrast")
                .then(|| "true".to_string())
        };
        assert!(high(Contrast::NoPreference, high_contrast));
    }

    // === colour scheme without the portal's, one read per key (M4-27, M4-55) ===

    fn gsettings_color_scheme(value: &'static str) -> impl FnMut(&str, &str) -> Option<String> {
        move |_schema, key| (key == "color-scheme").then(|| value.to_string())
    }

    #[test]
    fn no_portal_scheme_reads_gsettings_color_scheme() {
        let dark =
            |value| data(None, Contrast::NoPreference, gsettings_color_scheme(value)).is_dark;
        assert!(dark("prefer-dark"));
        assert!(!dark("default"));
    }

    #[test]
    fn portal_scheme_wins_over_gsettings() {
        let read = data(
            Some(ColorScheme::PreferLight),
            Contrast::NoPreference,
            gsettings_color_scheme("prefer-dark"),
        );
        assert!(!read.is_dark);
    }

    #[test]
    fn one_gsettings_read_per_key() {
        for (scheme, reads) in [(None, 20), (Some(ColorScheme::PreferDark), 19)] {
            let mut keys = Vec::new();
            let read = data(scheme, Contrast::NoPreference, |schema, key| {
                keys.push(format!("{schema} {key}"));
                match key {
                    "icon-theme" => Some("Papirus".to_string()),
                    "font-rendering" => Some("manual".to_string()),
                    _ => None,
                }
            });
            assert_eq!(keys.len(), reads, "{keys:?}");
            keys.sort();
            keys.dedup();
            assert_eq!(keys.len(), reads, "a key read twice");
            assert_eq!(read.icon_theme.as_deref(), Some("Papirus"));
        }
    }

    /// An empty `button-layout` is one that names no button, where any other
    /// empty string says nothing. Dropped like those, it gives the preset's
    /// close button to a user who has none.
    #[test]
    fn an_empty_button_layout_is_a_value_and_no_other_empty_string_is() {
        let read = data(None, Contrast::NoPreference, |_, _| Some(String::new()));
        assert_eq!(read.button_layout.as_deref(), Some(""));
        assert_eq!(read.font_name, None);
        assert_eq!(read.icon_theme, None);
        assert_eq!(read.cursor_theme, None);
    }

    /// The reads share one deadline: a bus so slow that the first key spends
    /// it still gives high contrast. With that key read later the theme would
    /// be the normal one.
    #[test]
    fn high_contrast_is_read_before_the_deadline_is_spent() {
        let mut reads = 0_u32;
        let read = data(None, Contrast::NoPreference, |_, key| {
            reads += 1;
            (reads == 1 && key == "high-contrast").then(|| "true".to_string())
        });
        assert!(effective_high_contrast(&read));
    }

    /// Reduced motion is the portal's, else gsettings' `enable-animations`
    /// (`false` is reduced motion), as [`crate::detect::detect_reduced_motion`]
    /// reads it on GNOME.
    #[test]
    fn reduce_motion_is_the_portal_then_gsettings() {
        let animations_off =
            |_: &str, key: &str| (key == "enable-animations").then(|| "false".to_string());
        let read = |portal| {
            gnome_data(
                None,
                None,
                Contrast::NoPreference,
                portal,
                None,
                animations_off,
            )
            .reduce_motion
        };
        assert_eq!(read(None), Some(true));
        assert_eq!(read(Some(ReducedMotion::NoPreference)), Some(false));
        assert_eq!(read(Some(ReducedMotion::ReducedMotion)), Some(true));
    }

    /// The settings carry the session type they are given, which decides
    /// the X11 rule ([`toolkit_scale_carries_text_scale`]).
    #[test]
    fn the_session_type_given_is_carried_to_the_x11_rule() {
        let carried = |session_type: Option<&str>| {
            let read = gnome_data(
                None,
                None,
                Contrast::NoPreference,
                None,
                session_type.map(str::to_string),
                no_gsettings,
            );
            toolkit_scale_carries_text_scale(read.session_type.as_deref())
        };
        assert!(carried(Some("x11")));
        assert!(!carried(Some("wayland")));
        assert!(!carried(None));
    }

    /// The settings read from gsettings that answer the `cursor-blink*` keys
    /// of `org.gnome.desktop.interface` as `answers` gives, and nothing else.
    fn blink_reader(answers: &[(&str, &str)]) -> GnomePortalData {
        gnome_data(
            None,
            None,
            Contrast::NoPreference,
            None,
            None,
            |schema, key| {
                answers
                    .iter()
                    .find(|(k, _)| schema == "org.gnome.desktop.interface" && *k == key)
                    .map(|(_, value)| (*value).to_string())
            },
        )
    }

    /// The caret's `(caret_blink_on_ms, caret_blink_off_ms,
    /// caret_blink_timeout_ms)` [`caret_blink`] states for `answers`
    /// ([`blink_reader`]).
    fn blink_read(answers: &[(&str, &str)]) -> (Option<u32>, Option<u32>, Option<u32>) {
        let caret = caret_blink(&blink_reader(answers));
        (
            caret.caret_blink_on_ms,
            caret.caret_blink_off_ms,
            caret.caret_blink_timeout_ms,
        )
    }

    #[test]
    fn the_blink_time_is_halved_into_both_durations() {
        assert_eq!(
            blink_read(&[("cursor-blink-time", "1000")]),
            (Some(500), Some(500), None)
        );
        assert_eq!(
            blink_read(&[("cursor-blink-time", "1201")]),
            (Some(600), Some(600), None)
        );
    }

    #[test]
    fn cursor_blink_off_states_no_blink() {
        assert_eq!(
            blink_read(&[("cursor-blink", "false"), ("cursor-blink-time", "1000")]),
            (Some(500), Some(0), None)
        );
        assert_eq!(
            blink_read(&[("cursor-blink", "false")]),
            (None, Some(0), None)
        );
    }

    #[test]
    fn the_time_out_is_read_in_milliseconds() {
        for (seconds, ms) in [
            ("10", 10_000),
            ("4294967", 4_294_967_000),
            ("4294968", u32::MAX),
            ("2147483647", u32::MAX),
        ] {
            assert_eq!(
                blink_read(&[("cursor-blink-timeout", seconds)]),
                (None, None, Some(ms)),
                "{seconds}"
            );
        }
    }

    #[test]
    fn a_malformed_blink_setting_keeps_the_presets() {
        for answers in [
            [("cursor-blink-time", "99")],
            [("cursor-blink-time", "2501")],
            [("cursor-blink-time", "fast")],
            [("cursor-blink-timeout", "0")],
            [("cursor-blink-timeout", "-5")],
            [("cursor-blink", "maybe")],
        ] {
            assert_eq!(blink_read(&answers), (None, None, None), "{answers:?}");
        }
    }

    #[test]
    fn a_spent_deadline_reads_nothing() {
        assert_eq!(
            read_gsetting(
                "org.gnome.desktop.interface",
                "font-name",
                std::time::Duration::ZERO
            ),
            None
        );
    }

    // === portal deadline and backend choice (M4-26, M4-28) ===

    const KDE_BACKEND: &str = "org.freedesktop.impl.portal.desktop.kde";
    const GNOME_BACKEND: &str = "org.freedesktop.impl.portal.desktop.gnome";

    #[test]
    fn portal_backend_running_preferred_over_activatable() {
        assert_eq!(
            choose_portal_backend(&[KDE_BACKEND], &[GNOME_BACKEND, KDE_BACKEND]),
            Some(crate::LinuxDesktop::Kde)
        );
    }

    #[test]
    fn portal_backend_both_running_is_none() {
        assert_eq!(
            choose_portal_backend(&[GNOME_BACKEND, KDE_BACKEND], &[GNOME_BACKEND, KDE_BACKEND]),
            None
        );
    }

    #[test]
    fn portal_backend_only_activatable_gnome() {
        assert_eq!(
            choose_portal_backend(&["org.freedesktop.DBus"], &[GNOME_BACKEND]),
            Some(crate::LinuxDesktop::Gnome)
        );
    }

    #[test]
    fn portal_backend_both_activatable_none_running_is_none() {
        assert_eq!(
            choose_portal_backend(&[], &[KDE_BACKEND, GNOME_BACKEND]),
            None
        );
        assert_eq!(choose_portal_backend(&[], &[]), None);
    }

    #[test]
    fn deadline_ends_a_future_that_never_completes() {
        let deadline = std::time::Duration::from_millis(100);
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let start = std::time::Instant::now();
            let out = pollster::block_on(with_deadline(std::future::pending::<()>(), deadline));
            let _ = tx.send((out, start.elapsed()));
        });
        let (out, elapsed) = rx
            .recv_timeout(std::time::Duration::from_secs(5))
            .expect("with_deadline did not return within 5 s");
        assert_eq!(out, None);
        assert!(elapsed >= deadline, "returned after {elapsed:?}");
    }

    #[test]
    fn deadline_passes_a_ready_value_through() {
        let out = pollster::block_on(with_deadline(
            std::future::ready(7),
            std::time::Duration::from_secs(5),
        ));
        assert_eq!(out, Some(7));
    }
}
