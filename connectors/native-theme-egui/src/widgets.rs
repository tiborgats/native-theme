//! What the theme's widgets are drawn without, named by the same functions as the sibling
//! connectors' `widgets` modules.

use native_theme::ResolvedTheme;

use crate::Unmapped;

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
