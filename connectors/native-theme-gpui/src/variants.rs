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
/// `secondary_hover` and `secondary_active`, which
/// [`next::apply`](crate::next::apply) fills from `button.label(NONE).color`
/// and, each where a rule states it for its state,
/// `button.body(HOVER; variant=Flat).fill` and
/// `button.body(PRESSED; variant=Flat).fill` (else gpui-component's own
/// hovered and pressed fills stay), so a button built in `render` follows a
/// light/dark switch.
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
/// none: what
/// [`next::variants::toolbar_button`](crate::next::variants::toolbar_button)
/// gives its variant.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ToolbarButtonStates {
    /// `toolbar.button(HOVER).fill`.
    pub hover: Option<Hsla>,
    /// `toolbar.button(HOVER).stroke.color`.
    pub hover_border: Option<Hsla>,
    /// `toolbar.button(PRESSED).fill`.
    pub active: Option<Hsla>,
}

/// [`next::variants::toolbar_button`](crate::next::variants::toolbar_button)
/// of the toolbar button states `states`, [`ghost_button`] where `None`.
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
    /// `button.body(DEFAULT).fill`: the fill under the pointer.
    pub hover: Hsla,
    /// `button.label(DEFAULT).color`: the label in every state.
    pub foreground: Hsla,
    /// `button.body(HOVER).stroke.color` where a rule states it, else the
    /// default button's frame, `button.body(DEFAULT).stroke.color`: the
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
mod tests {
    use super::*;
    use crate::next::{Mapped, state_fill_of, text_color};
    use gpui::TestAppContext;
    use native_theme::next::{Preset, Theme, ThemeContext, WidgetState};

    /// The hover is the platform's own flat button's,
    /// `button.body(HOVER; variant=Flat).fill`, taken here from the resolved
    /// theme rather than from the installed one, and it is neither of the
    /// two tokens upstream would have painted a flat button with. kde-breeze
    /// is the input because all three colours differ there; if a preset
    /// change ever makes them equal, the `assert_ne!`s say so.
    #[gpui::test]
    fn ghost_button_hovers_with_the_platforms_button_hover(cx: &mut TestAppContext) {
        use native_theme::next::ButtonQuery;
        let built = cx.update(|cx| -> Mapped<()> {
            gpui_component::init(cx);
            let r = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
            crate::next::apply(&r, cx)?;
            let hover = state_fill_of(
                &r.button.body(ButtonQuery::flat().state(WidgetState::HOVER)),
                "button.body(HOVER; variant=Flat).fill",
            )?;
            assert!(
                hover.is_some(),
                "kde-breeze states no hovered flat button fill"
            );
            let Some(hover) = hover else {
                return Ok(());
            };
            let native = ButtonCustomVariant::new(cx)
                .foreground(text_color(
                    &r.button.label(WidgetState::NONE),
                    "button.label(NONE).color",
                )?)
                .hover(hover)
                .active(cx.theme().secondary_active);
            assert_eq!(ghost_button(cx), native);

            let like_upstreams_ghost = native.hover(cx.theme().accent);
            let like_upstreams_addon = native.hover(cx.theme().muted);
            assert_ne!(ghost_button(cx), like_upstreams_ghost);
            assert_ne!(ghost_button(cx), like_upstreams_addon);
            Ok(())
        });
        assert_eq!(built, Ok(()));
    }

    /// Built in `render`, the variant follows a scheme switch: the dark
    /// theme's button hover replaces the light one's.
    #[gpui::test]
    fn ghost_button_follows_the_installed_theme(cx: &mut TestAppContext) {
        let built = cx.update(|cx| -> Mapped<()> {
            gpui_component::init(cx);
            let light = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
            crate::next::apply(&light, cx)?;
            let in_light = ghost_button(cx);

            let dark = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::dark());
            crate::next::apply(&dark, cx)?;
            assert_ne!(ghost_button(cx), in_light);
            assert_eq!(
                ghost_button(cx),
                ButtonCustomVariant::new(cx)
                    .foreground(cx.theme().secondary_foreground)
                    .hover(cx.theme().secondary_hover)
                    .active(cx.theme().secondary_active)
            );
            Ok(())
        });
        assert_eq!(built, Ok(()));
    }
}
