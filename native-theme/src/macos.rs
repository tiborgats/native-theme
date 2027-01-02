//! macOS theme reader: reads semantic NSColor values in extended sRGB,
//! resolves both light and dark appearance variants via NSAppearance, reads
//! system/monospace/per-widget fonts via NSFont, the scroll bar style and its
//! width, accessibility flags, and the settings no event reports
//! ([`UnwatchedMacosSettings`]).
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
//!   contrast, reduce transparency and differentiate without colour.
//!
//! # Sources not watched
//!
//! - `NSFont`: the system, monospaced, menu, tool-tip and title-bar fonts,
//!   which System Settings has no setting for.
//! - The user defaults of full keyboard access, of font smoothing and of the
//!   shapes of toolbar buttons, whose change no notification is known to
//!   report: the fields of [`UnwatchedMacosSettings`]. An application compares
//!   them when a window of its own is activated
//!   (`watch::UnwatchedSettings`).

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
use objc2_foundation::{NSDictionary, NSNumber, NSString, NSUserDefaults};

/// Convert an NSColor to extended sRGB and extract RGBA components.
///
/// Converts the color via `colorUsingColorSpace` to `extended_srgb`, in which
/// a color outside sRGB (a Display P3 one) keeps its components below 0.0 or
/// above 1.0, as [`Color`](crate::Color) holds them; the components are kept
/// as AppKit gives them. Returns `None` if the color cannot be converted
/// (e.g., pattern colors).
#[cfg(all(target_os = "macos", feature = "macos"))]
fn nscolor_to_rgba(color: &NSColor, extended_srgb: &NSColorSpace) -> Option<crate::Color> {
    let color = color.colorUsingColorSpace(extended_srgb)?;
    Some(crate::Color::new(
        color.redComponent() as f32,
        color.greenComponent() as f32,
        color.blueComponent() as f32,
        color.alphaComponent() as f32,
    ))
}

/// The first macOS major version the crate reads: `NSAppearance`'s
/// `performAsCurrentDrawingAppearance(_:)` and `NSImage`'s
/// `init(systemSymbolName:accessibilityDescription:)` are both introduced in
/// macOS 11.0 (Apple's documentation, `introducedAt`), and below it sending
/// them raises an Objective-C exception.
const OLDEST_MAJOR: u32 = 11;

/// Whether `version` has the calls the reader and the SF Symbols loader make.
/// 10.16 counts as macOS 11, and the generation table and the insertion point's
/// colour take it as they take 11: no macOS 10 had that number, 10.15 being
/// its last, so a system that reports it is a later one.
#[cfg_attr(
    not(all(target_os = "macos", any(feature = "macos", feature = "system-icons"))),
    allow(dead_code)
)]
pub(crate) fn is_supported(version: crate::detect::OsVersion) -> bool {
    version.major >= OLDEST_MAJOR || (version.major == 10 && version.minor >= 16)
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
/// (`reader::macos`).
#[cfg_attr(not(all(target_os = "macos", feature = "macos")), allow(dead_code))]
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct AppearanceColors {
    /// `labelColor`.
    pub(crate) label: Option<crate::Color>,
    /// `controlAccentColor`.
    pub(crate) control_accent: Option<crate::Color>,
    /// `windowBackgroundColor`.
    pub(crate) window_background: Option<crate::Color>,
    /// `controlBackgroundColor`.
    pub(crate) control_background: Option<crate::Color>,
    /// `separatorColor`.
    pub(crate) separator: Option<crate::Color>,
    /// `secondaryLabelColor`.
    pub(crate) secondary_label: Option<crate::Color>,
    /// `alternateSelectedControlTextColor`.
    pub(crate) alternate_selected_control_text: Option<crate::Color>,
    /// `systemRedColor`.
    pub(crate) system_red: Option<crate::Color>,
    /// `systemOrangeColor`.
    pub(crate) system_orange: Option<crate::Color>,
    /// `systemGreenColor`.
    pub(crate) system_green: Option<crate::Color>,
    /// `systemBlueColor`.
    pub(crate) system_blue: Option<crate::Color>,
    /// `selectedContentBackgroundColor`.
    pub(crate) selected_content_background: Option<crate::Color>,
    /// `unemphasizedSelectedContentBackgroundColor`.
    pub(crate) unemphasized_selected_content_background: Option<crate::Color>,
    /// `selectedTextBackgroundColor`.
    pub(crate) selected_text_background: Option<crate::Color>,
    /// `selectedTextColor`.
    pub(crate) selected_text: Option<crate::Color>,
    /// `linkColor`.
    pub(crate) link: Option<crate::Color>,
    /// `keyboardFocusIndicatorColor`.
    pub(crate) keyboard_focus_indicator: Option<crate::Color>,
    /// `disabledControlTextColor`.
    pub(crate) disabled_control_text: Option<crate::Color>,
    /// `placeholderTextColor`.
    pub(crate) placeholder_text: Option<crate::Color>,
    /// `textInsertionPointColor`, read on macOS 14 and later only
    /// ([`has_text_insertion_point_color`]).
    pub(crate) text_insertion_point: Option<crate::Color>,
    /// `alternatingContentBackgroundColors[1]` (index 0 is the normal
    /// background), where the array has two colours.
    pub(crate) alternate_row: Option<crate::Color>,
    /// `headerTextColor`.
    pub(crate) header_text: Option<crate::Color>,
    /// `windowFrameTextColor`.
    pub(crate) window_frame_text: Option<crate::Color>,
}

/// Read all semantic NSColor values for the current appearance context.
///
/// Must be called within an `NSAppearance::performAsCurrentDrawingAppearance`
/// block so that dynamic colors resolve to the correct appearance.
#[cfg(all(target_os = "macos", feature = "macos"))]
fn read_appearance_colors() -> AppearanceColors {
    let srgb = NSColorSpace::extendedSRGBColorSpace();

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
/// a version of 0.0.0 is not supported ([`is_supported`]).
/// Early macOS 26 betas reported 16 here to a binary built against the macOS
/// 15 SDK; `detect::generation::MACOS_GENERATIONS` gives the sources and the mapping.
#[cfg(all(target_os = "macos", any(feature = "macos", feature = "system-icons")))]
pub(crate) fn os_version() -> crate::detect::OsVersion {
    let v = objc2_foundation::NSProcessInfo::processInfo().operatingSystemVersion();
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

/// The accessibility display options of `NSWorkspace`, each `None` where not
/// read. No text-scaling factor: macOS's accessibility text size affects only
/// a few Apple apps, and `preferredFont(forTextStyle:)` still returns fixed
/// sizes (docs/platform-facts.md:1127), so the fonts the reader reads already
/// carry whatever size the system gives them. No bold text either: macOS has
/// no such setting (measured/macos-rows.md MAC-55.1, MAC-56.5).
#[cfg_attr(not(all(target_os = "macos", feature = "macos")), allow(dead_code))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct AccessibilityOptions {
    /// `accessibilityDisplayShouldReduceMotion`.
    pub(crate) reduce_motion: Option<bool>,
    /// `accessibilityDisplayShouldIncreaseContrast`.
    pub(crate) increase_contrast: Option<bool>,
    /// `accessibilityDisplayShouldReduceTransparency`.
    pub(crate) reduce_transparency: Option<bool>,
    /// `accessibilityDisplayShouldDifferentiateWithoutColor`.
    pub(crate) differentiate_without_color: Option<bool>,
}

/// Read the accessibility display options from NSWorkspace.
#[cfg(all(target_os = "macos", feature = "macos"))]
fn read_accessibility() -> AccessibilityOptions {
    let workspace = NSWorkspace::sharedWorkspace();
    AccessibilityOptions {
        reduce_motion: Some(reduce_motion()),
        increase_contrast: Some(workspace.accessibilityDisplayShouldIncreaseContrast()),
        reduce_transparency: Some(workspace.accessibilityDisplayShouldReduceTransparency()),
        differentiate_without_color: Some(
            workspace.accessibilityDisplayShouldDifferentiateWithoutColor(),
        ),
    }
}

/// What a user default that holds a number holds: macOS writes a number or a
/// Boolean, which is a number too, and anything else has no reading, where
/// `integerForKey` and `boolForKey` would give 0 for most of it.
#[cfg_attr(not(all(target_os = "macos", feature = "macos")), allow(dead_code))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum NumberDefault {
    /// The user default is not set.
    #[default]
    Absent,
    /// The number; 1 for a Boolean that is on, 0 for one that is off.
    Number(isize),
    /// Another object, a text that spells a number among them.
    NotANumber,
}

/// The settings the reader reads whose change no notification is known to
/// report: `watch`'s `UnwatchedSettings` on macOS, and a part of
/// [`MacosSettings`].
#[cfg_attr(not(all(target_os = "macos", feature = "macos")), allow(dead_code))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct UnwatchedMacosSettings {
    /// The global user default `AppleKeyboardUIMode`, full keyboard access:
    /// 2 while it is on (measured/macos-rows.md MAC-21.1, MAC-30.1). The
    /// reader does not ask `NSApplication` for it: the call creates the
    /// process's application object, and a toolkit that makes one of its own
    /// class later finds the wrong one.
    pub(crate) keyboard_ui_mode: NumberDefault,
    /// The global user default `AppleFontSmoothing`: 0 while it is off.
    pub(crate) font_smoothing: NumberDefault,
    /// The user default `showToolbarButtonShapes` of
    /// `com.apple.universalaccess`, 1 while the shapes of toolbar buttons are
    /// shown, on macOS 15 and 26 (measured/macos-rows.md MAC-54.1, MAC-56.4).
    /// An application without a sandbox reads it (MAC-65.22); where one cannot,
    /// the default reads as absent.
    pub(crate) toolbar_button_shapes: NumberDefault,
    /// The user default `ButtonShapesEnabled` of `com.apple.Accessibility`,
    /// 1 while "Show borders" of macOS 27 is on (measured/macos-rows.md
    /// MAC-65.1); macOS 26 writes it with Increase Contrast and has no such
    /// setting (MAC-64.14). That macOS lets an application read it is not
    /// verified; where it does not, the default reads as absent.
    pub(crate) show_borders: NumberDefault,
}

/// What the object `value` of a user default holds.
#[cfg(all(target_os = "macos", feature = "macos"))]
fn number_default(value: &objc2::runtime::AnyObject) -> NumberDefault {
    value
        .downcast_ref::<NSNumber>()
        .map_or(NumberDefault::NotANumber, |number| {
            NumberDefault::Number(number.integerValue())
        })
}

/// Read [`UnwatchedMacosSettings`] from the user defaults.
#[cfg(all(target_os = "macos", feature = "macos"))]
pub(crate) fn read_unwatched_settings() -> UnwatchedMacosSettings {
    use objc2::AnyThread as _;

    /// The default `key` of `defaults`.
    fn number(defaults: &NSUserDefaults, key: &str) -> NumberDefault {
        defaults
            .objectForKey(&NSString::from_str(key))
            .map_or(NumberDefault::Absent, |value| number_default(&value))
    }

    /// The default `key` of the domain `suite`.
    fn number_of(suite: &str, key: &str) -> NumberDefault {
        NSUserDefaults::initWithSuiteName(NSUserDefaults::alloc(), Some(&NSString::from_str(suite)))
            .as_deref()
            .map_or(NumberDefault::Absent, |defaults| number(defaults, key))
    }

    let defaults = NSUserDefaults::standardUserDefaults();
    UnwatchedMacosSettings {
        keyboard_ui_mode: number(&defaults, "AppleKeyboardUIMode"),
        font_smoothing: number(&defaults, "AppleFontSmoothing"),
        toolbar_button_shapes: number_of("com.apple.universalaccess", "showToolbarButtonShapes"),
        show_borders: number_of("com.apple.Accessibility", "ButtonShapesEnabled"),
    }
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
fn fontspec_from_nsfont(font: &NSFont) -> crate::OsFont {
    crate::OsFont::new(
        font.familyName()
            .map(|n| std::sync::Arc::from(n.to_string())),
        Some(crate::FontSize::Pt(font.pointSize() as f32)),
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
fn read_fonts() -> (crate::OsFont, crate::OsFont) {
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

/// A macOS system font as Core Text resolves it: its family name and the
/// file it lives in (egui connector spec §8.2).
#[cfg(all(target_os = "macos", feature = "system-fonts"))]
pub(crate) struct SystemUiFont {
    /// Core Text's family name for the font (`kCTFontFamilyNameAttribute`).
    pub(crate) family: String,
    /// The font file (`kCTFontURLAttribute` as a file path).
    pub(crate) path: std::path::PathBuf,
}

/// Ask Core Text which font is the system UI font — `CTFontUIFontType::System`
/// at the type's default size, no language — for `monospaced`, its
/// monospaced variant, and, for `italic`, that font's italic one (the
/// upright font where Core Text has none). `None` where Core Text returns
/// none, has no monospaced variant where that is asked for, an attribute is
/// missing or is not the type the attribute documents, or the URL is not a
/// file path. `CTFont::family_name` is not used: its binding `expect`s a
/// non-null result (objc2-core-text 0.3.2 `src/generated/CTFont.rs` lines
/// 977–983).
#[cfg(all(target_os = "macos", feature = "system-fonts"))]
pub(crate) fn system_ui_font(monospaced: bool, italic: bool) -> Option<SystemUiFont> {
    use objc2_core_foundation::{CFString, CFURL};
    use objc2_core_text::{
        CTFont, CTFontSymbolicTraits, CTFontUIFontType, kCTFontFamilyNameAttribute,
        kCTFontURLAttribute,
    };
    // SAFETY: `CTFontCreateUIFontForLanguage` takes a UI font type, a size
    // (0.0 = the type's default) and an optional language; a null language
    // is documented as allowed, and the binding maps a NULL result to None.
    let upright = unsafe { CTFont::new_ui_font_for_language(CTFontUIFontType::System, 0.0, None) }?;
    let variant = |font: &CTFont, wanted: CTFontSymbolicTraits| {
        // SAFETY: a null matrix is documented as allowed by the binding's
        // safety note; the value and mask both name the wanted trait.
        unsafe { font.copy_with_symbolic_traits(0.0, std::ptr::null(), wanted, wanted) }
    };
    let upright = if monospaced {
        variant(&upright, CTFontSymbolicTraits::MonoSpaceTrait)?
    } else {
        upright
    };
    let font = if italic {
        variant(&upright, CTFontSymbolicTraits::ItalicTrait).unwrap_or(upright)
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
fn read_per_widget_fonts() -> (crate::OsFont, crate::OsFont, crate::OsFont) {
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
    pub(crate) menu_font: crate::OsFont,
    /// `NSFont.toolTipsFontOfSize(0)`.
    pub(crate) tooltip_font: crate::OsFont,
    /// `NSFont.titleBarFontOfSize(0)`.
    pub(crate) title_bar_font: crate::OsFont,
}

/// Everything the reader reads, each as read: what the 0.8.0 reader builds
/// its snapshot from (`reader::macos`).
#[cfg_attr(not(all(target_os = "macos", feature = "macos")), allow(dead_code))]
#[derive(Clone, Debug)]
pub(crate) struct MacosSettings {
    /// The colours under Aqua, `None` where AppKit gives no such appearance.
    pub(crate) light: Option<AppearanceColors>,
    /// The colours under Dark Aqua, `None` where AppKit gives no such
    /// appearance.
    pub(crate) dark: Option<AppearanceColors>,
    /// The system font (`read_fonts`).
    pub(crate) font: crate::OsFont,
    /// The monospaced system font (`read_fonts`).
    pub(crate) mono_font: crate::OsFont,
    /// The menu, tool-tip and title-bar fonts (`read_per_widget_fonts`).
    pub(crate) widget_fonts: WidgetFontData,
    /// The scroll bar of the user's scroller style
    /// ([`scrollbar_for_style`]), `None` where not read on the main thread.
    pub(crate) scrollbar: Option<Scrollbar>,
    /// The accessibility display options (`read_accessibility`).
    pub(crate) accessibility: AccessibilityOptions,
    /// The settings no event reports (`read_unwatched_settings`).
    pub(crate) unwatched: UnwatchedMacosSettings,
    /// `AppleInterfaceStyle` is dark (`detect::detect_is_dark`).
    pub(crate) is_dark: bool,
    /// The running macOS version (`os_version`).
    pub(crate) version: crate::detect::OsVersion,
}

/// Read every setting the reader reads ([`MacosSettings`]): what the 0.8.0
/// reader builds its snapshot from (`reader::macos::read`).
///
/// Returns `Error::PlatformUnsupported` below macOS 11, before it asks for
/// anything ([`is_supported`]), and `Error::ReaderFailed` if neither light nor
/// dark appearance can be created.
#[cfg(all(target_os = "macos", feature = "macos"))]
pub(crate) fn read_macos_settings() -> crate::Result<MacosSettings> {
    let version = os_version();
    if !is_supported(version) {
        return Err(crate::Error::PlatformUnsupported {
            platform: std::env::consts::OS,
        });
    }

    let light_name = NSString::from_str("NSAppearanceNameAqua");
    let dark_name = NSString::from_str("NSAppearanceNameDarkAqua");

    let light_appearance = NSAppearance::appearanceNamed(&light_name);
    let dark_appearance = NSAppearance::appearanceNamed(&dark_name);

    if light_appearance.is_none() && dark_appearance.is_none() {
        return Err(crate::Error::ReaderFailed {
            reader: crate::reader_names::MACOS,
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

    Ok(MacosSettings {
        light,
        dark,
        font,
        mono_font,
        widget_fonts,
        scrollbar,
        accessibility: read_accessibility(),
        unwatched: read_unwatched_settings(),
        is_dark: crate::detect::detect_is_dark(),
        version,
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

    /// Backlog 1025: macOS 10.15 and older lack two of the calls the crate
    /// makes, so they are not read; macOS 11 is. Without the gate an
    /// Objective-C exception would unwind through the reader there.
    #[test]
    fn macos_is_read_from_version_11() {
        use crate::detect::OsVersion;
        assert!(!is_supported(OsVersion::new(0, 0, 0)));
        assert!(!is_supported(OsVersion::new(10, 15, 7)));
        // A number no macOS 10 had: read, and on the path of macOS 11.
        let compatible = OsVersion::new(10, 16, 0);
        assert!(is_supported(compatible));
        assert!(!has_text_insertion_point_color(compatible));
        assert!(is_supported(OsVersion::new(11, 0, 0)));
        assert!(is_supported(OsVersion::new(27, 0, 1)));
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

    /// The user defaults are read on a live system, absent ones too, and two
    /// reads of unchanged defaults are equal, as an application compares them.
    #[cfg(all(target_os = "macos", feature = "macos"))]
    #[test]
    fn two_reads_of_the_user_defaults_are_equal() {
        assert_eq!(read_unwatched_settings(), read_unwatched_settings());
    }

    /// A user default is read as the number it holds, a Boolean too; a text,
    /// which `defaults write` makes where no type is given, is none, where
    /// `boolForKey` reads "2" as off and `integerForKey` "on" as 0.
    #[cfg(all(target_os = "macos", feature = "macos"))]
    #[test]
    fn a_user_default_is_a_number_or_none() {
        for (value, want) in [
            (NSNumber::new_isize(2), 2),
            (NSNumber::new_isize(0), 0),
            (NSNumber::new_bool(true), 1),
            (NSNumber::new_bool(false), 0),
        ] {
            assert_eq!(number_default(&value), NumberDefault::Number(want));
        }
        for text in ["2", "on"] {
            let text = NSString::from_str(text);
            assert_eq!(number_default(&text), NumberDefault::NotANumber);
        }
    }

    /// A colour outside sRGB keeps its numbers: Display P3's red is above 1.0
    /// in red and below 0.0 in green, as `Color::from_display_p3` gives it. Converted
    /// to sRGB proper, both would be cut to the range. AppKit's conversion and
    /// the crate's agree to half an 8-bit level, the precision the constants
    /// are stated at.
    #[cfg(all(target_os = "macos", feature = "macos"))]
    #[test]
    fn a_colour_outside_srgb_keeps_its_numbers() {
        let srgb = NSColorSpace::extendedSRGBColorSpace();
        let red = NSColor::colorWithDisplayP3Red_green_blue_alpha(1.0, 0.0, 0.0, 1.0);
        let read = nscolor_to_rgba(&red, &srgb).unwrap();
        assert!(read.r > 1.0 && read.g < 0.0, "{read:?}");
        let want = crate::Color::from_display_p3(1.0, 0.0, 0.0, 1.0);
        for (got, want) in [
            (read.r, want.r),
            (read.g, want.g),
            (read.b, want.b),
            (read.a, want.a),
        ] {
            assert!((got - want).abs() < 0.5 / 255.0, "{read:?}");
        }
    }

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
        let srgb = NSColorSpace::extendedSRGBColorSpace();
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
