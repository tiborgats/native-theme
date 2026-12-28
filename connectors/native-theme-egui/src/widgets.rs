//! What the theme's widgets are drawn without, named by the same functions as the sibling
//! connectors' `widgets` modules.

use native_theme::{ResolvedTheme, WidgetState};

use crate::Unmapped;
use crate::mapping::text_color_of;

/// The homes of `r`'s menu-bar titles' colours it leaves unstated: a title's text at rest,
/// `menu_bar.item_label(NONE).color`, and a disabled one's,
/// `menu_bar.item_label(DISABLED).color` (core's `OsColors::kde_header_unread`, a Header text
/// the reader could not read, and in an inactive window an inactive Header text that differs
/// from the active one). Where unstated, egui's titles of a bar laid with
/// [`menu_bar_modifier`](crate::menu_bar_modifier) keep the resting text the `Role::Menu` cell
/// holds, which the theme's menu rows set (`menu.item_label(NONE).color`), a disabled title
/// that same text at egui's disabled opacity (`Ui::disable`, `Visuals::disabled_alpha`): the
/// title's own colour is drawn by neither, so its home is reported, and no colour is made up
/// for it; the atlas reports each as [`Note::Unread`](crate::Note::Unread). Empty where `r`
/// states both.
#[must_use]
pub fn menu_bar_title_unmapped(r: &ResolvedTheme) -> Vec<Unmapped> {
    [
        (WidgetState::NONE, "menu_bar.item_label(NONE).color"),
        (WidgetState::DISABLED, "menu_bar.item_label(DISABLED).color"),
    ]
    .into_iter()
    .filter(|&(state, _)| text_color_of(&r.menu_bar.item_label(state)).is_none())
    .map(|(_, home)| Unmapped(home))
    .collect()
}

/// The homes of `r` the mnemonic's line of Qt's band (`typography.mnemonic_line` `QtBand`) is
/// laid without: the system's font hinting, `typography.rendering.hinting`, where the theme read
/// none, as under the bundled presets, which read no system. The line is then laid by the light
/// functions ([`crate::fonts::mnemonic_line`]), as K783's session read it, slight (kde-more.md
/// K783); under medium or full hinting at a scale of 1 Qt lays it a whole-pixel descent away
/// (K783, K1024). Empty where the theme places no band or read the hinting. The atlas reports the
/// same home ([`Note::Unread`](crate::Note::Unread)).
#[must_use]
pub fn mnemonic_line_unmapped(r: &ResolvedTheme) -> Vec<Unmapped> {
    let band = r.typography.mnemonic_line == Some(native_theme::MnemonicLinePlacement::QtBand);
    if band && r.typography.rendering.hinting.is_none() {
        vec![Unmapped("typography.rendering.hinting")]
    } else {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use native_theme::{Contrast, OsColors, Preset, Scheme, SystemOverrides, Theme, ThemeContext};

    fn homes(r: &native_theme::ResolvedTheme) -> Vec<&'static str> {
        super::menu_bar_title_unmapped(r)
            .iter()
            .map(crate::Unmapped::home)
            .collect()
    }

    /// Bundled kde-breeze states both title colours, in either scheme and window state.
    #[test]
    fn bundled_kde_breeze_reports_no_title_colour() {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            for active in [true, false] {
                let r = Theme::preset(Preset::KdeBreeze)
                    .resolve(&ctx.clone().with_window_active(active));
                assert!(homes(&r).is_empty(), "{:?}, active {active}", ctx.scheme);
            }
        }
    }

    /// The titles' unstated colours are reported at their homes: where the Header set's text is
    /// unknown (`OsColors::kde_header_unread`) kde-breeze states neither the rest nor the
    /// disabled title colour. That needs core rounds 89 to 92, which leave the titles unstated
    /// there and which this branch does not hold yet.
    #[test]
    #[ignore = "needs core rounds 89 to 92 (the menu bar's titles unstated over an unknown \
                Header text); run it once they are merged"]
    fn an_unknown_header_text_reports_both_title_colours() {
        let mut colors = OsColors::default();
        colors.kde_header_unread = [false, true];
        let mut system = SystemOverrides::default();
        system.color_schemes = vec![((Scheme::Light, Contrast::Normal), colors)];
        let r = Theme::preset(Preset::KdeBreeze)
            .with_system_overrides(system)
            .resolve(&ThemeContext::light());
        assert_eq!(
            homes(&r),
            [
                "menu_bar.item_label(NONE).color",
                "menu_bar.item_label(DISABLED).color"
            ]
        );
    }
}
