//! Button variants and a switch colour that carry the platform's state colours
//! where gpui-component's own variants and defaults cannot.
//!
//! gpui-component paints a flat button's hover from a token that means something
//! else. A standalone `.ghost()` button hovers with `tokens.accent`, the
//! item-highlight colour of menus and lists (`src/button/button.rs:1210-1217`);
//! an [`InputGroupButton`](gpui_component::input::InputGroupButton) hovers with
//! `muted`, the subdued-surface colour of `Kbd`, code blocks and chat bubbles
//! (`src/input/group.rs:556-595`). Both readings are hardcoded, and both tokens
//! are mapped correctly for what they are, so no theme value can make either
//! button hover the way the platform's buttons do: under KDE Breeze the first
//! turns the menu's hover tint, the focus colour at 30 % in both modes,
//! and the second a grey barely distinguishable from the field, while ordinary
//! buttons keep their resting fill, as Breeze's do; Breeze marks hover by outline.
//!
//! `ButtonVariants::custom` is upstream's supported seam for exactly this, and
//! it reaches both widgets: a custom variant replaces `.ghost()` on a `Button`,
//! and makes `InputGroupButton` skip its in-group repaint
//! (`src/input/group.rs:556-557`). Buttons gpui-component builds internally
//! (a dialog's close button, calendar navigation, the tab bar) stay upstream
//! work; see "Upstream PR candidates" in `docs/todo.md`.
//!
//! A checked `Switch` is the same case at another seam: upstream fills its
//! track with `tokens.primary` unless `Switch::color` hands it a colour, and
//! `ThemeColor` has no checked-switch field the connector could fill, so
//! [`next::variants::switch_color`](crate::next::variants::switch_color)
//! reads the platform's from the model.
//!
//! Upstream citations are gpui-component 0.9.1's, but where one names its version.

use gpui::{App, Hsla};
use gpui_component::ActiveTheme as _;
use gpui_component::button::ButtonCustomVariant;

use crate::colors::rgba_to_hsla;
use crate::{ActiveNativeTheme as _, Native};

/// A flat button with the platform's button state colours: transparent when
/// idle, exactly like upstream's `.ghost()`, but hovering and pressing with the
/// colours every other button of the installed theme uses.
///
/// ```no_run
/// use gpui_kit::component::{IconName, button::{Button, ButtonVariants as _}, input::InputGroupButton};
/// use native_theme_gpui::variants;
/// # fn f(cx: &gpui_kit::App) {
/// // Instead of `.ghost()`, on a button and on a button inside an input group:
/// Button::new("close").icon(IconName::Close).custom(variants::ghost_button(cx));
/// InputGroupButton::new("copy").label("Copy").custom(variants::ghost_button(cx));
/// # }
/// ```
///
/// Read from the installed theme at call time: `secondary_foreground`,
/// `secondary_hover` and `secondary_active`, which [`apply`](crate::apply)
/// fills from `button.font.color`, `button.hover_background` and, where
/// stated, `button.active_background` (else derived from the button's
/// background), so a button built in `render` follows a light/dark switch.
/// The label keeps its colour on hover, as docs/platform-facts.md records
/// for all four platforms (§2.3, `hover_text_color`).
#[must_use]
pub fn ghost_button(cx: &App) -> ButtonCustomVariant {
    let theme = cx.theme();
    ButtonCustomVariant::new(cx)
        .foreground(theme.secondary_foreground)
        .hover(theme.secondary_hover)
        .active(theme.secondary_active)
}

/// [`next::variants::bordered_button`](crate::next::variants::bordered_button)
/// of the hover border `hover_border`.
pub(crate) fn bordered_button_from(
    hover_border: Option<Hsla>,
    cx: &App,
) -> Option<ButtonCustomVariant> {
    hover_border.map(|c| {
        let theme = cx.theme();
        ButtonCustomVariant::new(cx)
            .color(c)
            .foreground(theme.button_foreground)
            .hover(theme.button_hover)
            .active(theme.button_active)
            .shadow(false)
    })
}

/// The toolbar button states the theme states, each `None` where it states
/// none: what [`toolbar_button`] gives its variant.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ToolbarButtonStates {
    /// `toolbar.button_hover_background`.
    pub hover: Option<Hsla>,
    /// `toolbar.button_hover_border_color`.
    pub hover_border: Option<Hsla>,
    /// `toolbar.button_active_background`.
    pub active: Option<Hsla>,
}

/// The toolbar button states of `n`'s theme.
pub(crate) fn toolbar_button_states(n: Native<'_>) -> ToolbarButtonStates {
    let t = &n.resolved.toolbar;
    ToolbarButtonStates {
        hover: t.button_hover_background.map(rgba_to_hsla),
        hover_border: t.button_hover_border_color.map(rgba_to_hsla),
        active: t.button_active_background.map(rgba_to_hsla),
    }
}

/// A toolbar's flat button: [`ghost_button`] with the platform's toolbar
/// button states where the installed native theme states them.
///
/// ```no_run
/// use gpui_kit::component::{IconName, button::{Button, ButtonVariants as _}, toolbar::Toolbar};
/// use native_theme_gpui::variants;
/// # fn f(cx: &gpui_kit::App) {
/// let copy = Button::new("copy").icon(IconName::Copy).custom(variants::toolbar_button(cx));
/// // `content`, not `child`: `child` would make it a `.ghost()` again.
/// let toolbar = Toolbar::new("tools").content(copy);
/// # }
/// ```
///
/// A toolbar button is a variant of its own because the platform states a
/// toolbar button's hover, pressed and checked colours apart from a flat
/// button's (`toolbar.button_hover_background`, `button_active_background`,
/// `button_checked_background`). Where the theme states one of the first two
/// it replaces [`ghost_button`]'s token; with none, or no native theme
/// installed, the variant is [`ghost_button`]'s.
///
/// Where the theme states the hover outline,
/// `toolbar.button_hover_border_color`, it is the variant's `color`, which
/// upstream draws as the border in every state. So the variant goes with its
/// companion [`geometry::toolbar_button_rest`](crate::geometry::toolbar_button_rest):
/// without it upstream mixes that colour toward transparent into the
/// button's fill at rest (gpui-component 0.10.0 `button/button.rs:1044`) and
/// lays out no border width for a custom variant (0.10.0
/// `button/button.rs:727-732`), so the button is tinted at rest and no edge
/// shows under the pointer. The caller pads the Button with
/// `button.border.padding`, which that builder assumes, and then refines it
/// with the builder.
///
/// A checked toolbar button (`Button::selected(true)`) takes
/// [`geometry::toolbar_button_checked`](crate::geometry::toolbar_button_checked)
/// after the rest refinement: a custom variant fills a selected Button with
/// its pressed colour and has no checked colour of its own, and upstream
/// replays every refinement over the selected state, so the rest one applied
/// last would cover the checked fill.
///
/// Such a Button goes into gpui-component's `Toolbar` or `ToolbarGroup` by
/// `content(..)`, not `child(..)`: `child` prepares a Button for the toolbar
/// by `.ghost().compact()` (gpui-component 0.10.0 `toolbar.rs:17-22`,
/// `:71-74`; `button/button.rs:597-599`), which replaces the custom variant
/// (`with_variant`, 0.10.0 `button/button.rs:603-606`).
#[must_use]
pub fn toolbar_button(cx: &App) -> ButtonCustomVariant {
    toolbar_button_from(cx.native().map(toolbar_button_states), cx)
}

/// [`toolbar_button`] of the toolbar button states `states`, `None` where no
/// native theme is installed.
pub(crate) fn toolbar_button_from(
    states: Option<ToolbarButtonStates>,
    cx: &App,
) -> ButtonCustomVariant {
    let variant = ghost_button(cx);
    let Some(states) = states else {
        return variant;
    };
    let variant = match states.hover {
        Some(hover) => variant.hover(hover),
        None => variant,
    };
    let variant = match states.active {
        Some(active) => variant.active(active),
        None => variant,
    };
    match states.hover_border {
        Some(edge) => variant.color(edge),
        None => variant,
    }
}

/// What [`next::variants::default_button`](crate::next::variants::default_button)
/// gives its variant where the theme gives a dialog's default button a look
/// of its own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct DefaultButtonStates {
    /// `button.default_button_background`: the fill under the pointer.
    pub hover: Hsla,
    /// `button.default_button_text_color`, else `button.font.color`: the
    /// label in every state.
    pub foreground: Hsla,
    /// `button.hover_border_color`, else the default button's frame,
    /// `button.default_button_border_color`, else `button.border.color`: the
    /// border hovered and pressed.
    pub hover_frame: Hsla,
}

/// [`next::variants::default_button`](crate::next::variants::default_button)
/// of the default button states `states`.
pub(crate) fn default_button_from(
    states: Option<DefaultButtonStates>,
    cx: &App,
) -> Option<ButtonCustomVariant> {
    states.map(|s| {
        ButtonCustomVariant::new(cx)
            .color(s.hover_frame)
            .foreground(s.foreground)
            .hover(s.hover)
            .active(cx.theme().button_active)
            .shadow(false)
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use gpui::TestAppContext;
    use native_theme::AccessibilityPreferences;

    /// The hover is the platform's own `button.hover_background`, taken here
    /// from the resolved theme rather than from the installed one, and it is
    /// neither of the two tokens upstream would have painted a flat button
    /// with. kde-breeze is the input because all three colours differ there;
    /// if a preset change ever makes them equal, the `assert_ne!`s say so.
    #[gpui::test]
    fn ghost_button_hovers_with_the_platforms_button_hover(cx: &mut TestAppContext) {
        let prefs = AccessibilityPreferences::default();
        let (theme, resolved) =
            crate::from_preset("kde-breeze", false, &prefs).expect("preset should load");
        cx.update(|cx| {
            gpui_component::init(cx);
            crate::apply(theme, &resolved, &prefs, cx);

            let native = ButtonCustomVariant::new(cx)
                .foreground(rgba_to_hsla(resolved.button.font.color))
                .hover(rgba_to_hsla(resolved.button.hover_background))
                .active(cx.theme().secondary_active);
            assert_eq!(ghost_button(cx), native);

            let like_upstreams_ghost = native.hover(cx.theme().accent);
            let like_upstreams_addon = native.hover(cx.theme().muted);
            assert_ne!(ghost_button(cx), like_upstreams_ghost);
            assert_ne!(ghost_button(cx), like_upstreams_addon);
        });
    }

    /// Built in `render`, the variant follows a mode switch: the dark theme's
    /// button hover replaces the light one's.
    #[gpui::test]
    fn ghost_button_follows_the_installed_theme(cx: &mut TestAppContext) {
        let prefs = AccessibilityPreferences::default();
        cx.update(|cx| {
            gpui_component::init(cx);
            let (light, resolved) =
                crate::from_preset("kde-breeze", false, &prefs).expect("light variant");
            crate::apply(light, &resolved, &prefs, cx);
            let in_light = ghost_button(cx);

            let (dark, resolved) =
                crate::from_preset("kde-breeze", true, &prefs).expect("dark variant");
            crate::apply(dark, &resolved, &prefs, cx);
            assert_ne!(ghost_button(cx), in_light);
            assert_eq!(
                ghost_button(cx),
                ButtonCustomVariant::new(cx)
                    .foreground(cx.theme().secondary_foreground)
                    .hover(cx.theme().secondary_hover)
                    .active(cx.theme().secondary_active)
            );
        });
    }

    /// `toolbar_button` takes the toolbar's states where the installed theme
    /// states them: kde-breeze light hovers transparent, presses in
    /// #3daee94d and draws its outline as the variant's colour; macos-tahoe,
    /// which states none of the three, keeps `ghost_button`'s tokens.
    #[gpui::test]
    fn toolbar_button_takes_the_toolbars_states(cx: &mut TestAppContext) {
        use native_theme::color::Rgba;
        let prefs = AccessibilityPreferences::default();
        cx.update(|cx| {
            gpui_component::init(cx);
            let loaded = crate::from_preset("kde-breeze", false, &prefs);
            assert!(loaded.is_ok(), "kde-breeze: {:?}", loaded.as_ref().err());
            let Ok((theme, resolved)) = loaded else {
                return;
            };
            crate::apply(theme, &resolved, &prefs, cx);
            let edge = resolved.toolbar.button_hover_border_color;
            assert!(edge.is_some(), "kde-breeze states the toolbar's outline");
            let Some(edge) = edge else {
                return;
            };
            assert_eq!(
                toolbar_button(cx),
                ghost_button(cx)
                    .hover(rgba_to_hsla(Rgba::new(0, 0, 0, 0)))
                    .active(rgba_to_hsla(Rgba::new(0x3d, 0xae, 0xe9, 0x4d)))
                    .color(rgba_to_hsla(edge)),
                "kde-breeze light"
            );

            let loaded = crate::from_preset("macos-tahoe", false, &prefs);
            assert!(loaded.is_ok(), "macos-tahoe: {:?}", loaded.as_ref().err());
            let Ok((theme, resolved)) = loaded else {
                return;
            };
            let t = &resolved.toolbar;
            assert_eq!(
                (
                    t.button_hover_background,
                    t.button_hover_border_color,
                    t.button_active_background
                ),
                (None, None, None),
                "macos-tahoe states no toolbar button state"
            );
            crate::apply(theme, &resolved, &prefs, cx);
            assert_eq!(toolbar_button(cx), ghost_button(cx), "macos-tahoe");
        });
    }
}
