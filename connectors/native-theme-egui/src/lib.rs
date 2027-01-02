//! egui toolkit connector for native-theme (target: **egui 0.38.0**). In this crate's
//! documentation and comments, an egui-family line cited without a version, written before
//! 0.7.2, is egui 0.36.2's. An egui-family line cited without a version, written from 0.7.2
//! to 0.8.1, is egui 0.37.0's.
//!
//! `native-theme-egui` themes an egui application from a [`native_theme`] theme: the OS's
//! own, read at run time, or one of native-theme's bundled presets. One call,
//! [`ThemeAtlas::install`], gives every widget the theme's colours, strokes, radii, spacing
//! and text sizes with no further code. The values that belong to one kind of widget — an
//! input's border, a checkbox's checked fill, a menu's items — reach the widgets the
//! application puts in that widget's role scope ([`NativeThemeUiExt::native_scope`]):
//! egui's `Style` holds one set of widget visuals per interaction state (inactive, hovered,
//! active, …), shared by every kind of widget, so one global `Style` cannot hold them all.
//!
//! The companion crate `native-theme-egui-widgets` draws, from the same installed atlas,
//! the widgets no `Style` can make look native: a switch, a segmented control, and a
//! slider, spinner, links, drop-down, radio button, progress bar and expander drawn as the
//! theme states them.
//!
//! # Spec citations
//!
//! A `spec §N` in these docs cites section N of the connector's design specification,
//! [`docs/archive/todo_v0.6.0_egui-connector-spec.md`](https://github.com/tiborgats/native-theme/blob/main/docs/archive/todo_v0.6.0_egui-connector-spec.md)
//! in the repository; the published crate does not include it. The mapping document below
//! cites the same document by bare section numbers, as its preamble says.
//!
//! # Quick start
//!
//! A bundled preset with a bundled palette laid over it: the preset's geometry and fonts in
//! the palette's colours. A palette locks both schemes to its own (`catppuccin-mocha` is
//! dark), so both scheme slots resolve dark; each slot is resolved for an active and an
//! inactive window, whose title-bar frame it fills from, and [`to_theme`] builds one atlas
//! of the four:
//!
//! ```rust,no_run
//! use native_theme_egui::egui::{self, ThemePreference};
//! use native_theme_egui::native_theme::{Palette, Preset, Theme, ThemeContext};
//!
//! fn install_preset(ctx: &egui::Context) -> Result<(), Box<dyn std::error::Error>> {
//!     let palette = Palette::from_name("catppuccin-mocha").ok_or("not a bundled palette")?;
//!     let theme = Theme::preset(Preset::Material3).with_palette(palette);
//!     let [light, light_inactive, dark, dark_inactive] = [
//!         ThemeContext::light(),
//!         ThemeContext::light().with_window_active(false),
//!         ThemeContext::dark(),
//!         ThemeContext::dark().with_window_active(false),
//!     ]
//!     .map(|context| Box::new(theme.resolve(&context)));
//!     native_theme_egui::to_theme(&light, &light_inactive, &dark, &dark_inactive)?
//!         .install(ctx);
//!     ctx.set_theme(ThemePreference::Dark);
//!     Ok(())
//! }
//! ```
//!
//! The OS theme is installed the same way from `Theme::from_system_or_default()`, resolved
//! in each scheme with the context it carries (`Theme::context`), told the window's scale and,
//! on Linux, its display backend (`ThemeContext::with_display_scale`, `with_display_backend`),
//! as the README's Quick start does.
//!
//! The crate's README covers the rest: the OS theme in both schemes, the window background
//! under eframe, the per-widget geometry, fonts and icons, the features, accessibility, the
//! runtime theme change, custom, role and animated icons, the limits and the semver rules.
//!
//! # Limits
//!
//! Every native home this crate cannot reach is a `mapping.toml` row marked `unmappable`;
//! the mapping document below lists them all.

#![warn(missing_docs)]
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]
#![deny(clippy::indexing_slicing)]
#![deny(clippy::panic)]
#![deny(clippy::unreachable)]
#![deny(clippy::todo)]
#![deny(clippy::unimplemented)]
#![doc = include_str!("mapping.md")]

mod accessors;
mod atlas;
mod caret;
mod caret_typing;
#[cfg(test)]
mod compat;
#[cfg(test)]
mod contract;
pub mod convert;
mod ext;
mod fades;
pub mod fonts;
mod mapping;
// The freedesktop icon-theme fixture the tests run in a child process.
#[cfg(all(test, target_os = "linux", feature = "system-icons"))]
use native_theme_test_fixtures as icon_fixture;
pub mod icons;
#[cfg(test)]
mod install_tests;
#[cfg(test)]
mod known_notes;
#[cfg(test)]
mod mapping_doc;
#[cfg(test)]
mod mapping_tests;
mod own_progress;
mod own_slider;
mod part_box;
pub mod pixels;
mod plugin;
mod popups;
mod press_focus;
mod roles;
mod scroll;
mod search_match;
mod shadow;
mod side_panel;
mod splitter;
mod style;
#[cfg(test)]
mod style_diff;
mod tooltip;
mod vectors;
#[cfg(feature = "watch")]
mod watch;
pub mod widgets;
mod window_title;

pub use accessors::DefaultButton;
pub use atlas::Note;
pub use atlas::{Builder, ThemeAtlas};
pub use ext::{NativeThemeUiExt, menu_bar_modifier, role_modifier};
pub use fades::{Blend, FlagFades, Motion, fade, fade_from};
pub use mapping::*;
pub use part_box::{PixelGrid, needs_part_box, part_box, part_fill, shadow_corners};
pub use plugin::{
    focus_as_before_press, focus_by_key, focus_in_time, focus_item_moved, register_focus_container,
    register_focus_item, register_focus_shape, ring_as_editable_combo_box,
};
pub use popups::{
    consume_outside_press, context_menu_place, context_menu_place_by_key, dialog_scale,
    draw_layer_at, draw_layer_scaled_at, grow_popup_from, linger_popup, place_popup,
    register_popup,
};
pub use press_focus::keep_focus_at_press;
pub use roles::{PanelSide, Role, RoleVariant, Surface, TextRole};
pub use scroll::{ScrollBars, press_focuses_view, scroll_bar_focuses_view};
pub use search_match::highlight_matches;
pub use shadow::{Under, corners_of, edge_cover, inside_line, shadow_shape, shadow_shape_on};
pub use side_panel::sidebar_panel;
pub use splitter::splitter_grip;
pub use tooltip::{NativeThemeResponseExt, native_tooltip};
#[cfg(feature = "watch")]
pub use watch::{RebuildError, ThemeWatcher};
pub use window_title::window_title;
#[cfg(test)]
mod tripwires;

// ---- toolkit and source-crate re-exports -----------------------------------
// Both are re-exported so a downstream `Cargo.toml` need not add a second
// dependency on either crate, whose version could drift from the connector's.
// Two `egui` versions in one graph produce "expected `egui::Style`, found
// `egui::Style`", which is the single most common downstream failure with a
// toolkit connector.
pub use egui;
pub use native_theme;

// ---- convenience re-exports ------------------------------------------------
// RULE: the crate root re-exports no name that also exists at `egui`'s root.
// Three native-theme names are therefore deliberately NOT here:
//   * the 8-bit colour `convert::Rgba` stays in `convert` (egui/src/lib.rs:442, opposite colour space)
//   * `native_theme::icons::IconData` -> `icons::IconData` (egui/src/viewport.rs:183)
//   * `native_theme::Theme`           -> reachable as `native_theme::Theme`
//                                        (egui/src/lib.rs:483 already exports `Theme`)
pub use native_theme::AccessibilityPreferences;
pub use native_theme::icons::{AnimatedIcon, IconProvider, IconRole, IconSet, TransformAnimation};
pub use native_theme::{Error, FontStyle, Result};

#[cfg(target_os = "linux")]
pub use native_theme::detect::LinuxDesktop;

/// The README's code blocks, compiled as doctests so they cannot drift from the API; the
/// runtime-theme-change block needs feature `watch`, and the fonts block `system-fonts`.
#[cfg(all(doctest, feature = "watch", feature = "system-fonts"))]
#[doc = include_str!("../README.md")]
pub struct ReadmeDoctests;
