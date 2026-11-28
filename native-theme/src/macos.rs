//! macOS theme reader: reads semantic NSColor values with P3-to-sRGB conversion,
//! resolves both light and dark appearance variants via NSAppearance, reads
//! system/monospace/per-widget fonts via NSFont, the scroll bar style and its
//! width, and accessibility flags.
//!
//! # Sources
//!
//! What the reader reads that the user's settings change; the watcher
//! observes each through the notification that reports it:
//!
//! - `AppleInterfaceStyle`: light or dark, the global user default.
//! - `NSColor`: the semantic colours, the accent and highlight colours among
//!   them, read under both appearances.
//! - `NSScroller.preferredScrollerStyle`: overlay scroll bars, and the groove
//!   width AppKit gives that style.
//! - `NSWorkspace.accessibilityDisplayOptions`: reduce motion, increase
//!   contrast and reduce transparency.
//!
//! # Sources not watched
//!
//! - `NSFont`: the system, monospaced, menu, tool-tip and title-bar fonts,
//!   which System Settings has no setting for.

// Objective-C FFI via objc2 -- no safe alternative
#![allow(unsafe_code)]

#[cfg(all(target_os = "macos", feature = "macos"))]
use block2::RcBlock;
#[cfg(all(target_os = "macos", feature = "macos"))]
use objc2_app_kit::{
    NSAppearance, NSColor, NSColorSpace, NSControlSize, NSFont, NSFontTraitsAttribute,
    NSFontWeightRegular, NSFontWeightTrait, NSScroller, NSScrollerStyle, NSWorkspace,
};
#[cfg(all(target_os = "macos", feature = "macos"))]
use objc2_foundation::{NSDictionary, NSNumber, NSProcessInfo, NSString};

/// Convert an NSColor to sRGB and extract RGBA components.
///
/// Converts the color to the sRGB color space via `colorUsingColorSpace`,
/// handling P3-to-sRGB conversion automatically. Returns `None` if the
/// color cannot be converted (e.g., pattern colors).
#[cfg(all(target_os = "macos", feature = "macos"))]
fn nscolor_to_rgba(color: &NSColor, srgb: &NSColorSpace) -> Option<crate::next::Color> {
    let srgb_color = color.colorUsingColorSpace(srgb)?;
    let r = srgb_color.redComponent() as f32;
    let g = srgb_color.greenComponent() as f32;
    let b = srgb_color.blueComponent() as f32;
    let a = srgb_color.alphaComponent() as f32;
    // Each channel rounded to 8 bits, as 0.7.2's `Rgba::from_f32` read it.
    let [r, g, b, a] = crate::next::Color::new(r, g, b, a).to_srgb8();
    Some(crate::next::Color::from_srgb8(r, g, b, a))
}

/// The first macOS major version with `NSColor.textInsertionPointColor`
/// ("introducedAt": "14.0" in Apple's documentation;
/// docs/platform-facts.md:1209). Below it the selector does not exist, so
/// the reader does not send it and the preset's caret stands.
const TEXT_INSERTION_POINT_MAJOR: u32 = 14;

/// Whether `version` has `NSColor.textInsertionPointColor`; the version is
/// `os_version`'s, the one the generation table reads.
#[cfg_attr(not(all(target_os = "macos", feature = "macos")), allow(dead_code))]
fn has_text_insertion_point_color(version: crate::detect::OsVersion) -> bool {
    version.major >= TEXT_INSERTION_POINT_MAJOR
}

/// The semantic `NSColor`s read under one appearance, each converted by
/// `nscolor_to_rgba` (`None` where AppKit cannot convert it): what the 0.8.0
/// reader carries as that appearance's entry of `color_schemes`
/// (`next::reader::macos`).
#[cfg_attr(not(all(target_os = "macos", feature = "macos")), allow(dead_code))]
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct AppearanceColors {
    /// `labelColor`.
    pub(crate) label: Option<crate::next::Color>,
    /// `controlAccentColor`.
    pub(crate) control_accent: Option<crate::next::Color>,
    /// `windowBackgroundColor`.
    pub(crate) window_background: Option<crate::next::Color>,
    /// `controlBackgroundColor`.
    pub(crate) control_background: Option<crate::next::Color>,
    /// `separatorColor`.
    pub(crate) separator: Option<crate::next::Color>,
    /// `secondaryLabelColor`.
    pub(crate) secondary_label: Option<crate::next::Color>,
    /// `alternateSelectedControlTextColor`.
    pub(crate) alternate_selected_control_text: Option<crate::next::Color>,
    /// `systemRedColor`.
    pub(crate) system_red: Option<crate::next::Color>,
    /// `systemOrangeColor`.
    pub(crate) system_orange: Option<crate::next::Color>,
    /// `systemGreenColor`.
    pub(crate) system_green: Option<crate::next::Color>,
    /// `systemBlueColor`.
    pub(crate) system_blue: Option<crate::next::Color>,
    /// `selectedContentBackgroundColor`.
    pub(crate) selected_content_background: Option<crate::next::Color>,
    /// `unemphasizedSelectedContentBackgroundColor`.
    pub(crate) unemphasized_selected_content_background: Option<crate::next::Color>,
    /// `selectedTextBackgroundColor`.
    pub(crate) selected_text_background: Option<crate::next::Color>,
    /// `selectedTextColor`.
    pub(crate) selected_text: Option<crate::next::Color>,
    /// `linkColor`.
    pub(crate) link: Option<crate::next::Color>,
    /// `keyboardFocusIndicatorColor`.
    pub(crate) keyboard_focus_indicator: Option<crate::next::Color>,
    /// `disabledControlTextColor`.
    pub(crate) disabled_control_text: Option<crate::next::Color>,
    /// `placeholderTextColor`.
    pub(crate) placeholder_text: Option<crate::next::Color>,
    /// `textInsertionPointColor`, read on macOS 14 and later only
    /// ([`has_text_insertion_point_color`]).
    pub(crate) text_insertion_point: Option<crate::next::Color>,
    /// `alternatingContentBackgroundColors[1]` (index 0 is the normal
    /// background), where the array has two colours.
    pub(crate) alternate_row: Option<crate::next::Color>,
    /// `headerTextColor`.
    pub(crate) header_text: Option<crate::next::Color>,
    /// `gridColor`.
    pub(crate) grid: Option<crate::next::Color>,
    /// `windowFrameTextColor`.
    pub(crate) window_frame_text: Option<crate::next::Color>,
}

/// Read all semantic NSColor values for the current appearance context.
///
/// Must be called within an `NSAppearance::performAsCurrentDrawingAppearance`
/// block so that dynamic colors resolve to the correct appearance.
#[cfg(all(target_os = "macos", feature = "macos"))]
fn read_appearance_colors() -> AppearanceColors {
    let srgb = NSColorSpace::sRGBColorSpace();

    // Bind all NSColor temporaries before borrowing them.
    let label_c = NSColor::labelColor();
    let control_accent = NSColor::controlAccentColor();
    let window_bg = NSColor::windowBackgroundColor();
    let control_bg = NSColor::controlBackgroundColor();
    let separator_c = NSColor::separatorColor();
    let secondary_label = NSColor::secondaryLabelColor();
    let alt_sel_text = NSColor::alternateSelectedControlTextColor();
    let system_red = NSColor::systemRedColor();
    let system_orange = NSColor::systemOrangeColor();
    let system_green = NSColor::systemGreenColor();
    let system_blue = NSColor::systemBlueColor();
    let sel_content_bg = NSColor::selectedContentBackgroundColor();
    let sel_text = NSColor::selectedTextColor();
    let sel_text_bg = NSColor::selectedTextBackgroundColor();
    let link_c = NSColor::linkColor();
    let focus_c = NSColor::keyboardFocusIndicatorColor();
    let disabled_text = NSColor::disabledControlTextColor();

    // Additional per-widget color bindings (MACOS-03).
    let placeholder_c = NSColor::placeholderTextColor();
    // platform-facts.md:1209 (§2.4): the insertion point's own colour, on
    // macOS 14 and later only.
    let insertion_point_c =
        has_text_insertion_point_color(os_version()).then(NSColor::textInsertionPointColor);
    let unemph_sel_bg = NSColor::unemphasizedSelectedContentBackgroundColor();
    let alt_bg_colors = NSColor::alternatingContentBackgroundColors();
    let header_text_c = NSColor::headerTextColor();
    let grid_c = NSColor::gridColor();
    let frame_text_c = NSColor::windowFrameTextColor();

    // Alternate row: index 1 of alternatingContentBackgroundColors (index 0 is normal).
    let alternate_row = if alt_bg_colors.count() >= 2 {
        nscolor_to_rgba(&alt_bg_colors.objectAtIndex(1), &srgb)
    } else {
        None
    };

    AppearanceColors {
        label: nscolor_to_rgba(&label_c, &srgb),
        control_accent: nscolor_to_rgba(&control_accent, &srgb),
        window_background: nscolor_to_rgba(&window_bg, &srgb),
        control_background: nscolor_to_rgba(&control_bg, &srgb),
        separator: nscolor_to_rgba(&separator_c, &srgb),
        secondary_label: nscolor_to_rgba(&secondary_label, &srgb),
        alternate_selected_control_text: nscolor_to_rgba(&alt_sel_text, &srgb),
        system_red: nscolor_to_rgba(&system_red, &srgb),
        system_orange: nscolor_to_rgba(&system_orange, &srgb),
        system_green: nscolor_to_rgba(&system_green, &srgb),
        system_blue: nscolor_to_rgba(&system_blue, &srgb),
        selected_content_background: nscolor_to_rgba(&sel_content_bg, &srgb),
        unemphasized_selected_content_background: nscolor_to_rgba(&unemph_sel_bg, &srgb),
        selected_text_background: nscolor_to_rgba(&sel_text_bg, &srgb),
        selected_text: nscolor_to_rgba(&sel_text, &srgb),
        link: nscolor_to_rgba(&link_c, &srgb),
        keyboard_focus_indicator: nscolor_to_rgba(&focus_c, &srgb),
        disabled_control_text: nscolor_to_rgba(&disabled_text, &srgb),
        placeholder_text: nscolor_to_rgba(&placeholder_c, &srgb),
        text_insertion_point: insertion_point_c
            .as_ref()
            .and_then(|c| nscolor_to_rgba(c, &srgb)),
        alternate_row,
        header_text: nscolor_to_rgba(&header_text_c, &srgb),
        grid: nscolor_to_rgba(&grid_c, &srgb),
        window_frame_text: nscolor_to_rgba(&frame_text_c, &srgb),
    }
}

/// Read one appearance's colours: [`read_appearance_colors`] inside
/// `performAsCurrentDrawingAppearance`, so that dynamic colours resolve to
/// `appearance`.
#[cfg(all(target_os = "macos", feature = "macos"))]
fn read_variant(appearance: &NSAppearance) -> AppearanceColors {
    let data = std::cell::Cell::new(None);
    {
        let block = RcBlock::new(|| data.set(Some(read_appearance_colors())));
        appearance.performAsCurrentDrawingAppearance(&block);
    }
    data.into_inner().unwrap_or_default()
}

/// The scroll bar for the user's scroller style: `overlay` (else legacy)
/// and the groove width AppKit gives that style, `width_for(overlay)`.
/// The width differs per style and macOS version: legacy 15 and overlay 16
/// on macOS 14.8.9, 17 for both on macOS 26 (docs/platform-facts.md:1307).
#[cfg_attr(not(all(target_os = "macos", feature = "macos")), allow(dead_code))]
fn scrollbar_for_style(overlay: bool, width_for: impl Fn(bool) -> f64) -> Scrollbar {
    Scrollbar {
        groove_width: width_for(overlay) as f32,
        overlay_mode: overlay,
    }
}

/// The scroll bar the reader reads ([`scrollbar_for_style`]).
#[cfg_attr(not(all(target_os = "macos", feature = "macos")), allow(dead_code))]
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Scrollbar {
    /// The groove width AppKit gives the user's scroller style, in points.
    pub(crate) groove_width: f32,
    /// Whether the user's scroller style is overlay (else legacy).
    pub(crate) overlay_mode: bool,
}

/// Read the scroll bar from `NSScroller.preferredScrollerStyle` and
/// `scrollerWidth(for: .regular, scrollerStyle:)` for that style.
/// Requires main thread (MainThreadMarker).
#[cfg(all(target_os = "macos", feature = "macos"))]
fn read_scrollbar(mtm: objc2::MainThreadMarker) -> Scrollbar {
    let overlay = NSScroller::preferredScrollerStyle(mtm) == NSScrollerStyle::Overlay;
    scrollbar_for_style(overlay, |overlay| {
        let style = if overlay {
            NSScrollerStyle::Overlay
        } else {
            NSScrollerStyle::Legacy
        };
        NSScroller::scrollerWidthForControlSize_scrollerStyle(NSControlSize::Regular, style, mtm)
    })
}

/// The running macOS version, from `NSProcessInfo.operatingSystemVersion`
/// (a safe binding in objc2-foundation 0.3.2), for the generation table.
/// AppKit's components are never negative; one that were would read as 0, and
/// a version of 0.0.0 gets `macos-monterey` with `VersionMatch::PresetNewer`.
/// Early macOS 26 betas reported 16 here to a binary built against the macOS
/// 15 SDK; `detect::generation::MACOS_GENERATIONS` gives the sources and the mapping.
#[cfg(all(target_os = "macos", feature = "macos"))]
pub(crate) fn os_version() -> crate::detect::OsVersion {
    let v = NSProcessInfo::processInfo().operatingSystemVersion();
    let part = |n: isize| u32::try_from(n).unwrap_or_default();
    crate::detect::OsVersion::new(
        part(v.majorVersion),
        part(v.minorVersion),
        part(v.patchVersion),
    )
}

/// Whether the user asks for reduced motion
/// (`NSWorkspace.accessibilityDisplayShouldReduceMotion`), as the reader
/// reads it, for [`crate::detect::detect_reduced_motion`].
#[cfg(all(target_os = "macos", feature = "macos"))]
pub(crate) fn reduce_motion() -> bool {
    NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceMotion()
}

/// Read accessibility flags from NSWorkspace.
///
/// Returns (reduce_motion, high_contrast, reduce_transparency). No text-scaling
/// factor: macOS's accessibility text size affects only a few Apple apps, and
/// `preferredFont(forTextStyle:)` still returns fixed sizes
/// (docs/platform-facts.md:1127), so the fonts the reader reads already carry
/// whatever size the system gives them.
#[cfg(all(target_os = "macos", feature = "macos"))]
fn read_accessibility() -> (Option<bool>, Option<bool>, Option<bool>) {
    let workspace = NSWorkspace::sharedWorkspace();
    (
        Some(reduce_motion()),
        Some(workspace.accessibilityDisplayShouldIncreaseContrast()),
        Some(workspace.accessibilityDisplayShouldReduceTransparency()),
    )
}

/// Map an AppKit font weight (-1.0..1.0) to the nearest CSS weight (100..900).
///
/// Uses the standard AppKit-to-CSS mapping thresholds. Returns `None` if the
/// font descriptor's traits dictionary does not contain the weight key.
#[cfg(all(target_os = "macos", feature = "macos"))]
fn nsfont_weight_to_css(font: &NSFont) -> Option<u16> {
    // SAFETY: the two keys are AppKit's own NSString statics, declared in
    // `extern` blocks; reading them is an FFI read of a constant.
    let (traits_key, weight_key): (&NSString, &NSString) =
        unsafe { (NSFontTraitsAttribute, NSFontWeightTrait) };
    let traits_obj = font.fontDescriptor().objectForKey(traits_key)?;
    let w = traits_obj
        .downcast_ref::<NSDictionary>()?
        .objectForKey(weight_key)?
        .downcast_ref::<NSNumber>()?
        .doubleValue();

    // Map AppKit weight range to CSS weight buckets.
    let css = if w <= -0.75 {
        100
    } else if w <= -0.35 {
        200
    } else if w <= -0.1 {
        300
    } else if w <= 0.1 {
        400
    } else if w <= 0.27 {
        500
    } else if w <= 0.35 {
        600
    } else if w <= 0.5 {
        700
    } else if w <= 0.6 {
        800
    } else {
        900
    };
    Some(css)
}

/// The system font of an NSFont: its family, its size in points, its weight
/// by the reader's buckets of AppKit's weight ([`nsfont_weight_to_css`]),
/// and no style or width.
#[cfg(all(target_os = "macos", feature = "macos"))]
fn fontspec_from_nsfont(font: &NSFont) -> crate::next::OsFont {
    crate::next::OsFont::new(
        font.familyName()
            .map(|n| std::sync::Arc::from(n.to_string())),
        Some(crate::next::FontSize::Pt(font.pointSize() as f32)),
        nsfont_weight_to_css(font),
        None,
        None,
    )
}

/// Read system and monospace font information via NSFont.
///
/// Fonts are appearance-independent, so this only needs to be called once
/// (not per-appearance). Includes CSS weight extraction from the font descriptor.
#[cfg(all(target_os = "macos", feature = "macos"))]
fn read_fonts() -> (crate::next::OsFont, crate::next::OsFont) {
    let system_size = NSFont::systemFontSize();
    let system_font = NSFont::systemFontOfSize(system_size);
    // SAFETY: `NSFontWeightRegular` is an AppKit `extern` constant (a CGFloat,
    // valid for the process's lifetime); the class method takes no pointer.
    let mono_font =
        unsafe { NSFont::monospacedSystemFontOfSize_weight(system_size, NSFontWeightRegular) };

    (
        fontspec_from_nsfont(&system_font),
        fontspec_from_nsfont(&mono_font),
    )
}

/// The macOS system UI font as Core Text resolves it: its family name and
/// the file it lives in (egui connector spec §8.2).
#[cfg(all(target_os = "macos", feature = "system-fonts"))]
pub(crate) struct SystemUiFont {
    /// Core Text's family name for the font (`kCTFontFamilyNameAttribute`).
    pub(crate) family: String,
    /// The font file (`kCTFontURLAttribute` as a file path).
    pub(crate) path: std::path::PathBuf,
}

/// Ask Core Text which font is the system UI font — `CTFontUIFontType::System`
/// at the type's default size, no language — and, for `italic`, its italic
/// variant (the upright font where Core Text has none). `None` where Core
/// Text returns none, an attribute is missing or is not the type the
/// attribute documents, or the URL is not a file path. `CTFont::family_name`
/// is not used: its binding `expect`s a non-null result (objc2-core-text
/// 0.3.2 `src/generated/CTFont.rs` lines 977–983).
#[cfg(all(target_os = "macos", feature = "system-fonts"))]
pub(crate) fn system_ui_font(italic: bool) -> Option<SystemUiFont> {
    use objc2_core_foundation::{CFString, CFURL};
    use objc2_core_text::{
        CTFont, CTFontSymbolicTraits, CTFontUIFontType, kCTFontFamilyNameAttribute,
        kCTFontURLAttribute,
    };
    // SAFETY: `CTFontCreateUIFontForLanguage` takes a UI font type, a size
    // (0.0 = the type's default) and an optional language; a null language
    // is documented as allowed, and the binding maps a NULL result to None.
    let upright = unsafe { CTFont::new_ui_font_for_language(CTFontUIFontType::System, 0.0, None) }?;
    let font = if italic {
        // SAFETY: a null matrix is documented as allowed by the binding's
        // safety note; the value and mask both name the italic trait.
        let slanted = unsafe {
            upright.copy_with_symbolic_traits(
                0.0,
                std::ptr::null(),
                CTFontSymbolicTraits::ItalicTrait,
                CTFontSymbolicTraits::ItalicTrait,
            )
        };
        slanted.unwrap_or(upright)
    } else {
        upright
    };
    // SAFETY: the two keys are Core Text's own statics, declared in `extern`
    // blocks; reading them is an FFI read of a constant.
    let (family_key, url_key) = unsafe { (kCTFontFamilyNameAttribute, kCTFontURLAttribute) };
    // SAFETY: `CTFontCopyAttribute` returns a retained reference or NULL,
    // which the binding maps to None; the downcasts check the type id.
    let family = unsafe { font.attribute(family_key) }?
        .downcast::<CFString>()
        .ok()?
        .to_string();
    // SAFETY: as above: `url_key` is Core Text's own static, `font.attribute`
    // returns a retained reference or NULL (mapped to None), and the downcast
    // checks the type id.
    let path = unsafe { font.attribute(url_key) }?
        .downcast::<CFURL>()
        .ok()?
        .to_file_path()?;
    Some(SystemUiFont { family, path })
}

/// Read per-widget fonts: menu, tooltip, and title bar.
///
/// Appearance-independent -- called once. Returns (menu, tooltip, title_bar).
#[cfg(all(target_os = "macos", feature = "macos"))]
fn read_per_widget_fonts() -> (
    crate::next::OsFont,
    crate::next::OsFont,
    crate::next::OsFont,
) {
    let menu_font = NSFont::menuFontOfSize(0.0);
    let tooltip_font = NSFont::toolTipsFontOfSize(0.0);
    let title_bar_font = NSFont::titleBarFontOfSize(0.0);

    (
        fontspec_from_nsfont(&menu_font),
        fontspec_from_nsfont(&tooltip_font),
        fontspec_from_nsfont(&title_bar_font),
    )
}

/// The font DPI the reader states: macOS's coordinate system uses 72 DPI as
/// its base. `NSFont.pointSize()` returns Apple points where 1pt = 1 logical
/// pixel, so the formula pt * 72/72 = pt (identity) is correct.
pub(crate) const FONT_DPI: f32 = 72.0;

/// The menu, tool-tip and title-bar fonts, read once
/// (appearance-independent) and carried for both schemes.
#[cfg_attr(not(all(target_os = "macos", feature = "macos")), allow(dead_code))]
#[derive(Clone, Debug)]
pub(crate) struct WidgetFontData {
    /// `NSFont.menuFontOfSize(0)`.
    pub(crate) menu_font: crate::next::OsFont,
    /// `NSFont.toolTipsFontOfSize(0)`.
    pub(crate) tooltip_font: crate::next::OsFont,
    /// `NSFont.titleBarFontOfSize(0)`.
    pub(crate) title_bar_font: crate::next::OsFont,
}

/// Everything the reader reads, each as read: what the 0.8.0 reader builds
/// its snapshot from (`next::reader::macos`).
#[cfg_attr(not(all(target_os = "macos", feature = "macos")), allow(dead_code))]
#[derive(Clone, Debug)]
pub(crate) struct MacosSettings {
    /// The colours under Aqua, `None` where AppKit gives no such appearance.
    pub(crate) light: Option<AppearanceColors>,
    /// The colours under Dark Aqua, `None` where AppKit gives no such
    /// appearance.
    pub(crate) dark: Option<AppearanceColors>,
    /// The system font (`read_fonts`).
    pub(crate) font: crate::next::OsFont,
    /// The monospaced system font (`read_fonts`).
    pub(crate) mono_font: crate::next::OsFont,
    /// The menu, tool-tip and title-bar fonts (`read_per_widget_fonts`).
    pub(crate) widget_fonts: WidgetFontData,
    /// The scroll bar of the user's scroller style
    /// ([`scrollbar_for_style`]), `None` where not read on the main thread.
    pub(crate) scrollbar: Option<Scrollbar>,
    /// `accessibilityDisplayShouldReduceMotion`.
    pub(crate) reduce_motion: Option<bool>,
    /// `accessibilityDisplayShouldIncreaseContrast`.
    pub(crate) increase_contrast: Option<bool>,
    /// `accessibilityDisplayShouldReduceTransparency`.
    pub(crate) reduce_transparency: Option<bool>,
    /// `AppleInterfaceStyle` is dark (`detect::detect_is_dark`).
    pub(crate) is_dark: bool,
    /// The running macOS version (`os_version`).
    pub(crate) version: crate::detect::OsVersion,
}

/// Read every setting the reader reads ([`MacosSettings`]): what the 0.8.0
/// reader builds its snapshot from (`next::reader::macos::read`).
///
/// Returns `Error::ReaderFailed` if neither light nor dark appearance can be
/// created.
#[cfg(all(target_os = "macos", feature = "macos"))]
pub(crate) fn read_macos_settings() -> crate::next::Result<MacosSettings> {
    let light_name = NSString::from_str("NSAppearanceNameAqua");
    let dark_name = NSString::from_str("NSAppearanceNameDarkAqua");

    let light_appearance = NSAppearance::appearanceNamed(&light_name);
    let dark_appearance = NSAppearance::appearanceNamed(&dark_name);

    if light_appearance.is_none() && dark_appearance.is_none() {
        return Err(crate::next::Error::ReaderFailed {
            reader: crate::next::reader_names::MACOS,
            message: "neither light nor dark NSAppearance could be created".to_owned(),
        });
    }

    // Read appearance-independent data once.
    let (font, mono_font) = read_fonts();
    let (menu_font, tooltip_font, title_bar_font) = read_per_widget_fonts();
    let widget_fonts = WidgetFontData {
        menu_font,
        tooltip_font,
        title_bar_font,
    };

    let light = light_appearance.as_deref().map(read_variant);
    let dark = dark_appearance.as_deref().map(read_variant);

    // The scroll bar is appearance-independent and requires the main thread.
    let scrollbar = objc2::MainThreadMarker::new().map(read_scrollbar);

    // Accessibility flags (appearance-independent).
    let (reduce_motion, increase_contrast, reduce_transparency) = read_accessibility();

    Ok(MacosSettings {
        light,
        dark,
        font,
        mono_font,
        widget_fonts,
        scrollbar,
        reduce_motion,
        increase_contrast,
        reduce_transparency,
        is_dark: crate::detect::detect_is_dark(),
        version: os_version(),
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    /// D7: the reader asks for `textInsertionPointColor` from macOS 14 on,
    /// macOS 26's early betas' 16 included, and not below, where the selector
    /// does not exist.
    #[test]
    fn the_insertion_point_colour_is_read_from_macos_14() {
        use crate::detect::OsVersion;
        assert!(!has_text_insertion_point_color(OsVersion::new(13, 7, 8)));
        assert!(!has_text_insertion_point_color(OsVersion::new(12, 0, 0)));
        assert!(has_text_insertion_point_color(OsVersion::new(14, 0, 0)));
        assert!(has_text_insertion_point_color(OsVersion::new(15, 7, 9)));
        assert!(has_text_insertion_point_color(OsVersion::new(16, 0, 0)));
        assert!(has_text_insertion_point_color(OsVersion::new(26, 6, 2)));
    }

    /// The groove width is the one AppKit gives the user's scroller style,
    /// not the overlay style's always (docs/platform-facts.md:1307: legacy 15,
    /// overlay 16 on macOS 14.8.9).
    #[test]
    fn scrollbar_for_style_takes_the_styles_width() {
        let width_for = |overlay: bool| if overlay { 16.0 } else { 15.0 };
        let overlay = scrollbar_for_style(true, width_for);
        assert!(overlay.overlay_mode);
        assert_eq!(overlay.groove_width, 16.0, "the overlay style's width");
        let legacy = scrollbar_for_style(false, width_for);
        assert!(!legacy.overlay_mode);
        assert_eq!(legacy.groove_width, 15.0, "the legacy style's width");
    }

    // === The NSColors read (platform-facts.md:1055, :1060, :1062-1063, :1210) ===

    /// The border's colour is read from `NSColor.separatorColor`.
    #[cfg(all(target_os = "macos", feature = "macos"))]
    #[test]
    fn read_appearance_colors_reads_the_separator_color() {
        assert!(
            super::read_appearance_colors().separator.is_some(),
            "NSColor.separatorColor should be read"
        );
    }

    /// The selection's colours are read from the NSColors platform-facts
    /// names: `alternateSelectedControlTextColor`, `labelColor` (the
    /// unfocused selection's text), `selectedTextColor` and
    /// `selectedTextBackgroundColor`.
    #[cfg(all(target_os = "macos", feature = "macos"))]
    #[test]
    fn read_appearance_colors_reads_the_selection_as_platform_facts_names() {
        let srgb = NSColorSpace::sRGBColorSpace();
        let read = super::read_appearance_colors();
        assert_eq!(
            read.alternate_selected_control_text,
            nscolor_to_rgba(&NSColor::alternateSelectedControlTextColor(), &srgb)
        );
        assert_eq!(read.label, nscolor_to_rgba(&NSColor::labelColor(), &srgb));
        assert_eq!(
            read.selected_text,
            nscolor_to_rgba(&NSColor::selectedTextColor(), &srgb)
        );
        assert_eq!(
            read.selected_text_background,
            nscolor_to_rgba(&NSColor::selectedTextBackgroundColor(), &srgb)
        );
    }
}
