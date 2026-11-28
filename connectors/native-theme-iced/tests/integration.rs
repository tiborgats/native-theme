use native_theme::next::{Preset, Theme, ThemeContext};
use native_theme_iced::next::to_theme;

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn all_presets_produce_valid_light_and_dark_themes() {
    for &preset in Preset::ALL {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let result = to_theme(&Theme::preset(preset).resolve(&ctx));
            assert!(
                result.is_ok(),
                "preset {preset:?} should produce a valid {:?} theme: {:?}",
                ctx.scheme,
                result.err()
            );
        }
    }
}

#[test]
fn to_theme_produces_non_default_palette() -> TestResult {
    let resolved = Theme::preset(Preset::Adwaita).resolve(&ThemeContext::dark());
    let theme = to_theme(&resolved)?;

    let palette = theme.palette();
    let default_palette = iced_core::theme::Palette::DARK;

    // At minimum, background or primary should differ from iced's built-in dark palette
    assert!(
        palette.background != default_palette.background
            || palette.primary != default_palette.primary,
        "to_theme should produce a palette distinct from iced's default"
    );
    Ok(())
}

#[test]
fn light_and_dark_palettes_differ() -> TestResult {
    let light_theme = to_theme(&Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light()))?;
    let dark_theme = to_theme(&Theme::preset(Preset::Adwaita).resolve(&ThemeContext::dark()))?;

    assert_ne!(
        light_theme.palette().background,
        dark_theme.palette().background,
        "light and dark adwaita should have different backgrounds"
    );
    Ok(())
}

/// The connector re-exports native-theme, so an application names its API
/// through `native_theme_iced::native_theme` with no dependency of its own,
/// and it is the copy the connector's own types come from.
#[test]
fn native_theme_is_reached_through_the_connector() -> TestResult {
    let _: fn() = native_theme_iced::native_theme::detect::invalidate_caches;
    let theme: native_theme_iced::native_theme::next::Theme = Theme::preset(Preset::Adwaita);
    let _ = to_theme(&theme.resolve(&ThemeContext::light()))?;
    Ok(())
}
