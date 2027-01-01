//! The GNOME reader (spec §8, "The GNOME part"): [`read`] reads what the
//! 0.7.2 reader reads, but the title bar's font, and since 0.8.4 the text's
//! hinting, the pointer's theme and size, the title bar's buttons, the
//! mouse's settings and the switch's marks, through its own reading function
//! (`gnome::read_gnome_data`: the XDG portal and gsettings); the rest of this
//! module takes the settings of such a read ([`GnomePortalData`], as 0.7.2's
//! `build_gnome_spec_pure` takes them), each as read and parsed by the 0.7.2
//! reader's functions, but the fonts by the clean-room Pango parser
//! ([`pango_font_description`]) (plan, Appendix B). Nothing but [`read`] reads
//! D-Bus or gsettings, and nothing is derived for a widget: what the 0.7.2
//! reader derives from these settings the `adwaita` builder derives.

use std::sync::Arc;

use super::pango_font_description::{PangoDescription, pango_font_description};
use super::{DiagnosticEntry, OsFont, SystemOverrides, SystemSnapshot};
use crate::error::Error;
use crate::gnome::{GnomePortalData, caret_blink, effective_high_contrast};
use crate::preset::Preset;
use crate::query::{Contrast, MotionPreference, Scheme, ThemeContext};
use crate::style::{FontSize, FontStyle};
use crate::typography::{Antialiasing, TextRendering};
use crate::window::{CaptionButtonKind, CaptionLayout};

/// The theme's name, as the 0.7.2 reader names it (`gnome::build_gnome_spec_pure`).
const THEME_NAME: &str = "GNOME";

/// The source a diagnostic of this reader names.
const SOURCE: &str = "portal";

/// A Pango size's units per point, or per pixel where the size is absolute:
/// the parser's `size` is in 1/1024 of either
/// ([`PangoDescription::size`]).
const PANGO_UNITS: f64 = 1024.0;

/// The GNOME system's settings, read as 0.7.2's `GnomeReader` reads them
/// (`gnome::read_gnome_data`: a setting the portal does not give within its
/// deadline is gsettings', and what neither gives is not stated), as
/// [`snapshot_from_gnome_data`] takes them. No read fails.
pub(crate) fn read() -> Result<SystemSnapshot, Error> {
    Ok(snapshot_from_gnome_data(&pollster::block_on(
        crate::gnome::read_gnome_data(),
    )))
}

/// The snapshot of the settings `data` states: the `adwaita` preset,
/// [`context_from_gnome_data`] and [`overrides_from_gnome_data`], with a
/// diagnostic where the text scale is not carried.
pub(crate) fn snapshot_from_gnome_data(data: &GnomePortalData) -> SystemSnapshot {
    let (context, diagnostic) = context_from_gnome_data(data);
    let mut overrides = overrides_from_gnome_data(data);
    overrides.diagnostics.extend(diagnostic);
    SystemSnapshot::new(Preset::Adwaita, context, overrides)
}

/// The context the system is in by the settings `data` states (spec §8,
/// "The GNOME part", *Context*): the scheme read; `Contrast::High` where the
/// portal's `contrast` is high or gsettings' `high-contrast` true
/// (`gnome::effective_high_contrast`); `MotionPreference::Reduced` where the
/// portal's `reduced-motion`, else gsettings' `enable-animations`, asks for
/// it; the text scale `text-scaling-factor`, which is the X11 font size's too
/// ([`ThemeContext::x11_font_text_scale`]). A factor that is not a finite
/// number above 0 is not carried: the text scale stays 1.0, and the
/// diagnostic returned says so. Every other field is the default, as the
/// 0.7.2 reader leaves `reduce_transparency`.
///
/// The X11 font size holds the factor because gnome-settings-daemon 51.0
/// writes the XSETTINGS `Xft/DPI` and the `Xft.dpi` resource as 96 ×
/// `text-scaling-factor` × the window scale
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
pub(crate) fn context_from_gnome_data(
    data: &GnomePortalData,
) -> (ThemeContext, Option<DiagnosticEntry>) {
    let mut context = ThemeContext::default().with_scheme(scheme(data));
    if effective_high_contrast(data) {
        context.contrast = Contrast::High;
    }
    if data.reduce_motion == Some(true) {
        context.motion = MotionPreference::Reduced;
    }
    let mut diagnostic = None;
    match data.text_scaling_factor {
        Some(factor) if factor.is_finite() && factor > 0.0 => {
            context = context.with_text_scale(factor);
            context.x11_font_text_scale = Some(context.text_scale);
        }
        Some(factor) => {
            diagnostic = Some(DiagnosticEntry::new(
                SOURCE,
                format!(
                    "text-scaling-factor {factor} is not a finite number above 0; the text scale stays 1.0"
                ),
            ));
        }
        None => {}
    }
    (context, diagnostic)
}

/// The settings `data` states (spec §8, "The GNOME part", *Settings*), each
/// `Some` only where read and parsed, except the three the 0.7.2 reader
/// always sets: `scheme`, `theme_name` ([`THEME_NAME`]) and `font_dpi` (96).
/// The reader makes no entry of `color_schemes`; `icon_sizes` stays `None`,
/// and so does `title_bar_font`: libadwaita's header bar sets its title in
/// the UI font, bold (gnome.md 4.1), as the preset does.
pub(crate) fn overrides_from_gnome_data(data: &GnomePortalData) -> SystemOverrides {
    SystemOverrides {
        scheme: Some(scheme(data)),
        theme_name: Some(Arc::from(THEME_NAME)),
        accent: data.accent(),
        ui_font: font(data.font_name.as_deref()),
        monospace_font: font(data.monospace_font_name.as_deref()),
        font_dpi: Some(crate::detect::LINUX_FONT_DPI),
        // grey whatever the hinting (measured/gnome.md R1)
        text_rendering: data.font_hinting.map(|hinting| {
            TextRendering::new(
                Some(Antialiasing::Grayscale),
                Some(hinting),
                None,
                None,
                None,
            )
        }),
        icon_theme: data.icon_theme.as_deref().map(Arc::from),
        cursor_theme: data.cursor_theme.as_deref().map(Arc::from),
        cursor_size_px: data.cursor_size.map(|size| size as f32),
        double_click_ms: data.double_click,
        drag_threshold_px: data.drag_threshold.map(|distance| distance as f32),
        switch_state_glyphs: data.show_status_shapes,
        caption_layout: data.button_layout.as_deref().map(caption_layout),
        overlay_scrollbars: data.overlay_scrolling,
        ..caret_blink(data)
    }
}

/// The title bar's buttons of a `button-layout` `value`: the names before
/// the colon at the leading end and those after it at the trailing one, each
/// list parted by commas; a name that is no caption button of the model, as
/// `appmenu` or `spacer`, is passed over.
fn caption_layout(value: &str) -> CaptionLayout {
    let kinds = |names: &str| -> Arc<[CaptionButtonKind]> {
        names
            .split(',')
            .filter_map(|name| match name.trim() {
                "close" => Some(CaptionButtonKind::Close),
                "minimize" => Some(CaptionButtonKind::Minimize),
                "maximize" => Some(CaptionButtonKind::Maximize),
                _ => None,
            })
            .collect()
    };
    let (leading, trailing) = value.split_once(':').unwrap_or((value, ""));
    CaptionLayout::new(kinds(leading), kinds(trailing))
}

/// The scheme of `data`: dark where the portal's, else gsettings',
/// `color-scheme` prefers dark, else light (`detect::color_scheme_is_dark`,
/// read by `gnome::gnome_data`).
fn scheme(data: &GnomePortalData) -> Scheme {
    if data.is_dark {
        Scheme::Dark
    } else {
        Scheme::Light
    }
}

/// The font of a GNOME font string `value`, as Pango reads it
/// ([`pango_font_description`], [`font_of`]).
pub(crate) fn font(value: Option<&str>) -> Option<OsFont> {
    font_of(&pango_font_description(value?))
}

/// The font of a Pango description: the family list's first entry that is
/// not empty (the font holds one name, where Pango keeps the list for
/// fontconfig); the size above 0 in Pango's units ([`PANGO_UNITS`]),
/// `FontSize::Px` where absolute, else `FontSize::Pt`; the weight bounded to
/// CSS 100..=900, as 0.7.2's resolution bounds a font's (`check_font`); the
/// style (`PangoStyle`: 0 normal, 1 oblique, 2 italic; any other `style=N`
/// value `None`). `None` where the description has no family or no size
/// above 0: it names no font, so the preset's stays, as 0.7.2's
/// `gnome::parse_gnome_font_to_fontspec` returns none for it.
fn font_of(desc: &PangoDescription) -> Option<OsFont> {
    let family = desc
        .family
        .as_deref()?
        .split(',')
        .find(|entry| !entry.is_empty())?;
    let units = desc
        .size
        .map(|size| (f64::from(size) / PANGO_UNITS) as f32)
        .filter(|size| *size > 0.0)?;
    Some(OsFont {
        family: Some(Arc::from(family)),
        size: Some(if desc.absolute {
            FontSize::Px(units)
        } else {
            FontSize::Pt(units)
        }),
        weight: u16::try_from(desc.weight.clamp(100, 900)).ok(),
        style: match desc.style {
            0 => Some(FontStyle::Normal),
            1 => Some(FontStyle::Oblique),
            2 => Some(FontStyle::Italic),
            _ => None,
        },
        width: None,
        line_metrics: None,
        bold_line_metrics: None,
    })
}

#[cfg(test)]
mod tests;
