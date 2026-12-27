//! The icon set, icon theme and icon sizes of a resolved theme.

use std::sync::Arc;

use crate::IconSet;

/// The icons of a resolved theme.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct IconThemeSpec {
    /// The icon set.
    pub set: IconSet,
    /// The freedesktop icon theme: the system's where it states one (on KDE
    /// in both schemes, as KDE has one icon theme setting; on GNOME where the
    /// system was read in the theme's scheme), else the preset's, matched to
    /// the scheme (e.g. `breeze` or `breeze-dark`).
    pub theme: Option<Arc<str>>,
    /// Whether `theme` was explicitly stated by a preset, override, or patch
    /// (`true`), or detected at run time (`false`).
    pub theme_explicit: bool,
    /// The icon sizes.
    pub sizes: IconSizes,
    /// Whether the platform draws the classes of an icon's
    /// `current-color-scheme` style sheet in the theme's colours
    /// ([`IconColors::from_theme`](crate::icons::IconColors::from_theme)):
    /// `Some(false)` where it draws them in the colours the icon's file
    /// gives (`kde-breeze` under an empty `[Icons] Theme`, kde-more.md K726),
    /// `Some(true)` where it draws them in the theme's (`kde-breeze` under a
    /// named or unwritten one, K985); `None` where no source states it.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub follows_scheme: Option<bool>,
}

/// The icon sizes, in logical pixels; each is `None` where unstated.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct IconSizes {
    /// Toolbar buttons' icons.
    pub toolbar: Option<f32>,
    /// Small icons for inline use. Under `kde-breeze` a tool button outside
    /// a tool bar (a status bar's, a date picker's steps) takes this size
    /// where a tool bar's takes [`toolbar`](Self::toolbar) (kde-more.md
    /// K272, K812: 16 against 22); Breeze's push button's icon size is 16
    /// too (K812), so these reads do not tell the small size from the
    /// button's. Under every other preset no source states a stand-alone
    /// tool button's icon size, and a connector lays its toolkit's own.
    pub small: Option<f32>,
    /// Large icons for menus and lists.
    pub large: Option<f32>,
    /// Dialog buttons' icons.
    pub dialog: Option<f32>,
    /// Panel headers' icons.
    pub panel: Option<f32>,
}

impl IconSizes {
    /// Icon sizes of these fields.
    #[must_use]
    pub fn new(
        toolbar: Option<f32>,
        small: Option<f32>,
        large: Option<f32>,
        dialog: Option<f32>,
        panel: Option<f32>,
    ) -> Self {
        Self {
            toolbar,
            small,
            large,
            dialog,
            panel,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icon_sizes_constructor() {
        let s = IconSizes::new(Some(22.0), Some(16.0), None, Some(32.0), None);
        assert_eq!(s.toolbar, Some(22.0));
        assert_eq!(s.small, Some(16.0));
        assert_eq!(s.large, None);
        assert_eq!(s.dialog, Some(32.0));
        assert_eq!(s.panel, None);
    }

    #[test]
    fn icon_sizes_default_states_nothing() {
        let IconSizes {
            toolbar,
            small,
            large,
            dialog,
            panel,
        } = IconSizes::default();
        for size in [toolbar, small, large, dialog, panel] {
            assert_eq!(size, None);
        }
    }
}
