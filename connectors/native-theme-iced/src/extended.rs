//! Extended palette overrides from the resolved theme's colours.
//!
//! After iced generates an `Extended` palette from the base `Palette`,
//! this module overrides specific sub-palette entries with native-theme
//! values: the text on a status colour only where the theme states it.

use iced_core::Color;
use iced_core::theme::palette::Pair;

/// Captured color values for Extended palette overrides.
///
/// Holds the colours read from the resolved theme that `to_theme()` captures
/// into its closure. Using a struct instead of individual parameters keeps
/// the API clean.
#[derive(Clone, Copy)]
pub(crate) struct OverrideColors {
    pub placeholder: Color,
    pub surface: Color,
    pub foreground: Color,
    pub accent_fg: Color,
    /// The text on the success colour where the theme states it.
    pub success_fg: Option<Color>,
    /// The text on the error colour where the theme states it.
    pub danger_fg: Option<Color>,
    /// The text on the warning colour where the theme states it.
    pub warning_fg: Option<Color>,
}

/// Override auto-generated Extended palette entries with resolved theme fields.
///
/// Always applies these overrides:
/// - `background.base.text` <- foreground text color
/// - `secondary.base` <- placeholder color, paired with the window's text
///   through `Pair::new`, which runs `readable()` and may substitute a label
///   of iced's own
/// - `secondary.strong` <- a copy of `secondary.base`: the model has no
///   home for a stronger placeholder, and the one `Extended::generate`
///   derives would start from the placeholder colour, a fill no theme
///   states for it
/// - `background.weak.color` <- surface color
/// - `background.weak.text` <- foreground text color
/// - `primary.base.text` <- accent foreground (text on accent bg)
/// - `success.base.text`, `danger.base.text`, `warning.base.text` <- the
///   success, error and warning foreground (the text on that status's
///   colour) where the theme states it; elsewhere the text
///   `Extended::generate` pairs with the status colour (`Pair::new`, which
///   picks a readable one) stays
///
/// Note: `.base.color` overrides for primary/success/danger/warning are
/// redundant because `Extended::generate()` already sets them correctly
/// from the base palette. Only the `.base.text` fields need overriding
/// because the auto-generation uses the window's text color instead of the
/// per-status foreground colors. `background.base.text` is overridden for a
/// different reason: the auto-generation does start from the window's text
/// color there, but passes it through `readable()`, which swaps it for one of
/// its own whenever the platform's pair falls below iced's contrast threshold.
pub(crate) fn apply_overrides(
    extended: &mut iced_core::theme::palette::Extended,
    colors: &OverrideColors,
) {
    // What iced paints inherited text with: `Base::base` reads this slot for
    // every widget that states no color of its own, and `Extended::generate`
    // passes the platform's text color through `readable()`, which substitutes
    // another whenever the contrast falls below its own threshold.
    extended.background.base.text = colors.foreground;
    // Ordering: the label is read from `background.base.text`, which the line
    // above has just set to the platform's, so what `Pair::new` is offered is
    // the platform's colour. It need not be what comes out: `Pair::new` runs
    // `readable()` against the placeholder fill, and placeholder grey and
    // window text are close by construction -- the pair `readable()` rejects
    // where their contrast falls below its threshold. The fill is the slot
    // iced reads as the placeholder (iced_widget 0.14.2 `text_input.rs`,
    // `text_editor.rs` and `pick_list.rs`: `palette.secondary.base.color`);
    // the label, on a fill the theme states no label on, is iced's own
    // pairing (iced_core 0.14.0 `theme/palette.rs`, `Pair::new`, `readable`).
    extended.secondary.base = Pair::new(colors.placeholder, extended.background.base.text);
    // A hovered `button::secondary` keeps the base label and swaps only the
    // fill, so the fill must be one that label was chosen for.
    extended.secondary.strong = extended.secondary.base;
    extended.background.weak.color = colors.surface;
    extended.background.weak.text = colors.foreground;
    extended.primary.base.text = colors.accent_fg;
    for (pair, text) in [
        (&mut extended.success.base, colors.success_fg),
        (&mut extended.danger.base, colors.danger_fg),
        (&mut extended.warning.base, colors.warning_fg),
    ] {
        if let Some(text) = text {
            pair.text = text;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced_core::theme::palette::Extended;

    /// Seven colours apart from each other and from iced's dark palette, one
    /// per override.
    fn colors() -> OverrideColors {
        OverrideColors {
            placeholder: Color::from_rgb8(0x11, 0x22, 0x33),
            surface: Color::from_rgb8(0x21, 0x32, 0x43),
            foreground: Color::from_rgb8(0x31, 0x42, 0x53),
            accent_fg: Color::from_rgb8(0x41, 0x52, 0x63),
            success_fg: Some(Color::from_rgb8(0x51, 0x62, 0x73)),
            danger_fg: Some(Color::from_rgb8(0x61, 0x72, 0x83)),
            warning_fg: Some(Color::from_rgb8(0x71, 0x82, 0x93)),
        }
    }

    fn overridden() -> Extended {
        let mut extended = Extended::generate(iced_core::theme::Palette::DARK);
        apply_overrides(&mut extended, &colors());
        extended
    }

    #[test]
    fn apply_overrides_sets_secondary_base_color() {
        assert_eq!(overridden().secondary.base.color, colors().placeholder);
    }

    #[test]
    fn apply_overrides_copies_secondary_base_into_strong() {
        let extended = overridden();
        assert_eq!(
            extended.secondary.strong, extended.secondary.base,
            "secondary.strong should be a copy of secondary.base, label included"
        );
    }

    #[test]
    fn apply_overrides_sets_the_background_slots() {
        let extended = overridden();
        let c = colors();
        assert_eq!(extended.background.base.text, c.foreground);
        assert_eq!(extended.background.weak.color, c.surface);
        assert_eq!(extended.background.weak.text, c.foreground);
    }

    #[test]
    fn apply_overrides_sets_the_status_families_base_text() {
        let extended = overridden();
        let c = colors();
        assert_eq!(extended.primary.base.text, c.accent_fg);
        assert_eq!(Some(extended.success.base.text), c.success_fg);
        assert_eq!(Some(extended.danger.base.text), c.danger_fg);
        assert_eq!(Some(extended.warning.base.text), c.warning_fg);
    }

    /// A status text the theme does not state leaves the text iced pairs
    /// with the status colour (`Pair::new`).
    #[test]
    fn an_unstated_status_text_keeps_the_generated_pair() {
        let generated = Extended::generate(iced_core::theme::Palette::DARK);
        let mut extended = generated;
        apply_overrides(
            &mut extended,
            &OverrideColors {
                success_fg: None,
                danger_fg: None,
                warning_fg: None,
                ..colors()
            },
        );
        assert_eq!(extended.success.base.text, generated.success.base.text);
        assert_eq!(extended.danger.base.text, generated.danger.base.text);
        assert_eq!(extended.warning.base.text, generated.warning.base.text);
    }
}
