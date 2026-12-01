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
//! [`crate::variants::switch_color`]
//! reads the platform's from the model.
//!
//! Upstream citations are gpui-component 0.9.1's, unless a citation names another version.

use gpui::{App, Hsla};
use gpui_component::ActiveTheme as _;
use gpui_component::button::ButtonCustomVariant;

/// A flat button with the platform's button state colours: transparent when
/// idle, exactly like upstream's `.ghost()`, but hovering and pressing with the
/// colours every other button of the installed theme uses.
///
/// ```no_run
/// use gpui_kit::component::{IconName, button::{Button, ButtonVariants as _}, input::InputGroupButton};
/// use native_theme_gpui::toolkit::variants;
/// # fn f(cx: &gpui_kit::App) {
/// // Instead of `.ghost()`, on a button and on a button inside an input group:
/// Button::new("close").icon(IconName::Close).custom(variants::ghost_button(cx));
/// InputGroupButton::new("copy").label("Copy").custom(variants::ghost_button(cx));
/// # }
/// ```
///
/// Read from the installed theme at call time: `secondary_foreground`,
/// `secondary_hover` and `secondary_active`, which
/// [`crate::apply`] fills from `button.label(NONE).color`
/// and, each where a rule states it for its state,
/// `button.body(HOVER; variant=Flat).fill` and
/// `button.body(PRESSED; variant=Flat).fill` (else gpui-component's own
/// hovered and pressed fills stay), so a button built in `render` follows a
/// light/dark switch.
/// It reads the installed theme alone, whose `ThemeColor` has no hovered label,
/// so the label keeps its colour; [`crate::variants::ghost_button`] takes the theme's.
#[must_use]
pub fn ghost_button(cx: &App) -> ButtonCustomVariant {
    let theme = cx.theme();
    ButtonCustomVariant::new(cx)
        .foreground(theme.secondary_foreground)
        .hover(theme.secondary_hover)
        .active(theme.secondary_active)
}

/// [`crate::variants::bordered_button`]
/// of the hover border `hover_border` and the hovered label
/// `hover_foreground`, the latter drawn only where it is `Some`.
pub(crate) fn bordered_button_from(
    hover_border: Option<Hsla>,
    hover_foreground: Option<Hsla>,
    cx: &App,
) -> Option<ButtonCustomVariant> {
    hover_border.map(|c| {
        let theme = cx.theme();
        let variant = ButtonCustomVariant::new(cx)
            .color(c)
            .foreground(theme.button_foreground)
            .hover(theme.button_hover)
            .active(theme.button_active)
            .shadow(false);
        with_hover_foreground(variant, hover_foreground)
    })
}

/// `variant` with the hovered label `hover_foreground` where it is `Some`;
/// else as it is, and the label keeps its foreground under the pointer.
fn with_hover_foreground(
    variant: ButtonCustomVariant,
    hover_foreground: Option<Hsla>,
) -> ButtonCustomVariant {
    match hover_foreground {
        Some(c) => variant.hover_foreground(c),
        None => variant,
    }
}

/// The toolbar button states the theme states, each `None` where it states
/// none: what
/// [`crate::variants::toolbar_button`]
/// gives its variant.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ToolbarButtonStates {
    /// `toolbar.button(HOVER).fill`.
    pub hover: Option<Hsla>,
    /// `toolbar.button(HOVER).stroke.color`.
    pub hover_border: Option<Hsla>,
    /// `toolbar.button(PRESSED).fill`.
    pub active: Option<Hsla>,
    /// `toolbar.button_label(HOVER).color`.
    pub hover_foreground: Option<Hsla>,
}

/// [`crate::variants::toolbar_button`]
/// of the toolbar button states `states`, over [`ghost_button`].
pub(crate) fn toolbar_button_from(states: ToolbarButtonStates, cx: &App) -> ButtonCustomVariant {
    let variant = ghost_button(cx);
    let variant = match states.hover {
        Some(hover) => variant.hover(hover),
        None => variant,
    };
    let variant = match states.active {
        Some(active) => variant.active(active),
        None => variant,
    };
    let variant = match states.hover_border {
        Some(edge) => variant.color(edge),
        None => variant,
    };
    with_hover_foreground(variant, states.hover_foreground)
}

/// What [`crate::variants::default_button`]
/// gives its variant where the theme gives a dialog's default button a look
/// of its own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct DefaultButtonStates {
    /// `button.body(DEFAULT).fill`: the fill under the pointer.
    pub hover: Hsla,
    /// `button.label(DEFAULT).color`: the label at rest and pressed, and
    /// under the pointer where `hover_foreground` is `None`.
    pub foreground: Hsla,
    /// `button.body(HOVER).stroke.color` where a rule states it, else the
    /// default button's frame, `button.body(DEFAULT).stroke.color`: the
    /// border hovered and pressed.
    pub hover_frame: Hsla,
    /// `button.label(DEFAULT|HOVER).color` where a rule that requires both
    /// states it: the label under the pointer.
    pub hover_foreground: Option<Hsla>,
}

/// [`crate::variants::default_button`]
/// of the default button states `states`.
pub(crate) fn default_button_from(
    states: Option<DefaultButtonStates>,
    cx: &App,
) -> Option<ButtonCustomVariant> {
    states.map(|s| {
        let variant = ButtonCustomVariant::new(cx)
            .color(s.hover_frame)
            .foreground(s.foreground)
            .hover(s.hover)
            .active(cx.theme().button_active)
            .shadow(false);
        with_hover_foreground(variant, s.hover_foreground)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Mapped, state_fill_of, text_color};
    use gpui::TestAppContext;
    use native_theme::{Preset, Theme, ThemeContext, WidgetState};

    /// The hover is the platform's own flat button's,
    /// `button.body(HOVER; variant=Flat).fill`, taken here from the resolved
    /// theme rather than from the installed one, and it is neither of the
    /// two tokens upstream would have painted a flat button with. kde-breeze
    /// is the input because all three colours differ there; if a preset
    /// change ever makes them equal, the `assert_ne!`s say so.
    #[gpui::test]
    fn ghost_button_hovers_with_the_platforms_button_hover(cx: &mut TestAppContext) {
        use native_theme::ButtonQuery;
        let built = cx.update(|cx| -> Mapped<()> {
            gpui_component::init(cx);
            let r = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
            crate::apply(&r, cx)?;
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

    /// `bordered_button_from`, `toolbar_button_from` and
    /// `default_button_from` set the hovered label only where it is `Some`,
    /// and give the variant they built without it where it is `None`; the
    /// bordered and the default button stay unbuilt without their stroke
    /// or fill, whatever hovered label they are handed.
    #[gpui::test]
    fn a_hovered_label_is_set_only_where_it_is_given(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_component::init(cx);
            let edge = cx.theme().ring;
            let label = cx.theme().danger;
            assert_ne!(label, cx.theme().button_foreground);
            let bordered = bordered_button_from(Some(edge), None, cx);
            assert_eq!(
                bordered,
                Some(
                    ButtonCustomVariant::new(cx)
                        .color(edge)
                        .foreground(cx.theme().button_foreground)
                        .hover(cx.theme().button_hover)
                        .active(cx.theme().button_active)
                        .shadow(false)
                )
            );
            assert_eq!(
                bordered_button_from(Some(edge), Some(label), cx),
                bordered.map(|v| v.hover_foreground(label))
            );
            assert_eq!(bordered_button_from(None, Some(label), cx), None);

            let states = ToolbarButtonStates {
                hover: None,
                hover_border: Some(edge),
                active: None,
                hover_foreground: None,
            };
            let toolbar = toolbar_button_from(states, cx);
            assert_eq!(toolbar, ghost_button(cx).color(edge));
            assert_eq!(
                toolbar_button_from(
                    ToolbarButtonStates {
                        hover_foreground: Some(label),
                        ..states
                    },
                    cx
                ),
                toolbar.hover_foreground(label)
            );

            let states = DefaultButtonStates {
                hover: cx.theme().button,
                foreground: cx.theme().button_foreground,
                hover_frame: edge,
                hover_foreground: None,
            };
            let default = default_button_from(Some(states), cx);
            assert_eq!(
                default,
                Some(
                    ButtonCustomVariant::new(cx)
                        .color(edge)
                        .foreground(cx.theme().button_foreground)
                        .hover(cx.theme().button)
                        .active(cx.theme().button_active)
                        .shadow(false)
                )
            );
            assert_eq!(
                default_button_from(
                    Some(DefaultButtonStates {
                        hover_foreground: Some(label),
                        ..states
                    }),
                    cx
                ),
                default.map(|v| v.hover_foreground(label))
            );
            assert_eq!(default_button_from(None, cx), None);
        });
    }

    /// Built in `render`, the variant follows a scheme switch: the dark
    /// theme's button hover replaces the light one's.
    #[gpui::test]
    fn ghost_button_follows_the_installed_theme(cx: &mut TestAppContext) {
        let built = cx.update(|cx| -> Mapped<()> {
            gpui_component::init(cx);
            let light = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
            crate::apply(&light, cx)?;
            let in_light = ghost_button(cx);

            let dark = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::dark());
            crate::apply(&dark, cx)?;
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
