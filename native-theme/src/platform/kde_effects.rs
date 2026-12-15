//! `kde_effects`: KColorScheme's state effects (intensity, colour, contrast) on a colour role.

use super::KdeRoleKind;
use super::kde_color_common::{
    QtColor, Rgba, enter, from_hcy, mix_q, norm, read, shade_q, tint_q, to_hcy,
};
use crate::reader::{KdeColorEffect, KdeContrastEffect, KdeIntensityEffect, KdeStateEffects};

/// The colour group a role is read in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum KdeGroup {
    /// The active group: no effects.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "a group of the vector table; kde-breeze reads it unchanged"
        )
    )]
    Active,
    /// The inactive group: its effects where enabled.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "a group of the vector table; kde-breeze runs no inactive effects"
        )
    )]
    Inactive,
    /// The disabled group.
    Disabled,
}

/// `KColorUtils::darken` with double amounts.
fn darken(x: QtColor, ky: f64, kc: f64) -> QtColor {
    let mut h = to_hcy(x);
    h.y = norm(h.y * (1.0 - ky));
    h.c = norm(h.c * kc);
    from_hcy(h)
}

/// `KColorUtils::lighten` with double amounts.
fn lighten(x: QtColor, ky: f64, kc: f64) -> QtColor {
    let mut h = to_hcy(x);
    h.y = 1.0 - norm((1.0 - h.y) * (1.0 - ky));
    h.c = 1.0 - norm((1.0 - h.c) * kc);
    from_hcy(h)
}

/// The model colour `c` as the kernels take it.
fn rgba(c: crate::color::Color) -> Rgba {
    [c.r, c.g, c.b, c.a]
}

/// A group's state effects on the stored colour `c` of a role of kind `role_kind`, as
/// KColorScheme applies them: for a foreground or decoration role first the contrast effect
/// against `background` (the set's starting background), then for every kind the intensity
/// effect and the colour effect. The active group has no effects, and the inactive group none
/// unless `effects.enabled`.
fn effects_q(
    c: QtColor,
    background: QtColor,
    group: KdeGroup,
    role_kind: KdeRoleKind,
    effects: &KdeStateEffects,
) -> QtColor {
    let mut x = c;
    match group {
        KdeGroup::Active => return x,
        KdeGroup::Inactive if !effects.enabled => return x,
        KdeGroup::Inactive | KdeGroup::Disabled => {}
    }
    if matches!(role_kind, KdeRoleKind::Foreground | KdeRoleKind::Decoration) {
        let amount = f64::from(effects.contrast_amount);
        x = match effects.contrast {
            KdeContrastEffect::None => x,
            KdeContrastEffect::Fade => mix_q(x, background, amount),
            KdeContrastEffect::Tint => tint_q(x, background, amount),
        };
    }
    let amount = f64::from(effects.intensity_amount);
    x = match effects.intensity {
        KdeIntensityEffect::None => x,
        KdeIntensityEffect::Shade => shade_q(x, amount, 0.0),
        KdeIntensityEffect::Darken => darken(x, amount, 1.0),
        KdeIntensityEffect::Lighten => lighten(x, amount, 1.0),
    };
    let amount = f64::from(effects.color_amount);
    match effects.color {
        KdeColorEffect::None => x,
        KdeColorEffect::Desaturate => darken(x, 0.0, 1.0 - amount),
        KdeColorEffect::Fade => mix_q(x, enter(rgba(effects.color_color)), amount),
        KdeColorEffect::Tint => tint_q(x, enter(rgba(effects.color_color)), amount),
    }
}

/// [`effects_q`] on model colours: the result as Qt stores it, read once.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "kde-breeze's Disabled colours are constants checked against it (N5 derives them)"
    )
)]
pub(crate) fn kde_effects(
    c: Rgba,
    background: Rgba,
    group: KdeGroup,
    role_kind: KdeRoleKind,
    effects: &KdeStateEffects,
) -> Rgba {
    read(effects_q(
        enter(c),
        enter(background),
        group,
        role_kind,
        effects,
    ))
}

/// `KColorUtils::mix(foreground, background, bias)` of a set's foreground role `foreground` and
/// its background `background`, both taken through the disabled group's `effects` first (the
/// foreground's contrast effect against `background`); the two stay in Qt's 16-bit storage until
/// the mix is read once.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "kde-breeze's Disabled colours are constants checked against it (N5 derives them)"
    )
)]
pub(crate) fn kde_disabled_mix(
    foreground: Rgba,
    background: Rgba,
    effects: &KdeStateEffects,
    bias: f64,
) -> Rgba {
    let background = enter(background);
    let disabled = |c: QtColor, kind| effects_q(c, background, KdeGroup::Disabled, kind, effects);
    read(mix_q(
        disabled(enter(foreground), KdeRoleKind::Foreground),
        disabled(background, KdeRoleKind::Background),
        bias,
    ))
}

#[cfg(test)]
mod tests {
    use super::super::vectors::{TestResult, assert_color, boolean, color, number, output, rows};
    use super::*;
    use crate::color::Color;

    fn group(cell: &str) -> Result<KdeGroup, String> {
        match cell {
            "active" => Ok(KdeGroup::Active),
            "inactive" => Ok(KdeGroup::Inactive),
            "disabled" => Ok(KdeGroup::Disabled),
            other => Err(format!("no group `{other}`")),
        }
    }

    fn role_kind(cell: &str) -> Result<KdeRoleKind, String> {
        match cell {
            "foreground" => Ok(KdeRoleKind::Foreground),
            "decoration" => Ok(KdeRoleKind::Decoration),
            "background" => Ok(KdeRoleKind::Background),
            other => Err(format!("no role kind `{other}`")),
        }
    }

    fn intensity(cell: &str) -> Result<KdeIntensityEffect, String> {
        match cell {
            "none" => Ok(KdeIntensityEffect::None),
            "shade" => Ok(KdeIntensityEffect::Shade),
            "darken" => Ok(KdeIntensityEffect::Darken),
            "lighten" => Ok(KdeIntensityEffect::Lighten),
            other => Err(format!("no intensity effect `{other}`")),
        }
    }

    fn color_effect(cell: &str) -> Result<KdeColorEffect, String> {
        match cell {
            "none" => Ok(KdeColorEffect::None),
            "desaturate" => Ok(KdeColorEffect::Desaturate),
            "fade" => Ok(KdeColorEffect::Fade),
            "tint" => Ok(KdeColorEffect::Tint),
            other => Err(format!("no colour effect `{other}`")),
        }
    }

    fn contrast(cell: &str) -> Result<KdeContrastEffect, String> {
        match cell {
            "none" => Ok(KdeContrastEffect::None),
            "fade" => Ok(KdeContrastEffect::Fade),
            "tint" => Ok(KdeContrastEffect::Tint),
            other => Err(format!("no contrast effect `{other}`")),
        }
    }

    #[test]
    fn vectors() -> TestResult {
        let rows = rows(include_str!("../../tests/vectors/kde_effects.tsv"))?;
        assert_eq!(rows.len(), 349, "row count");
        for row in &rows {
            let [r, g, b, a] = color(row.get("color_color")?)?;
            let effects = KdeStateEffects::new(
                boolean(row.get("inactive_enabled")?)?,
                intensity(row.get("intensity")?)?,
                number(row.get("intensity_amount")?)?,
                color_effect(row.get("color")?)?,
                number(row.get("color_amount")?)?,
                Color::new(r, g, b, a),
                contrast(row.get("contrast")?)?,
                number(row.get("contrast_amount")?)?,
            );
            let got = kde_effects(
                color(row.get("c")?)?,
                color(row.get("background")?)?,
                group(row.get("group")?)?,
                role_kind(row.get("role_kind")?)?,
                &effects,
            );
            assert_color(got, output(row.get("result")?)?, row);
        }
        Ok(())
    }

    /// The mix keeps both effects' results in 16 bits: it equals the mix of the two results
    /// read and entered again (each read is exact), and the effects alone are the table's.
    #[test]
    fn the_disabled_mix_is_the_mix_of_the_disabled_roles() {
        let effects = KdeStateEffects::new(
            true,
            KdeIntensityEffect::Darken,
            0.1,
            KdeColorEffect::None,
            0.0,
            Color::from_srgb8(56, 56, 56, 255),
            KdeContrastEffect::Fade,
            0.65,
        );
        let (text, window) = (
            [35.0 / 255.0, 38.0 / 255.0, 41.0 / 255.0, 1.0],
            [239.0 / 255.0, 240.0 / 255.0, 241.0 / 255.0, 1.0],
        );
        let disabled = |c, kind| kde_effects(c, window, KdeGroup::Disabled, kind, &effects);
        let want = read(mix_q(
            enter(disabled(text, KdeRoleKind::Foreground)),
            enter(disabled(window, KdeRoleKind::Background)),
            0.15,
        ));
        assert_eq!(kde_disabled_mix(text, window, &effects, 0.15), want);
    }
}
