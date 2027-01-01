//! The values the model always holds a number or a colour for, although a
//! platform may state none (KDE spec §2.1): [`RequiredValue`], the theme's
//! private set of those its builder calls unstated, and
//! [`ResolvedTheme::states`].

use super::color::Color;
use super::roles::StatusKind;
use super::widgets::ResolvedTheme;

/// A value the model always holds a number or a colour for, although a
/// platform may state none.
///
/// Where the preset in hand states none, the theme holds the variant's
/// default, one constant per variant and the same for every preset, and
/// [`ResolvedTheme::states`] answers `false` for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum RequiredValue {
    /// `spinner.stroke_width`. Its default is
    /// [`DEFAULT_SPINNER_STROKE_WIDTH`](Self::DEFAULT_SPINNER_STROKE_WIDTH).
    SpinnerStrokeWidth,
    /// `spinner.min_diameter`. Its default is
    /// [`DEFAULT_SPINNER_MIN_DIAMETER`](Self::DEFAULT_SPINNER_MIN_DIAMETER).
    SpinnerMinDiameter,
    /// The `foreground` of a status role: text on that solid status colour,
    /// asked and stated for each of the four by itself. Its default is
    /// [`DEFAULT_ERROR_FOREGROUND`](Self::DEFAULT_ERROR_FOREGROUND),
    /// [`DEFAULT_WARNING_FOREGROUND`](Self::DEFAULT_WARNING_FOREGROUND),
    /// [`DEFAULT_SUCCESS_FOREGROUND`](Self::DEFAULT_SUCCESS_FOREGROUND) or
    /// [`DEFAULT_INFORMATION_FOREGROUND`](Self::DEFAULT_INFORMATION_FOREGROUND).
    StatusForeground(StatusKind),
    /// `colors.shadow`: one colour for every shadow, where a platform states
    /// each part's own (gnome.md 1.9). Its default is
    /// [`DEFAULT_SHADOW`](Self::DEFAULT_SHADOW).
    ShadowColor,
}

/// A required value as the theme holds it.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Held {
    Number(f32),
    Colour(Color),
}

impl RequiredValue {
    /// The default of [`SpinnerStrokeWidth`](Self::SpinnerStrokeWidth): 2,
    /// the ring of libadwaita's spinner at its least size, 16 px (KDE spec
    /// §2.1). libadwaita 1.10.0 `src/adw-spinner-paintable.c:318`, in
    /// `calculate_line_width`: `double stroke = radius / 8.0; /* 2px for
    /// 16px */`, called with the diameter (`calculate_line_width (radius *
    /// 2, weight)`, `:344`).
    pub const DEFAULT_SPINNER_STROKE_WIDTH: f32 = 2.0;

    /// The default of [`SpinnerMinDiameter`](Self::SpinnerMinDiameter): 16,
    /// the least size of libadwaita's spinner (KDE spec §2.1). libadwaita
    /// 1.10.0 `src/adw-spinner-paintable.c:18`: `MIN_RADIUS 8`, a least
    /// diameter of 16.
    pub const DEFAULT_SPINNER_MIN_DIAMETER: f32 = 16.0;

    /// The default foreground of an error: `destructive_fg_color`, white
    /// (libadwaita 1.10.0 `src/stylesheet/_colors.scss:13`).
    pub const DEFAULT_ERROR_FOREGROUND: Color = Color::WHITE;

    /// The default foreground of a warning: `warning_fg_color`, #000000cc
    /// (libadwaita 1.10.0 `src/stylesheet/_colors.scss:20`: `@define-color
    /// warning_fg_color RGB(0 0 0 / 80%);`).
    pub const DEFAULT_WARNING_FOREGROUND: Color = Color::new(0.0, 0.0, 0.0, 0.8);

    /// The default foreground of a success: `success_fg_color`, white
    /// (libadwaita 1.10.0 `src/stylesheet/_colors.scss:17`).
    pub const DEFAULT_SUCCESS_FOREGROUND: Color = Color::WHITE;

    /// The default foreground of information: `accent_fg_color`, white
    /// (libadwaita 1.10.0 `adw-style-manager.c:161`).
    pub const DEFAULT_INFORMATION_FOREGROUND: Color = Color::WHITE;

    /// The default shadow colour: #00000017, the strongest of the three
    /// shadows round libadwaita's menu (gnome-rows.md GN-47).
    pub const DEFAULT_SHADOW: Color = Color::new(0.0, 0.0, 0.0, 23.0 / 255.0);

    /// The crate's named default of this value.
    fn default_value(self) -> Held {
        match self {
            Self::SpinnerStrokeWidth => Held::Number(Self::DEFAULT_SPINNER_STROKE_WIDTH),
            Self::SpinnerMinDiameter => Held::Number(Self::DEFAULT_SPINNER_MIN_DIAMETER),
            Self::StatusForeground(StatusKind::Error) => {
                Held::Colour(Self::DEFAULT_ERROR_FOREGROUND)
            }
            Self::StatusForeground(StatusKind::Warning) => {
                Held::Colour(Self::DEFAULT_WARNING_FOREGROUND)
            }
            Self::StatusForeground(StatusKind::Success) => {
                Held::Colour(Self::DEFAULT_SUCCESS_FOREGROUND)
            }
            Self::StatusForeground(StatusKind::Information) => {
                Held::Colour(Self::DEFAULT_INFORMATION_FOREGROUND)
            }
            Self::ShadowColor => Held::Colour(Self::DEFAULT_SHADOW),
        }
    }

    /// This value as `theme` holds it.
    fn held(self, theme: &ResolvedTheme) -> Held {
        match self {
            Self::SpinnerStrokeWidth => Held::Number(theme.spinner.stroke_width),
            Self::SpinnerMinDiameter => Held::Number(theme.spinner.min_diameter),
            Self::StatusForeground(kind) => Held::Colour(theme.colors.status(kind).foreground),
            Self::ShadowColor => Held::Colour(theme.colors.shadow),
        }
    }

    /// The bit of this value in [`Unstated`].
    fn bit(self) -> u8 {
        match self {
            Self::SpinnerStrokeWidth => 1 << 0,
            Self::SpinnerMinDiameter => 1 << 1,
            Self::StatusForeground(StatusKind::Error) => 1 << 2,
            Self::StatusForeground(StatusKind::Warning) => 1 << 3,
            Self::StatusForeground(StatusKind::Success) => 1 << 4,
            Self::StatusForeground(StatusKind::Information) => 1 << 5,
            Self::ShadowColor => 1 << 6,
        }
    }
}

/// The required values a theme's builder calls unstated; empty: every one
/// stated.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Unstated(u8);

impl Unstated {
    /// `value` added to the set.
    pub(crate) fn insert(&mut self, value: RequiredValue) {
        self.0 |= value.bit();
    }

    /// `value` taken out of the set.
    pub(crate) fn remove(&mut self, value: RequiredValue) {
        self.0 &= !value.bit();
    }

    /// Whether `value` is in the set.
    pub(crate) fn contains(self, value: RequiredValue) -> bool {
        self.0 & value.bit() != 0
    }
}

impl ResolvedTheme {
    /// Whether the theme states `value`; `false` where it holds the crate's
    /// named default ([`RequiredValue`]) because its preset states none.
    ///
    /// A palette, a patch or a theme file that sets the value makes it
    /// stated, also where it sets exactly the default; so does a transform
    /// that changes it.
    #[must_use]
    pub fn states(&self, value: RequiredValue) -> bool {
        !(self.unstated.contains(value) && value.held(self) == value.default_value())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Preset, Theme, ThemeContext, ThemePatch};

    const ALL: [RequiredValue; 7] = [
        RequiredValue::SpinnerStrokeWidth,
        RequiredValue::SpinnerMinDiameter,
        RequiredValue::StatusForeground(StatusKind::Error),
        RequiredValue::StatusForeground(StatusKind::Warning),
        RequiredValue::StatusForeground(StatusKind::Success),
        RequiredValue::StatusForeground(StatusKind::Information),
        RequiredValue::ShadowColor,
    ];

    /// kde-breeze light with every required value in the set and holding its
    /// default.
    fn all_unstated() -> ResolvedTheme {
        let mut theme = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
        for value in ALL {
            theme.unstated.insert(value);
        }
        theme.spinner.stroke_width = RequiredValue::DEFAULT_SPINNER_STROKE_WIDTH;
        theme.spinner.min_diameter = RequiredValue::DEFAULT_SPINNER_MIN_DIAMETER;
        theme.colors.error.foreground = RequiredValue::DEFAULT_ERROR_FOREGROUND;
        theme.colors.warning.foreground = RequiredValue::DEFAULT_WARNING_FOREGROUND;
        theme.colors.success.foreground = RequiredValue::DEFAULT_SUCCESS_FOREGROUND;
        theme.colors.info.foreground = RequiredValue::DEFAULT_INFORMATION_FOREGROUND;
        theme.colors.shadow = RequiredValue::DEFAULT_SHADOW;
        theme
    }

    #[test]
    fn the_warning_s_default_is_black_at_80_percent() {
        assert_eq!(
            RequiredValue::DEFAULT_WARNING_FOREGROUND.to_srgb8(),
            [0, 0, 0, 0xcc]
        );
        assert_eq!(
            RequiredValue::DEFAULT_WARNING_FOREGROUND,
            Color::from_srgb8(0, 0, 0, 0xcc)
        );
    }

    #[test]
    fn the_shadow_s_default_is_the_strongest_of_the_menu_s_three() {
        assert_eq!(
            RequiredValue::DEFAULT_SHADOW,
            Color::from_srgb8(0, 0, 0, 0x17)
        );
    }

    #[test]
    fn the_bits_are_distinct() {
        let mut seen = 0_u8;
        for value in ALL {
            assert_eq!(seen & value.bit(), 0, "{value:?}");
            seen |= value.bit();
        }
    }

    /// Every preset but kde-breeze, adwaita and macOS' states every value; kde-breeze states the
    /// shadow's colour alone (KDE spec §2.1; kde-more.md K5), adwaita every value but that one
    /// (gnome.md 1.9), and macOS' every value but a ring's width, its spinner being spokes, and the
    /// text on a status colour (macos.md 79; measured/macos.md R3).
    #[test]
    fn every_preset_but_kde_breeze_adwaita_and_macos_states_every_value() {
        for preset in Preset::ALL {
            for ctx in [ThemeContext::light(), ThemeContext::dark()] {
                let theme = Theme::preset(*preset).resolve(&ctx);
                for value in ALL {
                    let shadow = value == RequiredValue::ShadowColor;
                    let stated = match preset {
                        Preset::KdeBreeze => shadow,
                        Preset::Adwaita => !shadow,
                        Preset::MacosMonterey | Preset::MacosTahoe | Preset::MacosGoldenGate => {
                            !matches!(
                                value,
                                RequiredValue::SpinnerStrokeWidth
                                    | RequiredValue::StatusForeground(_)
                            )
                        }
                        _ => true,
                    };
                    assert_eq!(theme.states(value), stated, "{preset:?} {value:?}");
                }
            }
        }
    }

    #[test]
    fn a_value_in_the_set_at_its_default_is_unstated() {
        let theme = all_unstated();
        for value in ALL {
            assert!(!theme.states(value), "{value:?}");
        }
    }

    #[test]
    fn a_value_in_the_set_that_differs_from_its_default_is_stated() {
        let mut theme = all_unstated();
        theme.spinner.stroke_width = 3.0;
        theme.colors.warning.foreground = Color::WHITE;
        assert!(theme.states(RequiredValue::SpinnerStrokeWidth));
        assert!(theme.states(RequiredValue::StatusForeground(StatusKind::Warning)));
        assert!(!theme.states(RequiredValue::SpinnerMinDiameter));
    }

    #[test]
    fn a_patch_that_sets_the_default_states_it() {
        let mut theme = all_unstated();
        let patch = ThemePatch::new()
            .widget_rules(
                crate::WidgetPatchMap::new().spinner(
                    crate::SpinnerPatch::new()
                        .stroke_width(RequiredValue::DEFAULT_SPINNER_STROKE_WIDTH),
                ),
            )
            .color_overrides(
                crate::ColorPatch::new().info(crate::StatusPatch::new().foreground(Color::WHITE)),
            );
        theme.apply_patch(&patch);
        assert!(theme.states(RequiredValue::SpinnerStrokeWidth));
        assert!(theme.states(RequiredValue::StatusForeground(StatusKind::Information)));
        assert!(!theme.states(RequiredValue::SpinnerMinDiameter));
        assert!(!theme.states(RequiredValue::StatusForeground(StatusKind::Error)));
    }

    #[test]
    fn a_patch_that_sets_the_shadow_s_default_states_it() {
        let shadow = |color| {
            let mut theme = all_unstated();
            theme.apply_patch(
                &ThemePatch::new().color_overrides(crate::ColorPatch::new().shadow(color)),
            );
            (
                theme.states(RequiredValue::ShadowColor),
                theme.colors.shadow,
            )
        };
        let default = RequiredValue::DEFAULT_SHADOW;
        assert_eq!(shadow(default), (true, default));
        let not_finite = Color::new(f32::NAN, 0.0, 0.0, 1.0);
        assert_eq!(shadow(not_finite), (false, default));
    }

    #[test]
    fn a_patch_value_that_is_not_finite_is_not_applied_and_states_nothing() {
        let mut theme = all_unstated();
        let patch = ThemePatch::new().widget_rules(
            crate::WidgetPatchMap::new().spinner(crate::SpinnerPatch::new().min_diameter(f32::NAN)),
        );
        theme.apply_patch(&patch);
        assert!(!theme.states(RequiredValue::SpinnerMinDiameter));
    }
}
