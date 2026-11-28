//! The items most applications use, for a glob import:
//!
//! ```rust
//! use native_theme::prelude::*;
//!
//! let resolved = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::dark());
//! let hovered = resolved.button.body(WidgetState::HOVER);
//! let pill = resolved
//!     .button
//!     .body(ButtonQuery::primary().pill().size(ControlSize::Large));
//! ```
//!
//! They are the theme ([`Theme`], [`Preset`]), its layers ([`Palette`],
//! [`ThemePatch`], [`Color`]), the context it is resolved for
//! ([`ThemeContext`]), the result ([`ResolvedTheme`]) and the queries most
//! drawing asks it ([`WidgetState`], [`ButtonQuery`], [`ControlSize`]), the
//! user's accessibility settings ([`AccessibilityPreferences`]), and the
//! crate's [`Error`] and [`Result`]: what the crate's smoke target,
//! `tests/prelude_smoke.rs`, needs, and what of 0.7.2's prelude is still
//! there. `Result` here takes one parameter, the value, so a glob import of
//! the prelude hides the standard library's two-parameter `Result` in that
//! scope.

pub use crate::{
    AccessibilityPreferences, ButtonQuery, Color, ControlSize, Error, Palette, Preset,
    ResolvedTheme, Result, Theme, ThemeContext, ThemePatch, WidgetState,
};
