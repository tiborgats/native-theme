//! What the Buttons page's widgets report about themselves (showcase-app spec §3.4).

use gpui::Hsla;
use gpui_component::{Colorize as _, Size, theme::Theme};
use native_theme::{ButtonQuery, PartStated, PartStyle, ResolvedTheme as NtTheme, WidgetState};
use native_theme_gpui::geometry::button_disabled;
#[cfg(feature = "widgets")]
use native_theme_gpui::widgets::ButtonLook;
use native_theme_gpui::{
    self, Unmapped, fill_of, padding_of, state_fill_of, state_text_color_of, text_color_of,
};

use super::{
    ColorClaim, WidgetInfo,
    chrome::{GhostContent, chrome_icon_note, ghost_colours, input_background},
    claim, edge_claim, percent_text, px_text, radius_of, state_stroke_color_of, stated_claim,
    stroke_color_of, stroke_width_of,
};
use crate::demo::{ButtonKind, ButtonState};
use crate::support::{ChromeIcon, drawn_fill, drawn_state_fill};

/// What a Button of `kind` paints at rest: its fill, where it has one, and
/// its label.
fn at_rest(t: &Theme, kind: ButtonKind) -> Vec<ColorClaim> {
    match kind {
        ButtonKind::Default => vec![
            claim(
                "bg",
                "button",
                t.button,
                "gpui-component/button/button.rs:1131",
            ),
            claim(
                "text",
                "button_foreground",
                t.button_foreground,
                "gpui-component/button/button.rs:1145",
            ),
        ],
        ButtonKind::Primary => vec![
            claim(
                "bg",
                "button_primary",
                t.button_primary,
                "gpui-component/button/button.rs:1132",
            ),
            claim(
                "text",
                "button_primary_foreground",
                t.button_primary_foreground,
                "gpui-component/button/button.rs:1150",
            ),
        ],
        ButtonKind::Secondary => vec![
            claim(
                "bg",
                "button_secondary",
                t.button_secondary,
                "gpui-component/button/button.rs:1133",
            ),
            claim(
                "text",
                "button_secondary_foreground",
                t.button_secondary_foreground,
                "gpui-component/button/button.rs:1157",
            ),
        ],
        ButtonKind::Danger => vec![
            claim(
                "bg",
                "button_danger",
                t.button_danger,
                "gpui-component/button/button.rs:1134",
            ),
            claim(
                "text",
                "button_danger_foreground",
                t.button_danger_foreground,
                "gpui-component/button/button.rs:1165",
            ),
        ],
        ButtonKind::Success => vec![
            claim(
                "bg",
                "button_success",
                t.button_success,
                "gpui-component/button/button.rs:1136",
            ),
            claim(
                "text",
                "button_success_foreground",
                t.button_success_foreground,
                "gpui-component/button/button.rs:1179",
            ),
        ],
        ButtonKind::Warning => vec![
            claim(
                "bg",
                "button_warning",
                t.button_warning,
                "gpui-component/button/button.rs:1135",
            ),
            claim(
                "text",
                "button_warning_foreground",
                t.button_warning_foreground,
                "gpui-component/button/button.rs:1172",
            ),
        ],
        ButtonKind::Info => vec![
            claim(
                "bg",
                "button_info",
                t.button_info,
                "gpui-component/button/button.rs:1137",
            ),
            claim(
                "text",
                "button_info_foreground",
                t.button_info_foreground,
                "gpui-component/button/button.rs:1186",
            ),
        ],
        ButtonKind::Ghost => vec![claim(
            "text",
            "secondary_foreground",
            t.secondary_foreground,
            "native-theme-gpui/toolkit/variants.rs:63",
        )],
        ButtonKind::Bordered => vec![
            claim("bg", "button", t.button, "showcase"),
            claim(
                "text",
                "button_foreground",
                t.button_foreground,
                "native-theme-gpui/toolkit/variants.rs:80",
            ),
        ],
        ButtonKind::Link => vec![claim(
            "text",
            "link",
            t.link,
            "gpui-component/button/button.rs:1189",
        )],
        ButtonKind::Text => vec![claim(
            "text, foreground at 90%",
            "foreground",
            t.foreground.opacity(0.9),
            "gpui-component/button/button.rs:1190",
        )],
        ButtonKind::DefaultOutline => vec![
            input_background(t),
            claim(
                "text",
                "button_foreground",
                t.button_foreground,
                "gpui-component/button/button.rs:1145",
            ),
        ],
        ButtonKind::PrimaryOutline => vec![
            claim(
                "fill, primary at 10%",
                "primary",
                t.primary.opacity(0.1),
                "gpui-component/button/button.rs:1067",
            ),
            claim(
                "text",
                "primary",
                t.primary,
                "gpui-component/button/button.rs:1148",
            ),
        ],
    }
}

/// What a Button of `kind` paints hovered and pressed.
fn under_the_pointer(t: &Theme, kind: ButtonKind) -> Vec<ColorClaim> {
    match kind {
        ButtonKind::Default => vec![
            claim(
                "hover",
                "button_hover",
                t.button_hover,
                "gpui-component/button/button.rs:1275",
            ),
            claim(
                "active",
                "button_active",
                t.button_active,
                "gpui-component/button/button.rs:1360",
            ),
        ],
        ButtonKind::Primary => vec![
            claim(
                "hover",
                "button_primary_hover",
                t.button_primary_hover,
                "gpui-component/button/button.rs:1282",
            ),
            claim(
                "active",
                "button_primary_active",
                t.button_primary_active,
                "gpui-component/button/button.rs:1367",
            ),
        ],
        ButtonKind::Secondary => vec![
            claim(
                "hover",
                "button_secondary_hover",
                t.button_secondary_hover,
                "gpui-component/button/button.rs:1289",
            ),
            claim(
                "active",
                "button_secondary_active",
                t.button_secondary_active,
                "gpui-component/button/button.rs:1374",
            ),
        ],
        ButtonKind::Danger => vec![
            claim(
                "hover",
                "button_danger_hover",
                t.button_danger_hover,
                "gpui-component/button/button.rs:1296",
            ),
            claim(
                "active",
                "button_danger_active",
                t.button_danger_active,
                "gpui-component/button/button.rs:1382",
            ),
        ],
        ButtonKind::Success => vec![
            claim(
                "hover",
                "button_success_hover",
                t.button_success_hover,
                "gpui-component/button/button.rs:1310",
            ),
            claim(
                "active",
                "button_success_active",
                t.button_success_active,
                "gpui-component/button/button.rs:1396",
            ),
        ],
        ButtonKind::Warning => vec![
            claim(
                "hover",
                "button_warning_hover",
                t.button_warning_hover,
                "gpui-component/button/button.rs:1303",
            ),
            claim(
                "active",
                "button_warning_active",
                t.button_warning_active,
                "gpui-component/button/button.rs:1389",
            ),
        ],
        ButtonKind::Info => vec![
            claim(
                "hover",
                "button_info_hover",
                t.button_info_hover,
                "gpui-component/button/button.rs:1317",
            ),
            claim(
                "active",
                "button_info_active",
                t.button_info_active,
                "gpui-component/button/button.rs:1403",
            ),
        ],
        ButtonKind::Ghost => vec![
            claim(
                "hover bg",
                "secondary_hover",
                t.secondary_hover,
                "native-theme-gpui/toolkit/variants.rs:64",
            ),
            claim(
                "active bg",
                "secondary_active",
                t.secondary_active,
                "native-theme-gpui/toolkit/variants.rs:65",
            ),
        ],
        ButtonKind::Bordered => vec![
            claim(
                "hover",
                "button_hover",
                t.button_hover,
                "native-theme-gpui/toolkit/variants.rs:81",
            ),
            claim(
                "active",
                "button_active",
                t.button_active,
                "native-theme-gpui/toolkit/variants.rs:82",
            ),
        ],
        ButtonKind::Link => vec![
            claim(
                "hover text",
                "link_hover",
                t.link_hover,
                "gpui-component/button/button.rs:1335",
            ),
            claim(
                "pressed text",
                "link_active",
                t.link_active,
                "gpui-component/button/button.rs:1412",
            ),
        ],
        ButtonKind::Text => vec![
            claim(
                "hover text",
                "foreground",
                t.foreground,
                "gpui-component/button/button.rs:1336",
            ),
            claim(
                "pressed text, foreground at 70%",
                "foreground",
                t.foreground.opacity(0.7),
                "gpui-component/button/button.rs:1413",
            ),
        ],
        ButtonKind::DefaultOutline => vec![
            claim(
                "hover bg, 50% input mixed with 50% transparent",
                "input",
                t.input.mix_oklab(t.transparent, 0.5),
                "gpui-component/button/button.rs:1056-1060",
            ),
            claim(
                "active bg, 70% input mixed with 30% transparent",
                "input",
                t.input.mix_oklab(t.transparent, 0.7),
                "gpui-component/button/button.rs:1061-1065",
            ),
        ],
        ButtonKind::PrimaryOutline => vec![
            claim(
                "hover bg, primary_hover at 20%",
                "primary_hover",
                t.primary_hover.opacity(0.2),
                "gpui-component/button/button.rs:1070",
            ),
            claim(
                "active bg, primary_active at 40%",
                "primary_active",
                t.primary_active.opacity(0.4),
                "gpui-component/button/button.rs:1073",
            ),
        ],
    }
}

/// The edge of a Button of `kind`: upstream's, which only Default and an
/// outlined Button have (button/button.rs:798-803), or, refined from
/// `native`, the resting body's stroke at rest and upstream's colour under
/// the pointer at that stroke's width, which replaces upstream's: none at 0.
fn edge(t: &Theme, kind: ButtonKind, native: Option<&NtTheme>) -> Vec<ColorClaim> {
    if kind == ButtonKind::Ghost && ghost_outline(native).is_some() {
        return Vec::new();
    }
    // Without an edge in any state (`demo::ButtonKind::at_rest`).
    if matches!(kind, ButtonKind::Link | ButtonKind::Text) {
        return Vec::new();
    }
    let width = native.and_then(|r| stroke_width_of(&r.button.body(WidgetState::NONE)));
    if width.is_some_and(|width| width <= 0.0) {
        return Vec::new();
    }
    let rest = native.and_then(|r| {
        edge_claim(
            "border at rest",
            "button.body(NONE).stroke.color",
            stroke_color_of(&r.button.body(WidgetState::NONE)),
            width,
            "native-theme-gpui/mapping/builders.rs:51",
        )
    });
    let hovered = match (kind, native.is_some()) {
        (ButtonKind::Bordered, _) => native.and_then(|r| {
            edge_claim(
                "border, hovered or pressed",
                "button.body(HOVER).stroke.color",
                state_stroke_color_of(&r.button.body(WidgetState::HOVER)),
                width,
                "native-theme-gpui/mapping/builders.rs:888",
            )
        }),
        (ButtonKind::Default | ButtonKind::DefaultOutline, true) => Some(claim(
            "border, hovered or pressed",
            "input",
            t.input,
            "gpui-component/button/button.rs:1197",
        )),
        (ButtonKind::Default | ButtonKind::DefaultOutline, false) => Some(claim(
            "border",
            "input",
            t.input,
            "gpui-component/button/button.rs:1197",
        )),
        (ButtonKind::PrimaryOutline, true) => Some(claim(
            "border, hovered or pressed",
            "primary",
            t.primary,
            "gpui-component/button/button.rs:1199",
        )),
        (ButtonKind::PrimaryOutline, false) => Some(claim(
            "border",
            "primary",
            t.primary,
            "gpui-component/button/button.rs:1199",
        )),
        _ => None,
    };
    rest.into_iter().chain(hovered).collect()
}

/// `info`, [`button`]'s for a Default Button at rest under `native`, with the
/// one fill and the one text colour a selected Button paints in every state,
/// in place of those at rest, hovered and pressed: `button.body(CHECKED).fill`
/// and `button.label(CHECKED).color` where a rule states each and
/// `native_theme_gpui::geometry::button_checked` applies, else upstream's
/// selected fill and the text at rest (gpui-component/button/button.rs,
/// ButtonVariant::selected).
fn selected_look(mut info: WidgetInfo, t: &Theme, native: Option<&NtTheme>) -> WidgetInfo {
    let applied = native.filter(|r| native_theme_gpui::geometry::button_checked(r).is_ok());
    let fill = applied.and_then(|r| {
        state_fill_of(
            &r.button.body(WidgetState::CHECKED),
            "button.body(CHECKED).fill",
        )
        .ok()
        .flatten()
    });
    let text = applied.and_then(|r| state_text_color_of(&r.button.label(WidgetState::CHECKED)));
    info.colors
        .retain(|c| c.role.starts_with("border") || (c.role == "text" && text.is_none()));
    let info = info.color(match fill {
        Some(fill) => claim(
            "bg",
            "button.body(CHECKED).fill",
            fill,
            "native-theme-gpui/mapping/builders.rs:125",
        ),
        None => claim(
            "bg",
            "button_active",
            t.button_active,
            "gpui-component/button/button.rs:1439",
        ),
    });
    match text {
        Some(text) => info.color(claim(
            "text",
            "button.label(CHECKED).color",
            text,
            "native-theme-gpui/mapping/builders.rs:122",
        )),
        None => info,
    }
}

/// `info`, [`button`]'s for a Default Button at rest under `native`, made the
/// toggle that is on (`demo::toggle_button`): a selected Button, refined by
/// `native_theme_gpui::geometry::button_checked` where it applies. Its edge claims and
/// line are replaced by the edge it draws, where `geometry::button` gives
/// one: `button.body(CHECKED).stroke.color` where a rule states it, which
/// `button_checked` sets at `geometry::button`'s width, else the border at
/// rest. A selected Button takes no hover style, and no press style but the
/// caller's `Button::active_style`, which the showcase gives none
/// (gpui-component/button/button.rs, RenderOnce for Button), so no hovered
/// or pressed edge is claimed. Its fill and its text are a selected Button's
/// ([`selected_look`]).
pub(crate) fn checked_toggle(info: WidgetInfo, t: &Theme, native: Option<&NtTheme>) -> WidgetInfo {
    let mut info = selected_look(info, t, native);
    let Some(r) = native else {
        return info;
    };
    let width = stroke_width_of(&r.button.body(WidgetState::NONE));
    if !width.is_some_and(|width| width > 0.0) {
        info.colors
            .retain(|c| c.role != "border, hovered or pressed");
        return info;
    }
    info.colors.retain(|c| !c.role.starts_with("border"));
    info.not_themeable.retain(|note| note.what != "edge");
    let applied = native_theme_gpui::geometry::button_checked(r).is_ok();
    let pen = applied && state_stroke_color_of(&r.button.body(WidgetState::CHECKED)).is_some();
    if pen {
        info.colors(edge_claim(
                "checked edge",
                "button.body(CHECKED).stroke.color",
                state_stroke_color_of(&r.button.body(WidgetState::CHECKED)),
                width,
                "native-theme-gpui/mapping/builders.rs:129",
            ))
            .not_themeable(
                "edge",
                "button.body(CHECKED).stroke.color, which native_theme_gpui::geometry::button_checked sets on geometry::button's border at its width; it stays under the pointer and pressed: a selected Button takes no hover style, and no press style but the caller's Button::active_style, which the showcase gives none (gpui-component/button/button.rs, RenderOnce for Button)",
            )
    } else {
        info.colors(edge_claim(
                "border at rest",
                "button.body(NONE).stroke.color",
                stroke_color_of(&r.button.body(WidgetState::NONE)),
                width,
                "native-theme-gpui/mapping/builders.rs:51",
            ))
            .not_themeable(
                "edge",
                "button.body(NONE).stroke.color, geometry::button's border at rest, which upstream replays over its selected style: no rule states button.body(CHECKED).stroke.color, or native_theme_gpui::geometry::button_checked is not applied; it stays under the pointer and pressed: a selected Button takes no hover style, and no press style but the caller's Button::active_style, which the showcase gives none (gpui-component/button/button.rs, RenderOnce for Button)",
            )
    }
}

/// The outline of a Ghost Button built with
/// `native_theme_gpui::variants::ghost_button` under `native` and
/// refined by `native_theme_gpui::geometry::ghost_button_rest` (or, keeping its own
/// padding, `ghost_button_rest_own_padding`), as its colour and width:
/// `button.body(HOVER; variant=Flat).stroke.color` where a rule states it
/// for the state, the variant's colour, at the refinement's width, the
/// hovered flat body's stroke width; `None` where no rule states it, or the
/// width is 0.
pub(crate) fn ghost_outline(native: Option<&NtTheme>) -> Option<(Hsla, f32)> {
    let hovered = native?
        .button
        .body(ButtonQuery::flat().state(WidgetState::HOVER));
    let width = stroke_width_of(&hovered).filter(|&width| width > 0.0)?;
    Some((state_stroke_color_of(&hovered)?, width))
}

/// `info` with the line of the [`ghost_outline`] `native` states: upstream
/// paints the variant's colour as the border under the pointer and while
/// pressed (button/button.rs, ButtonVariant::border_color, Custom arm), and
/// the refinement makes it transparent at rest. A line, not a claim: the
/// claim gates read no query with axis values.
fn ghost_outline_line(info: WidgetInfo, native: Option<&NtTheme>) -> WidgetInfo {
    match ghost_outline(native) {
        Some((colour, width)) => info.config(
            "outline",
            format!(
                "button.body(HOVER; variant=Flat).stroke.color {}, {}px wide, under the pointer and while pressed: native_theme_gpui::variants::ghost_button's colour, which upstream paints as the border (button/button.rs, ButtonVariant::border_color, Custom arm), at native_theme_gpui::geometry::ghost_button_rest's width; none at rest, where that refinement makes the border transparent",
                super::as_rgba(colour),
                px_text(width)
            ),
        ),
        None => info,
    }
}

/// `info` with the label of a Button built with
/// `native_theme_gpui::variants::ghost_button` under `native`, at rest,
/// pressed and selected: the flat button's stated one where it is not the
/// `secondary_foreground` the variant starts from, in a note, as the claim
/// gate reads no home with an axis value; else that token's claim.
fn ghost_label(info: WidgetInfo, t: &Theme, native: Option<&NtTheme>) -> WidgetInfo {
    let flat = native.and_then(|r| text_color_of(&r.button.label(ButtonQuery::flat())));
    match flat {
        Some(text) if text != t.secondary_foreground => info.instance(
            "text",
            format!(
                "button.label(NONE; variant=Flat).color {}, native_theme_gpui::variants::ghost_button's foreground (secondary_foreground where the Button falls back to toolkit::variants::ghost_button)",
                super::as_rgba(text)
            ),
        ),
        _ => at_rest(t, ButtonKind::Ghost)
            .into_iter()
            .fold(info, WidgetInfo::color),
    }
}

/// `info` with what a Button of `kind` paints at rest, its [`edge`], and
/// what it paints under the pointer.
fn colours(info: WidgetInfo, t: &Theme, kind: ButtonKind, native: Option<&NtTheme>) -> WidgetInfo {
    let info = match kind {
        ButtonKind::Ghost => ghost_label(info, t, native),
        _ => at_rest(t, kind).into_iter().fold(info, WidgetInfo::color),
    };
    let info = info.colors(edge(t, kind, native));
    under_the_pointer(t, kind)
        .into_iter()
        .fold(info, WidgetInfo::color)
}

/// The fill and the text of a disabled Button of `kind`: the variant's own
/// at rest at DISABLED_OPACITY, 0.5 (button/button.rs,
/// ButtonVariant::disabled). The text's swatch is the faded colour, which
/// upstream draws opaque over the window's background on a fill that is not
/// transparent (gpui-component/styled.rs, disabled_on_fill): the same look.
///
/// Only the variants the page disables have an arm: every other one is
/// empty, so read its arms of `ButtonVariant::bg_color` and
/// `ButtonVariant::text_color` (button/button.rs) before the page disables
/// one.
fn disabled_colours(t: &Theme, kind: ButtonKind) -> Vec<ColorClaim> {
    match kind {
        ButtonKind::Default => vec![
            claim(
                "bg, at 50%",
                "button",
                t.button.opacity(0.5),
                "gpui-component/button/button.rs:1131",
            ),
            claim(
                "text, at 50%",
                "button_foreground",
                t.button_foreground.opacity(0.5),
                "gpui-component/button/button.rs:1145",
            ),
        ],
        ButtonKind::Primary => vec![
            claim(
                "bg, at 50%",
                "button_primary",
                t.button_primary.opacity(0.5),
                "gpui-component/button/button.rs:1132",
            ),
            claim(
                "text, at 50%",
                "button_primary_foreground",
                t.button_primary_foreground.opacity(0.5),
                "gpui-component/button/button.rs:1150",
            ),
        ],
        ButtonKind::Secondary => vec![
            claim(
                "bg, at 50%",
                "button_secondary",
                t.button_secondary.opacity(0.5),
                "gpui-component/button/button.rs:1133",
            ),
            claim(
                "text, at 50%",
                "button_secondary_foreground",
                t.button_secondary_foreground.opacity(0.5),
                "gpui-component/button/button.rs:1157",
            ),
        ],
        ButtonKind::Danger => vec![
            claim(
                "bg, at 50%",
                "button_danger",
                t.button_danger.opacity(0.5),
                "gpui-component/button/button.rs:1134",
            ),
            claim(
                "text, at 50%",
                "button_danger_foreground",
                t.button_danger_foreground.opacity(0.5),
                "gpui-component/button/button.rs:1165",
            ),
        ],
        _ => Vec::new(),
    }
}

/// What a loading Button of `kind` paints: its colours at rest, faded with
/// the whole element to 80% (button/button.rs:969). It is not interactive,
/// so it takes no hover or press style (:599-601, :811, :842).
///
/// Only the variant the page shows loading has an arm: read another's rest
/// arms before the page loads one.
fn loading(t: &Theme, kind: ButtonKind) -> Vec<ColorClaim> {
    match kind {
        ButtonKind::Primary => vec![
            claim(
                "bg, at 80% (the whole Button fades, button/button.rs:969)",
                "button_primary",
                t.button_primary.opacity(0.8),
                "gpui-component/button/button.rs:1132",
            ),
            claim(
                "text, at 80% (the whole Button fades, button/button.rs:969)",
                "button_primary_foreground",
                t.button_primary_foreground.opacity(0.8),
                "gpui-component/button/button.rs:1150",
            ),
        ],
        _ => Vec::new(),
    }
}

/// The name `size` has in the `Size` enum.
pub(crate) fn size_name(size: Size) -> &'static str {
    match size {
        Size::XSmall => "XSmall",
        Size::Small => "Small",
        Size::Medium => "Medium",
        Size::Large => "Large",
        Size::Size(_) => "a size in pixels",
    }
}

/// A Button of `kind` in `state`, with an icon where `icon` is set: an icon
/// of the chosen icon theme, which a loading Button's spinner turns.
/// `default_spinner` is set for a loading Button given no loading icon
/// because the widget icons serve the chosen set's Loader, which the
/// Spinner's own default then is (`demo::spinner_default`).
///
/// `size` is `Some` only in the row that shows upstream's size scale, which
/// is built without `geometry::button`; every other Button is built at the
/// default size and refined by it from `native`, the installed 0.8.0 theme,
/// where the builder applies (it states every value `geometry::button`
/// reads). Its geometry line is recorded by `native_info` where
/// `demo::button` applies the builder.
pub fn button(
    t: &Theme,
    kind: ButtonKind,
    state: ButtonState,
    icon: bool,
    default_spinner: bool,
    size: Option<Size>,
    native: Option<&NtTheme>,
) -> WidgetInfo {
    let styled = native.is_some();
    // The theme whose disabled pair `geometry::button_disabled` gives: one
    // that states every value the builder reads; under any other the
    // Button keeps upstream's disabled style (0.8.0 spec §10, rule 0).
    let disabled_pair = native.filter(|r| button_disabled(r).is_ok());
    let name = kind.name();
    let variant = match (size, state) {
        (Some(size), _) => format!("{name}, {}", size_name(size)),
        (None, ButtonState::Idle) if icon => format!("{name}, icon"),
        (None, ButtonState::Idle) => name.to_string(),
        (None, ButtonState::Disabled) => format!("{name}, disabled"),
        (None, ButtonState::Loading) => format!("{name}, loading"),
    };
    let info = WidgetInfo::new("Button").variant(variant);
    let info = match state {
        ButtonState::Idle => colours(info, t, kind, native),
        ButtonState::Loading => loading(t, kind).into_iter().fold(info, WidgetInfo::color),
        // geometry::button_disabled's line is recorded where demo::button
        // applies it, over the fill and label upstream paints first.
        ButtonState::Disabled if disabled_pair.is_some() => info,
        ButtonState::Disabled => {
            let info = info.not_themeable("fill", "the variant's own fill at rest at 0.5, a literal, as is every part of a disabled control of gpui-component's (button/button.rs, ButtonVariant::disabled; gpui-component/styled.rs, DISABLED_OPACITY), and not a disabled token: the model carries button.body(DISABLED).fill and the platform states one, and upstream reads neither");
            disabled_colours(t, kind)
                .into_iter()
                .fold(info, WidgetInfo::color)
        }
    };
    let info = if styled {
        info.not_themeable("edge", match (state, native) {
                (_, native) if kind == ButtonKind::Ghost && ghost_outline(native).is_some() => "none at rest: native_theme_gpui::geometry::ghost_button_rest, refined after geometry::button, replaces its border with a transparent one of the hovered flat body's stroke width, which upstream replays over the selected and disabled styles; under the pointer and pressed the variant's colour, button.body(HOVER; variant=Flat).stroke.color (button/button.rs, ButtonVariant::border_color, Custom arm; RenderOnce for Button)".to_string(),
                _ if matches!(kind, ButtonKind::Link | ButtonKind::Text) => "none in any state: the showcase makes geometry::button's border, a push button's, transparent at rest, as upstream's hover and press styles paint it on a button of its text alone (button/button.rs, ButtonVariant::border_color); its width stays in the button's size".to_string(),
                (_, Some(r)) if stroke_width_of(&r.button.body(WidgetState::NONE)).is_some_and(|width| width <= 0.0) => "none in any state: button.body(NONE).stroke.width is 0, and geometry::button's width replaces upstream's border_1, whose hover and press styles only recolour (button/button.rs, RenderOnce for Button)".to_string(),
                (ButtonState::Idle, _) => format!("button.body(NONE).stroke.color at rest: geometry::button gives every variant a border, and upstream's hover and press styles repaint it {} -- gpui applies a hover style after the refinement (gpui/elements/div.rs, hover_style)", match kind {
                    ButtonKind::Default | ButtonKind::DefaultOutline => "input",
                    ButtonKind::Primary | ButtonKind::PrimaryOutline => "primary",
                    ButtonKind::Secondary => "border",
                    ButtonKind::Danger => "button_danger",
                    ButtonKind::Success => "button_success",
                    ButtonKind::Warning => "button_warning",
                    ButtonKind::Info => "button_info",
                    // A Link's and a Text's is transparent at rest already, above.
                    ButtonKind::Ghost | ButtonKind::Link | ButtonKind::Text => "transparent, so it vanishes under the pointer",
                    ButtonKind::Bordered => "button.body(HOVER).stroke.color, the colour variants::bordered_button gives its custom variant (native-theme-gpui/mapping/builders.rs, hover_border)",
                }),
                (ButtonState::Disabled, _) => "button.body(NONE).stroke.color, as at rest: upstream's disabled style sets an edge colour of its own and then replays the caller's style over it, so geometry::button's colour wins (button/button.rs, RenderOnce for Button)".to_string(),
                (ButtonState::Loading, _) => "button.body(NONE).stroke.color, and it stays: a loading Button takes no hover or press style, so nothing repaints it (button/button.rs, Button::interactive). It is painted at 80% all the same: while loading, the whole element fades, border included (button/button.rs, Button::render: line 969, the opacity(0.8))".to_string(),
            })
    } else {
        info.config("border-radius", format!("radius: {}px", t.radius.as_f32()))
    };
    let info = match kind {
        ButtonKind::Ghost => info,
        ButtonKind::Bordered => info.not_themeable("shadow", "none: variants::bordered_button builds its custom variant with .shadow(false), and upstream's Default variant has none (native-theme-gpui/toolkit/variants.rs, bordered_button; button/button.rs, ButtonVariant::shadow)"),
        _ => info.not_themeable("shadow", "none on a standard variant: Theme::shadow, which the connector sets from border.shadow_enabled, reaches only a ButtonCustomVariant built with .shadow(true) (button/button.rs, ButtonVariant::shadow)"),
    };
    let info = if styled {
        styled_label_notes(info)
    } else {
        info.not_themeable("label size", "a fixed ratio of the platform's base, not a value of its own: the label takes button_text_size (sizing.rs, button_text_size), which is text_xs for XSmall, text_sm for Small and Medium, and text_base for Large and Size::Size -- all rems -- and gpui-component's WindowState root plugin sets the rem to Theme::font_size (gpui-component/root.rs, WindowState::prepare set_rem_size), which this connector fills from the platform font. So it scales with font.size and cannot be set apart from it: button_text_size has no Size::Size arm")
    };
    let info = match kind {
        ButtonKind::Default => info.instance("variant", "no variant method, so ButtonVariant::Default -- the button family, whose own edge colour is input, not border (button/button.rs, ButtonVariant::border_color)"),
        ButtonKind::Ghost => ghost_outline_line(ghost_variant(info), native),
        ButtonKind::Bordered => info.instance("variant", "native_theme_gpui::variants::bordered_button: a custom variant with the Default Button's text, hover and press colours (button_foreground, button_hover, button_active), under the pointer the push button's hovered label, button.label(HOVER).color, as its hover_foreground where a rule states it for the state (pressed the label keeps button_foreground), and button.body(HOVER).stroke.color as its border, which upstream's Default variant draws in input (button/button.rs, ButtonVariant::border_color). A custom variant fills itself at rest with its border colour mixed toward transparent (button/button.rs, ButtonVariant::bg_color), so the showcase gives the Button ThemeColor button, the Default Button's rest fill. Built only where the theme states a hover border; elsewhere the Button is the Default variant"),
        ButtonKind::Link => info
            .not_themeable("fill", "transparent in every state (button/button.rs, ButtonVariant::bg_color, hovered and active)")
            .not_themeable("underline", "always on for this variant (button/button.rs, ButtonVariant::underline)"),
        ButtonKind::Text => info
            .not_themeable("opacity", "the one variant that dims rather than recolours: foreground at 90% idle and 70% pressed, full strength on hover (button/button.rs, ButtonVariant::text_color, hovered, active). Those are literals, and the model states no dimmed copy; the swatches show the dimmed colours upstream paints")
            .not_themeable("fill", "transparent in every state (button/button.rs, ButtonVariant::bg_color, hovered and active)"),
        ButtonKind::DefaultOutline => info.instance("variant", "no variant method, outlined: ButtonVariant::Default, which an outline fills with input_background() and edges with input, not with the button family (button/button.rs, ButtonVariant::outline_background)")
            .not_themeable("outline fill", "input_background() at rest, and input mixed toward transparent under the pointer: 50% hovered and 70% pressed, two literals (button/button.rs, ButtonVariant::outline_background)"),
        ButtonKind::PrimaryOutline => info.not_themeable("outline fill opacity", "0.1 at rest, 0.2 hovered, 0.4 pressed -- three literals, so the platform sets the hue and gpui-component sets how far it is faded (button/button.rs, ButtonVariant::outline_background)"),
        ButtonKind::Primary
        | ButtonKind::Secondary
        | ButtonKind::Danger
        | ButtonKind::Success
        | ButtonKind::Warning
        | ButtonKind::Info => info,
    };
    let info = match (state, disabled_pair.and_then(|r| r.button.disabled_opacity)) {
        (ButtonState::Idle, _) => info,
        (ButtonState::Disabled, Some(opacity)) => info
            .instance("fill and text", "button.body(DISABLED).fill and button.label(DISABLED).color, through geometry::button_disabled: upstream paints the variant's own fill and text at rest at 0.5, a literal, and then replays the caller's refinement over them (button/button.rs, ButtonVariant::disabled and RenderOnce for Button)")
            .config("opacity", if opacity < 1. {
                format!("button.disabled_opacity {}: geometry::button_disabled fades the whole Button by it, over the stated pair, the label with an opaque fill as one", percent_text(opacity))
            } else {
                format!("button.disabled_opacity {}: no fade, the stated pair painted as it is", percent_text(opacity))
            })
            .not_themeable("cursor", "the default arrow, not not-allowed: Button sets cursor_default, and only a link or text variant asks for a pointer (button/button.rs, Button::render)"),
        (ButtonState::Disabled, None) => match native.and_then(|r| button_disabled(r).err()) {
            Some(unstated) => info.config("fill and text", format!("gpui-component's own: the theme states no value gpui can take at {}, which geometry::button_disabled needs", unstated.home())),
            None => info,
        }
            .not_themeable("text", "the variant's own text colour at 0.5, drawn opaque over the window's background where the fill is not transparent, so the faded fill does not show through it (gpui-component/styled.rs, disabled_on_fill). button.label(DISABLED).color is modelled and carried, and upstream reads it nowhere (button/button.rs, ButtonVariant::disabled)")
            .not_themeable("opacity", "button.disabled_opacity is modelled; upstream fades by its own 0.5 instead (gpui-component/styled.rs, DISABLED_OPACITY), so the platform's figure has no receiver -- Tier U, not an absence")
            .not_themeable("cursor", "the default arrow, not not-allowed: Button sets cursor_default, and only a link or text variant asks for a pointer (button/button.rs, Button::render)"),
        (ButtonState::Loading, _) if icon && default_spinner => info
            .not_themeable("spinner", "in place of the button's icon (button/button_icon.rs, ButtonIcon). The Button is given no loading icon, so the Spinner turns its own default, gpui-component's Loader (gpui-component/spinner.rs, Spinner::new), which the connector's widget icons serve from the chosen icon theme (native-theme-gpui/icons/widget.rs, WidgetIcons): that theme's loading icon by the connector's table, not gpui-component's glyph. It inherits the button's text colour and turns every 0.8s, a literal (gpui-component/spinner.rs, Spinner::new)")
            .not_themeable("interaction", "inert, as a disabled button is, but not styled as one: it keeps its variant's colours and the whole button fades to 0.8 (button/button.rs, Button::interactive)"),
        (ButtonState::Loading, _) if icon => info
            .not_themeable("spinner", "in place of the button's icon (button/button_icon.rs, ButtonIcon). This one's icon is the chosen icon theme's loading icon, which the Button is also given as its loading icon, so the Spinner turns it in place of its own default (button/button.rs, Button::loading_icon), gpui-component's Loader, drawn as the application's icon resolver answers it (the `spinner icon` line says what is turned here). It inherits the button's text colour and turns every 0.8s, a literal (gpui-component/spinner.rs, Spinner::new)")
            .not_themeable("interaction", "inert, as a disabled button is, but not styled as one: it keeps its variant's colours and the whole button fades to 0.8 (button/button.rs, Button::interactive)"),
        (ButtonState::Loading, _) if default_spinner => info
            .not_themeable("spinner", "where an icon would sit: a loading Button without an icon shows a Spinner there (button/button.rs, RenderOnce for Button). This one is given no loading icon, so the Spinner turns its own default, gpui-component's Loader (gpui-component/spinner.rs, Spinner::new), which the connector's widget icons serve from the chosen icon theme (native-theme-gpui/icons/widget.rs, WidgetIcons): that theme's loading icon by the connector's table, not gpui-component's glyph. It inherits the button's text colour and turns every 0.8s, a literal (gpui-component/spinner.rs, Spinner::new)")
            .not_themeable("interaction", "inert, as a disabled button is, but not styled as one: it keeps its variant's colours and the whole button fades to 0.8 (button/button.rs, Button::interactive)"),
        (ButtonState::Loading, _) => info
            .not_themeable("spinner", "where an icon would sit: a loading Button without an icon shows a Spinner there, turning the Button's loading icon, or the Spinner's own default, gpui-component's Loader, drawn as the application's icon resolver answers it (the `spinner icon` line says what is turned here), where it is given none (button/button.rs:866-875, loading_icon; gpui-component/spinner.rs, Spinner::new). It inherits the button's text colour and turns every 0.8s, a literal (gpui-component/spinner.rs, Spinner::new)")
            .not_themeable("interaction", "inert, as a disabled button is, but not styled as one: it keeps its variant's colours and the whole button fades to 0.8 (button/button.rs, Button::interactive)"),
    };
    let info = match native {
        Some(r) => super::own_ring_not_drawn(
            info,
            &r.button.body(native_theme::WidgetState::FOCUSED),
            "button.body(FOCUSED).focus",
            true,
        ),
        None => info,
    };
    let info = match (kind, state, size, native) {
        (ButtonKind::Ghost, ButtonState::Idle, None, Some(r)) => flat_focus_stroke(info, t, r),
        _ => info,
    };
    let info = if icon && state == ButtonState::Idle {
        info.not_themeable("icon position", "leading, always: Button adds its icon before the label and has no setting for the other side (button/button.rs, Button::render)")
            .not_themeable("icon size", "size_3 / size_3p5 / size_4 / size_6 per the button's Size (icon.rs, Icon::into_svg) -- rems again, so it scales with the platform font, while icons.sizes is in absolute px and Button exposes no icon_size setter to take one")
    } else {
        info
    };
    match size {
        Some(size) => info
            .not_themeable("padding", "per Size only because this demo omits the refinement the other Button panels apply: upstream takes a copy of the caller's style before the Size arm sets its px_1 / px_2 / px_2p5 / px_3 (XSmall, Small, Medium, Large) and re-applies that copy afterwards (button/button.rs, Button), so the border.padding sides geometry::button carries would win. Left bare on purpose -- this is the panel that shows the enum")
            .not_themeable("min-height", "the same: the Size arm's h_5/h_6/h_8 is overruled by a refinement, so button.body(NONE).min_size[1] would arrive through geometry::button (button/button.rs, Button)")
            .instance("size", format!("{} via the Size enum", size_name(size))),
        None => info,
    }
}

/// A dialog's default Button built through
/// `native_theme_gpui::variants::default_button` under a theme that
/// gives it a look of its own, `r` (`demo::dialog_default_button`): at rest
/// `native_theme_gpui::geometry::default_button_rest`'s fill and frame, under the pointer
/// the variant's hover fill and its colour as the frame, pressed the plain
/// button's `button_active` in that frame, and the rest label at rest and
/// pressed, under the pointer the default button's own hovered label where a
/// rule that requires both states states it.
pub fn dialog_default(t: &Theme, r: &NtTheme) -> WidgetInfo {
    let width = stroke_width_of(&r.button.body(WidgetState::NONE));
    let info = WidgetInfo::new("Button").variant("Dialog default");
    let info = info
        .colors(stated_claim(
            "bg",
            "button.body(DEFAULT).fill",
            state_fill_of(
                &r.button.body(WidgetState::DEFAULT),
                "button.body(DEFAULT).fill",
            ),
            "native-theme-gpui/mapping/builders.rs:141",
        ))
        .colors(stated_claim(
            "text",
            "button.label(DEFAULT).color",
            text_color_of(&r.button.label(WidgetState::DEFAULT)),
            "native-theme-gpui/mapping/builders.rs:946",
        ));
    let rest = edge_claim(
        "border at rest",
        "button.body(DEFAULT).stroke.color",
        state_stroke_color_of(&r.button.body(WidgetState::DEFAULT)),
        width,
        "native-theme-gpui/mapping/builders.rs:142",
    )
    .or_else(|| {
        edge_claim(
            "border at rest",
            "button.body(NONE).stroke.color",
            stroke_color_of(&r.button.body(WidgetState::NONE)),
            width,
            "native-theme-gpui/mapping/builders.rs:143",
        )
    });
    let hovered = edge_claim(
        "border, hovered or pressed",
        "button.body(HOVER).stroke.color",
        state_stroke_color_of(&r.button.body(WidgetState::HOVER)),
        width,
        "native-theme-gpui/mapping/builders.rs:912",
    )
    .or_else(|| {
        edge_claim(
            "border, hovered or pressed",
            "button.body(DEFAULT).stroke.color",
            stroke_color_of(&r.button.body(WidgetState::DEFAULT)),
            width,
            "native-theme-gpui/mapping/builders.rs:913",
        )
    });
    let info = info.colors(rest).colors(hovered);
    let info = info
        .colors(stated_claim(
            "hover",
            "button.body(DEFAULT).fill",
            state_fill_of(
                &r.button.body(WidgetState::DEFAULT),
                "button.body(DEFAULT).fill",
            ),
            "native-theme-gpui/mapping/builders.rs:938",
        ))
        .color(claim(
            "active",
            "button_active",
            t.button_active,
            "native-theme-gpui/toolkit/variants.rs:165",
        ));
    let edge_note = if width.is_some_and(|width| width <= 0.0) {
        "none in any state: button.body(NONE).stroke.width is 0, and geometry::button's width replaces upstream's border_1, whose hover and press styles only recolour (button/button.rs, RenderOnce for Button)"
    } else {
        "button.body(DEFAULT).stroke.color at rest where a rule states it for DEFAULT (button.body(NONE).stroke.color where not), from geometry::default_button_rest after geometry::button, which gives the border button.body(NONE).stroke.width; hovered and pressed the variant's colour, button.body(HOVER).stroke.color where a rule states it for HOVER, else the default body's stroke -- gpui applies a hover style after the refinement (gpui/elements/div.rs, hover_style)"
    };
    styled_label_notes(info)
        .not_themeable("edge", edge_note)
        .not_themeable("shadow", "none: native_theme_gpui::variants::default_button builds its custom variant with .shadow(false) (native-theme-gpui/toolkit/variants.rs, default_button_from; button/button.rs, ButtonVariant::shadow)")
        .instance("variant", "native_theme_gpui::variants::default_button: a custom variant with the default button's hover fill (button.body(DEFAULT).fill), label (button.label(DEFAULT).color) at rest and pressed, its own hovered label (button.label(DEFAULT|HOVER).color, where a rule that requires both states states it; else the rest label under the pointer too, and never the plain hovered button's, which belongs to that button's hovered fill) and hovered and pressed frame and the plain button's pressed fill (button_active); its rest fill and frame are native_theme_gpui::geometry::default_button_rest's, refined after native_theme_gpui::geometry::button")
}

/// `info` with the label's two config lines of a Button the installed 0.8.0
/// theme styles through `native_theme_gpui::geometry::button`: the weight it carries,
/// and the size `native_theme_gpui::geometry::button_label` gives the label
/// (`demo::labelled`, which every labelled Button goes through).
fn styled_label_notes(info: WidgetInfo) -> WidgetInfo {
    label_size_note(info.config("font-weight", "geometry::button carries button.label(NONE).weight. The label is a child that sets its own size from the Size enum (sizing.rs, button_text_size) and would overrule a size from here, but it sets no weight and neither does anything else on that path, so the platform's weight cascades (button/button.rs, Button::render)"))
}

/// `info` with the label size line of a Button labelled through
/// `demo::labelled`, which reads `native_theme_gpui::geometry::button_label`.
fn label_size_note(info: WidgetInfo) -> WidgetInfo {
    info.config("label size", "button.label(NONE).size_px through native_theme_gpui::geometry::button_label on the label, which the showcase passes as the Button's child: upstream sizes a .label() from the Size enum on the content element (sizing.rs, button_text_size; button/button.rs, Button::render), which a style on the Button does not reach and a child's own size overrules")
}

/// `info` with the flat button's keyboard focus stroke,
/// `button.body(FOCUS_VISIBLE; variant=Flat).stroke.color`, where a rule of
/// `r`, the installed 0.8.0 theme, states it for the state, on a Ghost
/// Button `geometry::button` edges at `button.body(NONE).stroke.width`: not
/// mapped where gpui-component's own focus treatment draws another colour or
/// on another trigger. Upstream styles a focused Button after the caller's
/// style and gives no hook for it (gpui-component/button/button.rs:1031-1033), only while the
/// last input was the keyboard (gpui-component/styled.rs, is_focus_visible):
/// its border in `ring`, with the band round it where the band is on, and
/// with no border width and the band off a 1 px line inside the edge in the
/// variant's text colour at 60 % (gpui-component/styled.rs:395-455, focus_style;
/// button/button.rs:23, FOCUS_LINE_OPACITY; :724-730). The trigger differs where a focus that did not
/// follow a key, `button.body(FOCUSED; variant=Flat)`, gives a visible
/// stroke, a colour whose alpha is above 0 (0.8.0 spec §2, `from_state`):
/// upstream draws no focus look for that focus. `info` as it is where no rule
/// states the stroke for the state, or where both agree with what upstream
/// draws.
pub(crate) fn flat_focus_stroke(info: WidgetInfo, t: &Theme, r: &NtTheme) -> WidgetInfo {
    let home = "button.body(FOCUS_VISIBLE; variant=Flat).stroke.color";
    let keyed = r
        .button
        .body(ButtonQuery::flat().state(WidgetState::FOCUS_VISIBLE));
    if !keyed.from_state.contains(PartStated::STROKE) {
        return info;
    }
    let stated = state_stroke_color_of(&keyed);
    let pointer = state_stroke_color_of(
        &r.button
            .body(ButtonQuery::flat().state(WidgetState::FOCUSED)),
    );
    let bordered = stroke_width_of(&r.button.body(WidgetState::NONE)).is_some_and(|w| w > 0.0);
    let (drawn, line) = if bordered || t.focus_ring {
        (
            t.ring,
            format!(
                "its border in ThemeColor ring, {}{}",
                super::as_rgba(t.ring),
                if t.focus_ring {
                    ", with the band round it"
                } else {
                    ""
                }
            ),
        )
    } else {
        let inside = t.secondary_foreground.opacity(0.6);
        (
            inside,
            format!(
                "with no border width a 1 px line inside its edge in the variant's text colour, secondary_foreground, at 60 %, {} (button/button.rs:23, FOCUS_LINE_OPACITY; :724-730)",
                super::as_rgba(inside)
            ),
        )
    };
    let mut why = Vec::new();
    match stated {
        Some(colour) if colour == drawn => {}
        Some(colour) => why.push(format!(
            "the stated colour, {}, is drawn nowhere",
            super::as_rgba(colour)
        )),
        None => why.push(
            "the rule states it in a form gpui cannot draw (not one stroke of one colour, nor none)"
                .to_string(),
        ),
    }
    if let Some(colour) = pointer.filter(|colour| colour.a > 0.0) {
        why.push(format!(
            "a focus that did not follow a key, whose stroke button.body(FOCUSED; variant=Flat).stroke.color is {}, is not drawn",
            super::as_rgba(colour)
        ));
    }
    if why.is_empty() {
        return info;
    }
    info.config(
        "focus stroke",
        format!(
            "not mapped: a rule states {home}, and gpui-component styles a focused Button after the caller's style, with no hook for it (gpui-component/button/button.rs:1031-1033), only while the last input was the keyboard (gpui-component/styled.rs, is_focus_visible): {line} (gpui-component/styled.rs:395-455, focus_style). So {}",
            why.join("; and ")
        ),
    )
}

/// `info` with the hovered label of a Button built on a custom variant over
/// `native_theme_gpui::toolkit::variants::ghost_button`, whose label is `hovered`'s
/// home where a rule states it: the variant's `hover_foreground` under the
/// pointer, else its foreground as at rest, where gpui-component's own ghost
/// letters `accent_foreground` under the pointer.
fn hovered_label(info: WidgetInfo, hovered: &str) -> WidgetInfo {
    info.config(
        "hover text",
        format!("{hovered} where a rule states it for the state, the variant's hover_foreground; else the variant's foreground, as at rest, and so wherever the Button falls back to toolkit::variants::ghost_button: no 0.8.0 theme is installed, or it states a home the variant reads (the hovered outline or label) in a form gpui cannot take (gpui-component/button/button.rs, ButtonVariant::hovered, Custom arm). Pressed the label keeps the foreground (gpui-component/button/button.rs, ButtonVariant::active). gpui-component's own ghost's accent_foreground under the pointer (gpui-component/button/button.rs, ButtonVariant::hovered, Ghost arm) is not drawn"),
    )
}

/// The variant line of a Ghost Button built with
/// `native_theme_gpui::variants::ghost_button`, and its hovered label.
fn ghost_variant(info: WidgetInfo) -> WidgetInfo {
    hovered_label(info, "button.label(HOVER; variant=Flat).color").instance("variant", "native_theme_gpui::variants::ghost_button: native_theme_gpui::toolkit::variants::ghost_button, flat like gpui-component's .ghost(), but with the platform's button.body(HOVER; variant=Flat).fill / button.body(PRESSED; variant=Flat).fill, the flat button's label, button.label(NONE; variant=Flat).color, as its foreground where stated, and the flat button's hovered outline, button.body(HOVER; variant=Flat).stroke.color, as its colour where a rule states it for the state; with none, or where no 0.8.0 theme is installed or it states that outline or the flat button's hovered label in a form gpui cannot take, toolkit::variants::ghost_button as it is (support::ghost_variant). Upstream's own .ghost() would hover with the item-highlight pair (button/button.rs, ButtonVariant::hovered Ghost arm), which is the menu's hover fill (`menu.item(HOVER).fill`), not a button hover")
}

/// `info` with what the page's Ghost Button paints, unrefined but for
/// `native_theme_gpui::geometry::ghost_button_rest`, under the installed 0.8.0 theme
/// `native`, and its variant line: the status bar's side-panel toggle is
/// that Ghost too, and takes it from here so the two cannot drift apart.
pub(super) fn native_ghost(info: WidgetInfo, t: &Theme, native: Option<&NtTheme>) -> WidgetInfo {
    let info = ghost_label(info, t, native);
    let info = info.colors(edge(t, ButtonKind::Ghost, None));
    let info = under_the_pointer(t, ButtonKind::Ghost)
        .into_iter()
        .fold(info, WidgetInfo::color);
    ghost_outline_line(ghost_variant(info), native)
}

/// The variant line of a tool Button built with
/// `native_theme_gpui::variants::toolbar_button`, and its hovered label.
fn toolbar_variant(info: WidgetInfo) -> WidgetInfo {
    hovered_label(info, "toolbar.button_label(HOVER).color").instance("variant", "native_theme_gpui::variants::toolbar_button: native_theme_gpui::toolkit::variants::ghost_button with the platform's toolbar button states where a rule of the theme states them for the state, toolbar.button(HOVER).fill, toolbar.button(PRESSED).fill and the outline toolbar.button(HOVER).stroke.color; for each fill it leaves unstated gpui-component's own toolbar button's, the ghost one a Toolbar makes of a Button it takes by child (accent, at half alpha in dark mode, under the pointer, button_active pressed; button/button.rs, Button::prepare_for_toolbar and ButtonVariant::hovered / active, Ghost arms), not the flat button's; and no edge where it states no outline (support::toolbar_variant). It goes into a Toolbar by content, not child, which would make it a .ghost() again (toolbar.rs, ToolbarItem), whose hover would recolour the label too")
}

/// What a tool Button built from the theme's toolbar states
/// ([`ToolVariant::Toolbar`]) is filled with under the pointer where no rule
/// states `toolbar.button(HOVER).fill`: gpui-component's own toolbar
/// button's, the ghost's accent, at half alpha in dark mode
/// (`native_theme_gpui::variants::toolbar_button`).
fn own_toolbar_hover(t: &Theme) -> ColorClaim {
    if t.is_dark() {
        claim(
            "hover bg",
            "accent",
            t.accent.opacity(0.5),
            "native-theme-gpui/mapping/variants.rs:129",
        )
    } else {
        claim(
            "hover bg",
            "accent",
            t.accent,
            "native-theme-gpui/mapping/variants.rs:127",
        )
    }
}

/// What a tool Button built from the theme's toolbar states
/// ([`ToolVariant::Toolbar`]) is filled with while pressed where no rule
/// states `toolbar.button(PRESSED).fill`: gpui-component's own toolbar
/// button's, the ghost's `button_active` (`native_theme_gpui::variants::toolbar_button`).
fn own_toolbar_active(t: &Theme) -> ColorClaim {
    claim(
        "active bg",
        "button_active",
        t.button_active,
        "native-theme-gpui/mapping/variants.rs:136",
    )
}

/// `info` with what a tool Button built with
/// `native_theme_gpui::variants::toolbar_button` paints, and its
/// variant line: the hover and pressed fills `toolbar.button(HOVER).fill`
/// and `toolbar.button(PRESSED).fill` where a rule of `native` states them
/// for the state, else gpui-component's own toolbar button's
/// ([`own_toolbar_hover`], [`own_toolbar_active`]), and the outline under
/// the pointer and while pressed, `toolbar.button(HOVER).stroke.color`, at
/// the width `native_theme_gpui::geometry::toolbar_button_rest` gives the border
/// ([`rest_border`]). Each state's colour is the theme's or gpui-component's
/// own only where the variant is built from it (`from`); where it fell back
/// on `toolkit::variants::ghost_button`, the flat button's tokens.
/// The window's toolbar buttons, the Buttons page's toolbar items and the
/// Basic page's icon buttons take it from here so they cannot drift apart.
pub(super) fn native_toolbar(
    info: WidgetInfo,
    t: &Theme,
    native: Option<&NtTheme>,
    from: ToolVariant,
) -> WidgetInfo {
    let states = from.states(native);
    let info = info.color(claim(
        "text",
        "secondary_foreground",
        t.secondary_foreground,
        "native-theme-gpui/toolkit/variants.rs:63",
    ));
    let hover = states
        .map(|r| {
            stated_claim(
                "hover bg",
                "toolbar.button(HOVER).fill",
                state_fill_of(
                    &r.toolbar.button(WidgetState::HOVER),
                    "toolbar.button(HOVER).fill",
                ),
                "native-theme-gpui/mapping/builders.rs:759",
            )
        })
        .unwrap_or_default();
    let info = info.colors(hover.or_own(if from == ToolVariant::Toolbar {
        own_toolbar_hover(t)
    } else {
        claim(
            "hover bg",
            "secondary_hover",
            t.secondary_hover,
            "native-theme-gpui/toolkit/variants.rs:64",
        )
    }));
    let active = states
        .map(|r| {
            stated_claim(
                "active bg",
                "toolbar.button(PRESSED).fill",
                state_fill_of(
                    &r.toolbar.button(WidgetState::PRESSED),
                    "toolbar.button(PRESSED).fill",
                ),
                "native-theme-gpui/mapping/builders.rs:763",
            )
        })
        .unwrap_or_default();
    let info = info.colors(active.or_own(if from == ToolVariant::Toolbar {
        own_toolbar_active(t)
    } else {
        claim(
            "active bg",
            "secondary_active",
            t.secondary_active,
            "native-theme-gpui/toolkit/variants.rs:65",
        )
    }));
    let edge = edge_claim(
        "border, hovered or pressed",
        "toolbar.button(HOVER).stroke.color",
        states.and_then(|r| state_stroke_color_of(&r.toolbar.button(WidgetState::HOVER))),
        rest_border(native),
        "native-theme-gpui/mapping/builders.rs:760",
    );
    from.line(info.colors(edge))
}

/// The width of the transparent border `native_theme_gpui::geometry::toolbar_button_rest`
/// gives a tool Button under `native`, `button.body(NONE).stroke.width`,
/// where a rule states the toolbar's outline,
/// `toolbar.button(HOVER).stroke.color`, and the builder applies; `None`
/// where it gives none.
pub(super) fn rest_border(native: Option<&NtTheme>) -> Option<f32> {
    native
        .filter(|r| native_theme_gpui::geometry::toolbar_button_rest(r).is_ok())
        .filter(|r| state_stroke_color_of(&r.toolbar.button(WidgetState::HOVER)).is_some())
        .and_then(|r| stroke_width_of(&r.button.body(WidgetState::NONE)))
}

/// The fill and corner radius `native_theme_gpui::geometry::toolbar_button_rest` lays
/// over a tool Button at rest under `native`, `toolbar.button(NONE)`'s, each
/// where stated; each `None` where unstated, or where that refinement cannot
/// be built and is not applied. Upstream replays the refinement over the
/// selected and disabled styles (button/button.rs, RenderOnce for Button).
pub(super) fn rest_capsule(native: Option<&NtTheme>) -> (Option<Hsla>, Option<f32>) {
    let Some(r) = native.filter(|r| native_theme_gpui::geometry::toolbar_button_rest(r).is_ok())
    else {
        return (None, None);
    };
    let rest = r.toolbar.button(WidgetState::NONE);
    (drawn_fill(&rest), radius_of(&rest))
}

/// What a tool Button's variant is built from, `support::toolbar_variant`'s
/// outcome, which its colour claims follow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ToolVariant {
    /// `native_theme_gpui::variants::toolbar_button`: the installed theme's toolbar
    /// states over `toolkit::variants::ghost_button`, gpui-component's own toolbar
    /// button's fill for each state they leave unstated.
    Toolbar,
    /// `toolkit::variants::ghost_button` alone, with no state of the theme's over it:
    /// no 0.8.0 theme is installed (`None`), or it states the home it holds
    /// in a form gpui cannot take, which `native_theme_gpui::variants::toolbar_button`
    /// needs.
    Ghost(Option<Unmapped>),
}

impl ToolVariant {
    /// The theme whose toolbar states the variant draws: `native` where the
    /// variant is built from it, else none.
    fn states(self, native: Option<&NtTheme>) -> Option<&NtTheme> {
        match self {
            Self::Toolbar => native,
            Self::Ghost(_) => None,
        }
    }

    /// `info` with the variant's line: `toolbar_button`'s, or, where it fell
    /// back, which home it lacked (`WidgetInfo::variant_unmapped`).
    fn line(self, info: WidgetInfo) -> WidgetInfo {
        match self {
            Self::Ghost(Some(unstated)) => info.variant_unmapped("toolbar_button", unstated),
            Self::Toolbar | Self::Ghost(None) => toolbar_variant(info),
        }
    }
}

/// The "fill" note of a tool Button built with
/// `native_theme_gpui::variants::toolbar_button`: what it fills with
/// at rest, `toolbar.button(NONE).fill` where stated ([`rest_capsule`]),
/// under the pointer and while pressed under `native`, each state
/// the toolbar's home where a rule of `native` states it and the variant is
/// built from it (`from`), else, where the variant is built from the
/// theme, gpui-component's own toolbar button's token, and where it fell
/// back, the flat button's, as [`native_toolbar`] claims them.
pub(super) fn toolbar_fill(native: Option<&NtTheme>, from: ToolVariant) -> String {
    let states = from.states(native);
    let ruled =
        |state| states.is_some_and(|r| drawn_state_fill(&r.toolbar.button(state)).is_some());
    let own = from == ToolVariant::Toolbar;
    let hover = match (ruled(WidgetState::HOVER), own) {
        (true, _) => "toolbar.button(HOVER).fill",
        (false, true) => {
            "gpui-component's own toolbar button's, the ghost's accent (at half alpha in dark mode)"
        }
        (false, false) => "ghost_button's secondary_hover",
    };
    let pressed = match (ruled(WidgetState::PRESSED), own) {
        (true, _) => "toolbar.button(PRESSED).fill",
        (false, true) => "gpui-component's own toolbar button's, the ghost's button_active",
        (false, false) => "ghost_button's secondary_active",
    };
    if rest_capsule(native).0.is_some() {
        format!(
            "toolbar.button(NONE).fill at rest: native_theme_gpui::geometry::toolbar_button_rest's fill, in place of the variant's own, its colour mixed toward transparent (button/button.rs, ButtonVariant::bg_color); under the pointer {hover}, and pressed {pressed}"
        )
    } else if rest_border(native).is_some() {
        format!(
            "none at rest: native_theme_gpui::geometry::toolbar_button_rest's transparent fill replaces the variant's own, its colour toolbar.button(HOVER).stroke.color mixed toward transparent (button/button.rs, ButtonVariant::bg_color); under the pointer {hover}, and pressed {pressed}"
        )
    } else {
        format!(
            "none at rest: the variant's colour is ghost_button's, transparent (button/button.rs, ButtonCustomVariant::new), and a custom variant fills at rest with that colour mixed toward transparent (button/button.rs, ButtonVariant::bg_color); under the pointer {hover}, and pressed {pressed}"
        )
    }
}

/// `info` with what a selected Button built with
/// `native_theme_gpui::toolkit::variants::ghost_button` paints, and its variant line.
/// Upstream fills a selected Button with its variant's selected style,
/// which for a custom variant is the variant's active colour and its
/// foreground (button/button.rs, ButtonVariant::selected), and gives it no
/// hover style, and no press style but the caller's `Button::active_style`,
/// which the showcase gives none: it registers the hover on every Button, but
/// paints it only while the Button is neither disabled, loading nor selected
/// (gpui-component/button/button.rs, RenderOnce for Button).
pub(super) fn native_ghost_selected(
    info: WidgetInfo,
    t: &Theme,
    native: Option<&NtTheme>,
) -> WidgetInfo {
    let info = info.color(claim(
        "selected bg",
        "secondary_active",
        t.secondary_active,
        "native-theme-gpui/toolkit/variants.rs:65",
    ));
    ghost_variant(ghost_label(info, t, native))
}

/// What the status bar's side-panel toggle is drawn with while it is on,
/// `demo::checked_toggle`'s outcome, which its colour claims follow.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum GhostChecked {
    /// `demo::ghost_checked_variant`: `native_theme_gpui::variants::ghost_button` with
    /// `fill`, `button.body(CHECKED; variant=Flat).fill`, as its active
    /// colour and `text`, `button.label(CHECKED; variant=Flat).color`, as
    /// its foreground, each `None` where no rule states it for the state.
    Checked {
        fill: Option<Hsla>,
        text: Option<Hsla>,
    },
    /// gpui-component's own selected ghost, `ButtonKind::Ghost`: no 0.8.0
    /// theme is installed (`None`), or it states a home the checked variant
    /// needs in a form gpui cannot take.
    Ghost(Option<Unmapped>),
}

/// `info` with what the status bar's side-panel toggle paints while it is
/// on, a selected Button drawn as `drawn` says (`demo::panel_toggle`): with
/// the checked variant, its fill and text
/// `button.body(CHECKED; variant=Flat).fill` and
/// `button.label(CHECKED; variant=Flat).color` where a rule states each for
/// the state, each named in a note, else claimed as
/// [`native_ghost_selected`] claims it, gpui-component's own selected
/// ghost's (0.8.0 spec §10, rule 0a); without it, both claimed so, and the home
/// it lacked named.
pub(super) fn native_ghost_checked(
    info: WidgetInfo,
    t: &Theme,
    native: Option<&NtTheme>,
    drawn: GhostChecked,
) -> WidgetInfo {
    let (fill, text) = match drawn {
        GhostChecked::Checked { fill, text } => (fill, text),
        GhostChecked::Ghost(None) => return native_ghost_selected(info, t, native),
        GhostChecked::Ghost(Some(unmapped)) => {
            return native_ghost_selected(info, t, native).instance(
                "checked colours",
                format!("{unmapped}: gpui-component's own selected ghost is drawn"),
            );
        }
    };
    // The claim gate reads no home with an axis value, so a stated checked
    // colour is named in a note, which the Widget Info rows' homes repeat.
    let info = match fill {
        Some(fill) => info.instance(
            "selected bg",
            format!(
                "button.body(CHECKED; variant=Flat).fill {}, the checked variant's active colour (demo::ghost_checked_variant)",
                super::as_rgba(fill)
            ),
        ),
        None => info.color(claim(
            "selected bg",
            "secondary_active",
            t.secondary_active,
            "native-theme-gpui/toolkit/variants.rs:65",
        )),
    };
    let info = match text {
        Some(text) => info.instance(
            "text",
            format!(
                "button.label(CHECKED; variant=Flat).color {}, the checked variant's foreground (demo::ghost_checked_variant)",
                super::as_rgba(text)
            ),
        ),
        None => info.color(claim(
            "text",
            "secondary_foreground",
            t.secondary_foreground,
            "native-theme-gpui/toolkit/variants.rs:63",
        )),
    };
    ghost_variant(info)
}

/// Where a checked tool Button's fill comes from, as [`toolbar_checked`]
/// claims it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CheckedFill {
    /// `toolbar.button(CHECKED).fill`, under the checked text.
    Checked,
    /// `toolbar.button(PRESSED).fill`, under the variant's text.
    Pressed,
    /// gpui-component's own selected ghost's fill, `secondary_active`, which
    /// `native_theme_gpui::geometry::toolbar_button_checked` sets where no rule states the
    /// checked fill, under the variant's text.
    Own,
    /// `native_theme_gpui::geometry::toolbar_button_rest`'s fill, `toolbar.button(NONE).fill`
    /// where stated, else its transparent one, which gpui-component replays
    /// over the selected style (button/button.rs, RenderOnce for Button) and
    /// no checked fill replaces.
    Rest,
    /// The custom variant's selected fill, its pressed one, under its text:
    /// gpui-component's own toolbar button's `button_active` where the
    /// variant is built from the theme's toolbar states, else the flat
    /// button's `secondary_active`.
    Variant,
}

/// The fill [`toolbar_checked`] claims for a checked tool Button from the
/// parts it reads -- `checked`, `toolbar.button(CHECKED)`; `pressed`,
/// `toolbar.button(PRESSED)` --
/// `applied` being whether `native_theme_gpui::geometry::toolbar_button_checked` applies,
/// `cleared` whether `native_theme_gpui::geometry::toolbar_button_rest` gives the Button
/// a fill, its transparent one ([`rest_border`]) or `toolbar.button(NONE).fill`
/// ([`rest_capsule`]), `states` whether the variant is
/// built from the theme's toolbar states ([`ToolVariant::Toolbar`]): where
/// the builder applies, the checked fill where its rules state it, else
/// gpui-component's own selected ghost's (`native_theme_gpui::builders::toolbar_button_checked`);
/// else, where the rest refinement gives the fill, its fill; else the
/// variant's selected fill, its pressed one (button/button.rs,
/// ButtonVariant::selected): the toolbar's pressed fill where the variant
/// is built from the toolbar's states and a rule states it, else the
/// variant's own.
pub(crate) fn checked_fill(
    checked: &PartStyle,
    pressed: &PartStyle,
    applied: bool,
    cleared: bool,
    states: bool,
) -> CheckedFill {
    let stated = |part: &PartStyle| drawn_state_fill(part).is_some();
    if applied && stated(checked) {
        CheckedFill::Checked
    } else if applied {
        CheckedFill::Own
    } else if cleared {
        CheckedFill::Rest
    } else if states && stated(pressed) {
        CheckedFill::Pressed
    } else {
        CheckedFill::Variant
    }
}

/// The fill and text a checked tool Button claims under `native`, as
/// [`toolbar_checked`] says, `applied` being whether
/// `native_theme_gpui::geometry::toolbar_button_checked` applies under it, `from` what
/// the variant is built from.
fn toolbar_checked_colors(
    info: WidgetInfo,
    t: &Theme,
    native: Option<&NtTheme>,
    applied: bool,
    from: ToolVariant,
) -> WidgetInfo {
    let source = native.map_or(CheckedFill::Variant, |r| {
        checked_fill(
            &r.toolbar.button(WidgetState::CHECKED),
            &r.toolbar.button(WidgetState::PRESSED),
            applied,
            rest_border(native).is_some() || rest_capsule(native).0.is_some(),
            from == ToolVariant::Toolbar,
        )
    });
    match (source, native) {
        (CheckedFill::Checked, Some(r)) => {
            let fill = stated_claim(
                "checked fill",
                "toolbar.button(CHECKED).fill",
                state_fill_of(
                    &r.toolbar.button(WidgetState::CHECKED),
                    "toolbar.button(CHECKED).fill",
                ),
                "native-theme-gpui/mapping/builders.rs:738",
            );
            // The toolbar's checked label, else the push button's, else none
            // set, so the variant's one foreground letters it.
            let text = stated_claim(
                "checked text",
                "toolbar.button_label(CHECKED).color",
                state_text_color_of(&r.toolbar.button_label(WidgetState::CHECKED)),
                "native-theme-gpui/mapping/builders.rs:728",
            )
            .or_else(|| {
                stated_claim(
                    "checked text",
                    "button.label(CHECKED).color",
                    state_text_color_of(&r.button.label(WidgetState::CHECKED)),
                    "native-theme-gpui/mapping/builders.rs:733",
                )
            })
            .or_else(|| {
                Some(claim(
                    "checked text",
                    "secondary_foreground",
                    t.secondary_foreground,
                    "native-theme-gpui/toolkit/variants.rs:63",
                ))
            });
            info.colors(fill).colors(text)
        }
        (source, native) => {
            let active = match (source, native) {
                (CheckedFill::Pressed, Some(r)) => stated_claim(
                    "selected bg",
                    "toolbar.button(PRESSED).fill",
                    // `checked_fill` gives `Pressed` only where the fill
                    // is drawn, so it is no `Unmapped` here.
                    state_fill_of(
                        &r.toolbar.button(WidgetState::PRESSED),
                        "toolbar.button(PRESSED).fill",
                    )
                    .ok()
                    .flatten(),
                    "native-theme-gpui/mapping/builders.rs:763",
                ),
                // `checked_fill` gives `Rest` only where `toolbar_button_rest`
                // applies, which lays this fill over the selected style.
                (CheckedFill::Rest, Some(r)) => stated_claim(
                    "selected bg",
                    "toolbar.button(NONE).fill",
                    fill_of(
                        &r.toolbar.button(WidgetState::NONE),
                        "toolbar.button(NONE).fill",
                    )
                    .ok()
                    .flatten(),
                    "native-theme-gpui/mapping/builders.rs:1049",
                ),
                (CheckedFill::Own, Some(_)) => Some(claim(
                    "selected bg",
                    "secondary_active",
                    t.secondary_active,
                    "native-theme-gpui/mapping.rs:994",
                )),
                _ => None,
            };
            let info = match (active, source) {
                (Some(active), _) => info.color(active),
                (None, CheckedFill::Rest) => info.not_themeable(
                    "selected bg",
                    "none: native_theme_gpui::geometry::toolbar_button_rest's transparent fill, which gpui-component replays over the selected style (button/button.rs, RenderOnce for Button) and native_theme_gpui::geometry::toolbar_button_checked replaces only where it applies",
                ),
                (None, _) if from == ToolVariant::Toolbar => info.color(claim(
                    "selected bg",
                    "button_active",
                    t.button_active,
                    "native-theme-gpui/mapping/variants.rs:136",
                )),
                (None, _) => info.color(claim(
                    "selected bg",
                    "secondary_active",
                    t.secondary_active,
                    "native-theme-gpui/toolkit/variants.rs:65",
                )),
            };
            info.color(claim(
                "text",
                "secondary_foreground",
                t.secondary_foreground,
                "native-theme-gpui/toolkit/variants.rs:63",
            ))
        }
    }
}

/// `info` with what a checked tool Button paints, in place of what
/// [`native_toolbar`] claims for an unchecked one:
/// `native_theme_gpui::geometry::toolbar_button_checked`'s fill and text where a rule of
/// `native` states the toolbar's checked fill, `toolbar.button(CHECKED).fill`;
/// else the selected fill that builder sets, `toolbar.button(PRESSED).fill`,
/// else `button.body(PRESSED).fill`, or, as [`native_ghost_selected`] says,
/// the variant's active colour, under the variant's one foreground; and its
/// pen, `toolbar.button(CHECKED).stroke.color`, where a rule states it, at
/// [`rest_border`]'s width. Where the builder lacks a home it reads, it is
/// not applied, and the variant's selected style stands. Upstream draws no
/// hover or press style on a selected Button, so it claims no hover or
/// pressed fill, and the edge stays the rest one under the pointer.
fn toolbar_checked(
    info: WidgetInfo,
    t: &Theme,
    native: Option<&NtTheme>,
    from: ToolVariant,
) -> WidgetInfo {
    let applied = native.filter(|r| native_theme_gpui::geometry::toolbar_button_checked(r).is_ok());
    let info = toolbar_checked_colors(info, t, native, applied.is_some(), from);
    // The pen's width is toolbar_button_rest's, which sets one only where the
    // toolbar's hover outline is stated.
    let info = info.colors(edge_claim(
        "checked edge",
        "toolbar.button(CHECKED).stroke.color",
        applied.and_then(|r| state_stroke_color_of(&r.toolbar.button(WidgetState::CHECKED))),
        rest_border(native),
        "native-theme-gpui/mapping/builders.rs:742",
    ));
    info.not_themeable(
        "hover outline while checked",
        "gpui-component draws no hover style on a selected Button (button/button.rs, RenderOnce for Button: the hover style returns early while selected), and replays the caller's refinement over the selected state, so the edge stays the rest one, the checked pen where the theme states it",
    )
}

/// The Size a tool button is built at: what upstream lays a labelled Button
/// of it out at (button/button.rs, RenderOnce for Button).
#[derive(Clone, Copy)]
pub(crate) enum ToolSize {
    /// The default Size, `Size::Medium`: `h_8` with `px_2p5`.
    Medium,
    /// `Size::Small`: `h_6` with `px_2`.
    Small,
}

impl ToolSize {
    /// Upstream's height, its side padding, and the Size's name.
    fn upstream(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::Medium => ("h_8", "px_2p5", "the default Size"),
            Self::Small => ("h_6", "px_2", "Size::Small"),
        }
    }
}

/// `info` given a tool button's size and corners, a Ghost at `size` refined
/// by `demo::tool_box_of` where the 0.8.0 theme `native` is installed:
/// rounded by `button.body(NONE).corners` where stated, and padded by the
/// `button.body(NONE)` padding sides it states, with no fixed height where a
/// top or bottom side is stated, upstream's height, side padding and radius
/// standing only for what it leaves unstated; with no native theme,
/// upstream's whole. `icon_child` is whether the icon is the Button's child,
/// which has upstream lay it out as a labelled Button. `outline` is the
/// border a refinement after the box gives the Button, which it takes off
/// each stated side ([`Edge`]).
pub(crate) fn tool_button_size(
    info: WidgetInfo,
    size: ToolSize,
    icon_child: bool,
    native: Option<&NtTheme>,
    outline: Option<Edge>,
) -> WidgetInfo {
    tool_box_size(info, size, icon_child, native.map(ToolBox::of), outline)
}

/// A border a refinement applied after a tool button's box lays out, which
/// it takes off each stated padding side, floored at 0.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Edge {
    /// Its width.
    pub width: f32,
    /// The home the width is read at.
    pub home: &'static str,
    /// The border, named with the refinement that gives it.
    pub border: &'static str,
}

impl Edge {
    /// `native_theme_gpui::geometry::toolbar_button_rest`'s transparent border, `width`
    /// wide, where the theme states the toolbar's outline ([`rest_border`]).
    pub(crate) fn toolbar_rest(width: f32) -> Self {
        Self {
            width,
            home: "button.body(NONE).stroke.width",
            border: "the transparent border native_theme_gpui::geometry::toolbar_button_rest gives the Button",
        }
    }

    /// `native_theme_gpui::geometry::ghost_button_checked`'s border on a selected flat
    /// Button, in the checked flat body's pen where a rule states it for
    /// `CHECKED` and the refinement can be built under `native`.
    pub(crate) fn ghost_checked(native: Option<&NtTheme>) -> Option<Self> {
        Self::flat(
            native,
            native_theme_gpui::geometry::ghost_button_checked,
            WidgetState::CHECKED,
            "button.body(CHECKED; variant=Flat).stroke.width",
            "the border in the checked flat pen native_theme_gpui::geometry::ghost_button_checked gives the selected Button",
        )
    }

    /// `native_theme_gpui::geometry::ghost_button_rest`'s transparent border on a flat
    /// Button at rest, of the hovered flat body's stroke width, where a rule
    /// states that stroke for `HOVER` and the refinement can be built under
    /// `native`.
    pub(crate) fn ghost_rest(native: Option<&NtTheme>) -> Option<Self> {
        Self::flat(
            native,
            native_theme_gpui::geometry::ghost_button_rest,
            WidgetState::HOVER,
            "button.body(HOVER; variant=Flat).stroke.width",
            "the transparent border native_theme_gpui::geometry::ghost_button_rest gives the Button",
        )
    }

    /// The border `refinement` gives a flat Button under `native`, where it
    /// can be built and a rule states `button.body(state; variant=Flat)`'s
    /// stroke for `state`: that stroke's width, read at `home`.
    fn flat(
        native: Option<&NtTheme>,
        refinement: fn(&NtTheme) -> native_theme_gpui::Mapped<gpui::StyleRefinement>,
        state: WidgetState,
        home: &'static str,
        border: &'static str,
    ) -> Option<Self> {
        let r = native.filter(|r| refinement(r).is_ok())?;
        let body = r.button.body(ButtonQuery::flat().state(state));
        state_stroke_color_of(&body)?;
        Some(Self {
            width: stroke_width_of(&body)?,
            home,
            border,
        })
    }
}

/// [`tool_button_size`] of a toolbar Button, refined by
/// `native_theme_gpui::geometry::toolbar_button_rest` after its box: its outline
/// [`rest_border`], its corners `toolbar.button(NONE).corners` where
/// stated ([`ToolBox::of_toolbar`]), and its margin [`toolbar_margin`].
pub(crate) fn toolbar_button_size(
    info: WidgetInfo,
    size: ToolSize,
    icon_child: bool,
    native: Option<&NtTheme>,
) -> WidgetInfo {
    let info = tool_box_size(
        info,
        size,
        icon_child,
        native.map(ToolBox::of_toolbar),
        rest_border(native).map(Edge::toolbar_rest),
    );
    let info = match native.and_then(toolbar_least_size) {
        Some(least) => info.config("least size", least),
        None => info,
    };
    match native.and_then(toolbar_margin) {
        Some(margin) => info.config("margin", margin),
        None => info,
    }
}

/// The least size `native_theme_gpui::geometry::toolbar_button_rest` gives
/// a toolbar Button's frame under `r`, the width and height
/// `toolbar.button(NONE).min_size` states; `None` where it states neither,
/// or where that refinement cannot be built and is not applied.
fn toolbar_least_size(r: &NtTheme) -> Option<String> {
    native_theme_gpui::geometry::toolbar_button_rest(r).ok()?;
    let [width, height] = r.toolbar.button(WidgetState::NONE).min_size;
    let sides: Vec<String> = [
        ("width", "toolbar.button(NONE).min_size[0]", width),
        ("height", "toolbar.button(NONE).min_size[1]", height),
    ]
    .into_iter()
    .filter_map(|(side, home, v)| v.map(|v| format!("{side} {}px, {home}", px_text(v))))
    .collect();
    (!sides.is_empty()).then(|| {
        format!(
            "at least {}, which native_theme_gpui::geometry::toolbar_button_rest sets on the frame over the Button's own size",
            sides.join(", and ")
        )
    })
}

/// The margin `native_theme_gpui::geometry::toolbar_button_rest` lays round
/// a toolbar Button's frame under `r`, the sides `toolbar.button(NONE)`
/// states; `None` where it states none, or where that refinement cannot be
/// built and is not applied.
fn toolbar_margin(r: &NtTheme) -> Option<String> {
    native_theme_gpui::geometry::toolbar_button_rest(r).ok()?;
    let part = r.toolbar.button(WidgetState::NONE);
    let m = part.margin;
    let sides: Vec<String> = [
        (PartStated::MARGIN_TOP, "top", m.top),
        (PartStated::MARGIN_RIGHT, "right", m.right),
        (PartStated::MARGIN_BOTTOM, "bottom", m.bottom),
        (PartStated::MARGIN_LEFT, "left", m.left),
    ]
    .into_iter()
    .filter(|&(bit, _, _)| part.stated.contains(bit))
    .map(|(_, side, v)| format!("{side} {}px", px_text(v)))
    .collect();
    (!sides.is_empty()).then(|| {
        format!(
            "toolbar.button(NONE).margin: {}, which native_theme_gpui::geometry::toolbar_button_rest lays round the frame, so the button's box is its frame and that margin, as Qt counts a tool button's margin in its size (kde-more.md K149); gpui lays a margin outside the Button's own box, so a press there does not reach it",
            sides.join(", ")
        )
    })
}

/// What a 0.8.0 theme states of the box `demo::tool_box_of` gives a tool
/// button: `button.body(NONE)`'s padding sides (top, right, bottom, left)
/// and its corner radius, and for a toolbar Button its own corner radius,
/// `toolbar.button(NONE).corners`, which `native_theme_gpui::geometry::toolbar_button_rest`
/// sets after the box ([`rest_capsule`]), each `None` where unstated or in a
/// form gpui cannot draw.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ToolBox {
    pub sides: [Option<f32>; 4],
    pub radius: Option<f32>,
    pub capsule: Option<f32>,
}

impl ToolBox {
    /// The box `r` states, of a Button no toolbar refinement reaches.
    pub(crate) fn of(r: &NtTheme) -> Self {
        let body = r.button.body(WidgetState::NONE);
        Self {
            sides: padding_of(&body),
            radius: radius_of(&body),
            capsule: None,
        }
    }

    /// The box `r` states, of a toolbar Button.
    pub(crate) fn of_toolbar(r: &NtTheme) -> Self {
        Self {
            capsule: rest_capsule(Some(r)).1,
            ..Self::of(r)
        }
    }
}

/// [`tool_button_size`] of the box the theme states, `stated`, `None` where
/// no native theme is installed.
pub(crate) fn tool_box_size(
    info: WidgetInfo,
    size: ToolSize,
    icon_child: bool,
    stated: Option<ToolBox>,
    outline: Option<Edge>,
) -> WidgetInfo {
    let (height, across, at) = size.upstream();
    let labelled = if icon_child {
        "; with its icon a child rather than its icon it is laid out as a labelled Button, not a square icon Button"
    } else {
        ""
    };
    // The size note's tail, the same under either form.
    let upstream_size = |what: String| {
        format!(
            "{what} -- rems, so the platform's font{labelled} (button/button.rs, RenderOnce for Button)"
        )
    };
    let Some(ToolBox {
        sides: [top, right, bottom, left],
        radius,
        capsule,
    }) = stated
    else {
        return info.not_themeable(
            "size",
            upstream_size(format!("{height} with {across} at {at}")),
        );
    };
    let stated: Vec<String> = [
        ("top", top),
        ("right", right),
        ("bottom", bottom),
        ("left", left),
    ]
    .into_iter()
    .filter_map(|(side, v)| v.map(|v| format!("{side} {}px", px_text(v))))
    .collect();
    let vertical = top.is_some() || bottom.is_some();
    let radius = match (capsule, radius) {
        (Some(capsule), _) => format!(
            "toolbar.button(NONE).corners, {}px, which native_theme_gpui::geometry::toolbar_button_rest sets over the box's radius",
            px_text(capsule.max(0.))
        ),
        (None, Some(radius)) => {
            format!("button.body(NONE).corners, {}px", px_text(radius.max(0.)))
        }
        (None, None) => "the Theme's radius upstream rounds a Button by (button/button.rs, RenderOnce for Button), where button.body(NONE).corners states none gpui can draw".to_string(),
    };
    let sets = "which the showcase sets on the Button (demo::tool_box_of)";
    let text = match (stated.is_empty(), vertical) {
        (true, _) => {
            format!("{radius}, {sets}; the theme states no button.body(NONE).padding side")
        }
        (false, false) => format!(
            "{radius}, and button.body(NONE).padding: {}, {sets}",
            stated.join(", ")
        ),
        (false, true) => format!(
            "{radius}, and button.body(NONE).padding: {}, {sets}, with no fixed height: the content's, padded by the stated top and bottom (h_auto){}",
            stated.join(", "),
            if top.is_none() || bottom.is_none() {
                ", an unstated one none, as upstream pads a Button only across"
            } else {
                ""
            }
        ),
    };
    let text = match outline {
        Some(Edge {
            width: w,
            home,
            border,
        }) => {
            let grows: Vec<&str> = [
                ("top", top, vertical),
                ("right", right, true),
                ("bottom", bottom, vertical),
                ("left", left, true),
            ]
            .into_iter()
            .filter(|&(_, v, laid)| laid && w > 0. && v.is_none_or(|v| v < w))
            .map(|(side, _, _)| side)
            .collect();
            let width = format!("{home}, {}px", px_text(w));
            let tail = if grows.is_empty() {
                "so the outer box is unchanged".to_string()
            } else {
                format!("which makes the box larger on the {}", grows.join(", "))
            };
            if stated.is_empty() {
                format!("{text}; {border}, {width} wide, {tail}")
            } else {
                format!(
                    "{text}; each stated side less {width}, floored at 0, the width of {border}, {tail}"
                )
            }
        }
        None => text,
    };
    let info = info.config("radius and padding", text);
    let unstated_across = match (left.is_none(), right.is_none()) {
        (true, true) => Some(across.to_string()),
        (true, false) => Some(format!("{across} on the left")),
        (false, true) => Some(format!("{across} on the right")),
        (false, false) => None,
    };
    let upstream = match (vertical, unstated_across) {
        (true, None) => None,
        (true, Some(across)) => Some(across),
        (false, None) => Some(height.to_string()),
        (false, Some(across)) => Some(format!("{height} with {across}")),
    };
    match upstream {
        Some(what) => info.not_themeable(
            "size",
            upstream_size(format!(
                "{what} at {at}, upstream's for what button.body(NONE).padding leaves unstated"
            )),
        ),
        None => info,
    }
}

/// A `ButtonGroup` of Default Buttons, which report through the group.
pub fn button_group(t: &Theme) -> WidgetInfo {
    colours(WidgetInfo::new("ButtonGroup"), t, ButtonKind::Default, None)
        .config("border-radius", format!("radius: {}px", t.radius.as_f32()))
        .not_themeable("gap", "no gap to set: a ButtonGroup joins its buttons by turning edges off rather than by spacing them (button/button_group.rs, ButtonGroup)")
        .instance("variant", "no variant given, so Default: its edge is input, not border")
        .instance("buttons", "Left, Center and Right. ButtonGroup::child takes a Button, not an element a target could wrap, so they report through the group (button/button_group.rs, ButtonGroup::child)")
}

/// A `DropdownButton` whose Button is of `kind`.
pub fn dropdown_button(t: &Theme, kind: ButtonKind) -> WidgetInfo {
    let info = at_rest(t, kind).into_iter().fold(
        WidgetInfo::new("DropdownButton").variant(kind.name()),
        WidgetInfo::color,
    );
    info.colors(edge(t, kind, None))
        .color(claim(
            "menu bg",
            "popover",
            t.popover,
            "gpui-component/styled.rs:324",
        ))
        .instance("menu", "gpui-component's PopupMenu (button/dropdown_button.rs, DropdownButton::dropdown_menu); native_theme_gpui::widgets::Button::menu opens the theme-drawn one under a whole button")
        .not_themeable("dropdown arrow", "a Caret, not an icon the caller passes: the right half is a Button::dropdown_caret and the glyph comes from select.rs, Caret. The shape is fixed, but its colour is not -- upstream paints it with the button variant's own text colour at 75% (button/button.rs, Button::render dropdown_caret), so it follows the platform through the same token the label does")
        .not_themeable("own icons", super::own_icons("the dropdown arrow's ChevronDown (select.rs, Caret)"))
        .instance("halves", "both take the variant of the Button the showcase gives it: DropdownButton passes it on to the caret half (button/dropdown_button.rs, DropdownButton::effective_variant)")
}

/// The notes every Toggle and ToggleGroup the showcase builds shares: all
/// are at the default Size, and each Toggle draws upstream's keyboard focus
/// look and is named by its label, or an icon-only one by its tooltip.
pub(super) fn toggle_notes(info: WidgetInfo, t: &Theme) -> WidgetInfo {
    info.config("border-radius", format!("radius: {}px", t.radius.as_f32()))
        .not_themeable("size", "min_w_8 / h_8 at the default Size, upstream's own: the model states no flat-button frame (button/toggle.rs, Toggle::render)")
        .not_themeable("focus look", "the keyboard focus look, drawn after the caller's style with no switch to turn it off (gpui-component/button/toggle.rs, Toggle): while Theme::focus_ring is on, the 3px band in ring at alpha 0.5 round it; otherwise a 1px line at its edge, or an outlined toggle's border, in ring (gpui-component/styled.rs, focus_style). It is drawn only while the last input was the keyboard, so after a key press and until the next pointer move or press (gpui-component/styled.rs, is_focus_visible)")
        .not_themeable("accessible name", "a Toggle's label, or the tooltip of an icon-only one (gpui-component/button/toggle.rs, Toggle)")
}

/// `info` of a Toggle or ToggleGroup whose Toggles take `geometry::toggle`
/// under the installed 0.8.0 theme, with the line saying what it sets.
pub fn styled_toggle(info: WidgetInfo) -> WidgetInfo {
    info.config("text", "button.label(NONE)'s size and weight through geometry::toggle, which lands after the text_sm a Medium Toggle sets on itself (button/toggle.rs, Toggle::render)")
}

/// The hovered colours of an unchecked Toggle, of either variant.
pub(super) fn toggle_hover(info: WidgetInfo, t: &Theme) -> WidgetInfo {
    info.color(claim(
        "hover bg",
        "accent",
        t.accent,
        "gpui-component/button/toggle.rs:252",
    ))
    .color(claim(
        "hover text",
        "accent_foreground",
        t.accent_foreground,
        "gpui-component/button/toggle.rs:253",
    ))
    .not_themeable("hover", "accent, the menu highlight: an unchecked Toggle sets its hover style itself, over the caller's refinement (gpui-component/button/toggle.rs, Toggle)")
}

/// The fill and the text gpui-component gives a checked Toggle, of either
/// variant, which is not hoverable (button/toggle.rs:191).
fn own_checked(t: &Theme) -> [ColorClaim; 2] {
    [
        claim(
            "checked bg",
            "accent",
            t.accent,
            "gpui-component/button/toggle.rs:193",
        ),
        claim(
            "checked text",
            "accent_foreground",
            t.accent_foreground,
            "gpui-component/button/toggle.rs:194",
        ),
    ]
}

/// The colours of a checked Toggle under `native`: those
/// `native_theme_gpui::geometry::toggle_checked` sets where it applies, the
/// theme's checked push button's, else gpui-component's own.
fn toggle_checked(info: WidgetInfo, t: &Theme, native: Option<&NtTheme>) -> WidgetInfo {
    let [own_fill, own_text] = own_checked(t);
    let applied = native.filter(|r| native_theme_gpui::geometry::toggle_checked(r, false).is_ok());
    let Some(r) = applied else {
        return info.color(own_fill).color(own_text);
    };
    let text = stated_claim(
        "checked text",
        "button.label(CHECKED).color",
        state_text_color_of(&r.button.label(WidgetState::CHECKED)),
        "showcase",
    );
    info.colors(
        stated_claim(
            "checked bg",
            "button.body(CHECKED).fill",
            state_fill_of(
                &r.button.body(WidgetState::CHECKED),
                "button.body(CHECKED).fill",
            ),
            "showcase",
        )
        .or_own(own_fill),
    )
    .color(text.unwrap_or(own_text))
    .config("checked look", "the theme's checked push button's fill and label through geometry::toggle_checked, each where the theme states it for the checked state, else gpui-component's own accent and accent_foreground: a Toggle lays the caller's refinement over its checked style (gpui-component/button/toggle.rs, Toggle)")
}

/// The colours of the checked Toggle of a segmented, outlined group under
/// `native`: those `native_theme_gpui::geometry::toggle_segment_checked` sets
/// where it applies, the theme's selected segment's, else gpui-component's
/// own; and the edge in the segment's line where that is drawn.
fn segment_checked(info: WidgetInfo, t: &Theme, native: Option<&NtTheme>) -> WidgetInfo {
    let [own_fill, own_text] = own_checked(t);
    let applied = native.filter(|r| {
        native_theme_gpui::geometry::toggle_segment_checked(r, WidgetState::NONE.into()).is_ok()
    });
    let Some(r) = applied else {
        return info.color(own_fill).color(own_text);
    };
    // A track with a line of its own leaves the segments none.
    let outlined = stroke_width_of(&r.segmented_control.track(WidgetState::NONE))
        .is_some_and(|width| width > 0.0);
    let line =
        stroke_width_of(&r.segmented_control.segment(WidgetState::SELECTED)).filter(|_| !outlined);
    let text = stated_claim(
        "checked text",
        "segmented_control.label(SELECTED).color",
        state_text_color_of(&r.segmented_control.label(WidgetState::SELECTED)),
        "showcase",
    );
    info.colors(
        stated_claim(
            "checked bg",
            "segmented_control.segment(SELECTED).fill",
            state_fill_of(
                &r.segmented_control.segment(WidgetState::SELECTED),
                "segmented_control.segment(SELECTED).fill",
            ),
            "showcase",
        )
        .or_own(own_fill),
    )
    .color(text.unwrap_or(own_text))
    .colors(edge_claim(
        "checked edge",
        "segmented_control.segment(SELECTED).stroke.color",
        state_stroke_color_of(&r.segmented_control.segment(WidgetState::SELECTED)),
        line,
        "showcase",
    ))
    .config("checked look", "the theme's selected segment's fill and label through geometry::toggle_segment_checked, each where the theme states it, else gpui-component's own accent and accent_foreground, and that segment's line where the theme draws one round it and none round the whole control, else the group's own edge: a Toggle lays the caller's refinement over its checked style (gpui-component/button/toggle.rs, Toggle)")
}

/// The unchecked fill of a Ghost Toggle.
fn ghost_toggle_fill(info: WidgetInfo) -> WidgetInfo {
    info.not_themeable("unchecked fill", "none: ToggleVariant defaults to Ghost (button/toggle.rs, ToggleVariant), which paints no background and no border; only .outline() fills")
}

/// A `Toggle`, `checked` or not, showing its icon where `drawn`, with the
/// icon's name, `name`, as its tooltip, and the name as its label where the
/// chosen icon theme has none; `icon` says which. Where the Toggle takes
/// `geometry::toggle`, the caller adds [`styled_toggle`]'s line; a checked
/// one takes `geometry::toggle_checked` of `native` ([`toggle_checked`]).
pub fn toggle(
    t: &Theme,
    drawn: bool,
    icon: String,
    name: &'static str,
    checked: bool,
    native: Option<&NtTheme>,
) -> WidgetInfo {
    let info = WidgetInfo::new("Toggle").variant(match (drawn, checked) {
        (true, true) => "Ghost, checked",
        (true, false) => "Ghost",
        (false, true) => "Ghost, labelled, checked",
        (false, false) => "Ghost, labelled",
    });
    let info = if checked {
        toggle_checked(info, t, native)
    } else {
        ghost_toggle_fill(toggle_hover(info, t))
    };
    toggle_notes(info, t)
        .instance("icon", icon)
        .instance(
            "name",
            if drawn {
                format!("{name}, its tooltip, the icon's name")
            } else {
                format!("{name}, its label, the icon's name")
            },
        )
        .instance(
            "click",
            "checks or unchecks it; the showcase keeps the state",
        )
}

/// A `ToggleGroup` of unchecked Toggles, which report through the group.
/// Where its Toggles take `geometry::toggle`, the caller adds
/// [`styled_toggle`]'s line.
pub fn toggle_group(t: &Theme) -> WidgetInfo {
    toggle_notes(ghost_toggle_fill(toggle_hover(WidgetInfo::new("ToggleGroup").variant("Ghost"), t)), t)
        .not_themeable("gap", "gap_2 between the toggles -- a rem, so the platform's font; only a segmented group drops it (button/toggle.rs, ToggleGroup::segmented)")
        .instance("toggles", "Left, Center and Right, none checked. ToggleGroup::child takes a Toggle, not an element a target could wrap, so they report through the group (button/toggle.rs, ToggleGroup::child)")
}

/// A segmented, single-choice `ToggleGroup` of outlined Toggles reading
/// `labels`, the one at `checked` checked and the last disabled, which report
/// through the group. Where its Toggles take `geometry::toggle`, the caller
/// adds [`styled_toggle`]'s line; the checked one takes
/// `geometry::toggle_segment_checked` of `native` ([`segment_checked`]).
pub fn segmented_toggle_group(
    t: &Theme,
    labels: &[&'static str],
    checked: Option<usize>,
    native: Option<&NtTheme>,
) -> WidgetInfo {
    let info = WidgetInfo::new("ToggleGroup")
        .variant("Outline, segmented, single")
        .color(claim(
            "edge",
            "border",
            t.border,
            "gpui-component/button/toggle.rs:241",
        ))
        .color(claim(
            "unchecked bg",
            "background",
            t.background,
            "gpui-component/button/toggle.rs:242",
        ));
    let checked = checked.and_then(|ix| labels.get(ix));
    let chosen = checked.map_or("none checked".to_string(), |label| {
        format!("{label} checked")
    });
    let last = labels.last().copied().unwrap_or_default();
    let info = toggle_hover(info, t);
    let info = if checked.is_some() {
        segment_checked(info, t, native)
    } else {
        info
    };
    toggle_notes(info, t)
        .not_themeable("gap", "none: a segmented group joins its toggles, each but the first without a left edge, the outer corners alone round (button/toggle.rs, ToggleGroup::segmented)")
        .not_themeable("focus look above", "the focused toggle's look is painted over its neighbours, which would cover it otherwise (gpui-component/button/toggle.rs, ToggleGroup; gpui-component/styled.rs, FocusRingLayer)")
        .not_themeable("disabled look", "an unchecked toggle's own look at half strength, label and edge (gpui-component/button/toggle.rs, Toggle; gpui-component/styled.rs, DISABLED_OPACITY); a checked one would take the theme's disabled selected segment through geometry::toggle_segment_checked")
        .instance("toggles", format!("{}, {chosen}, {last} disabled. ToggleGroup::child takes a Toggle, not an element a target could wrap, so they report through the group (button/toggle.rs, ToggleGroup::child)", labels.join(", ")))
        .instance("click", "checks it and clears the others; on the checked one, clears it; the showcase keeps the state")
        .instance("keys", "one Tab stop, the checked toggle, the first enabled one where none is; Left, Right, Home and End move the focus, Enter and Space click (gpui-base/toggle_group.rs, ToggleGroup)")
}

/// A `Clipboard` copying `value`, reading `label` beside its icon where one
/// is given.
pub fn clipboard(t: &Theme, value: &'static str, label: Option<&'static str>) -> WidgetInfo {
    let info = WidgetInfo::new("Clipboard");
    let info = match label {
        Some(label) => info
            .variant("labelled")
            .colors(ghost_colours(t, GhostContent::TextAndIcon))
            .instance("label", format!("{label}: text in the ghost Button's colours, as its icon, the Clipboard handing the label to the ghost Button it builds (gpui-component/clipboard.rs:54, label; Clipboard::render)")),
        None => info.colors(ghost_colours(t, GhostContent::Icon)),
    };
    info
        .config("border-radius", format!("radius: {}px", t.radius.as_f32()))
        .not_themeable("surface", "a Clipboard is a ghost Button and reads no theme field of its own (clipboard.rs, Clipboard::render): transparent until hovered, when it takes accent (at half alpha in dark mode) -- the menu highlight, not the button family. Its icon takes the Ghost variant's secondary_foreground")
        .not_themeable("copy icon", "Copy and Check, built inline with no setter to replace them (clipboard.rs, Clipboard)")
        .not_themeable("own icons", super::own_icons("Copy, and Check once it has copied (clipboard.rs, Clipboard)"))
        .instance("value", value)
}

/// The Buttons page's component `Toolbar` (GPUI Kit 0.7 spec §8.2): gpui-component's own
/// at its default Small Size, refined by `native_theme_gpui::geometry::toolbar`, whose
/// line `demo::component_toolbar` records; `item_gap` is the
/// `toolbar.item_gap` the theme states, and `native` the installed 0.8.0
/// theme the builder refined it from, where it applies; `tools` the theme
/// `chrome::tools_area` draws the window's tools area from, the one resolved
/// for an inactive window while the window is not the active one. Its
/// Buttons report themselves (`toolbar_item`).
pub fn toolbar(
    item_gap: Option<f32>,
    native: Option<&NtTheme>,
    tools: Option<&NtTheme>,
) -> WidgetInfo {
    let group_gap = match item_gap {
        Some(g) => format!("{}px, toolbar.item_gap", px_text(g)),
        None => "gap_1, the Toolbar's own Small gap, which the showcase gives each group: the theme states no toolbar.item_gap, and a ToolbarGroup spaces nothing itself (gpui-base/toolbar.rs, RenderOnce for ToolbarGroup)".to_string(),
    };
    let info = WidgetInfo::new("Toolbar")
        .variant("Small, two ToolbarGroups")
        .not_themeable(
            "size",
            "min_h_8, p_1, gap_1 and text_sm at its default Small Size (gpui-component/toolbar.rs, RenderOnce for Toolbar), set before the caller's style, so native_theme_gpui::geometry::toolbar sets the height to the content's and the minimum to toolbar.bar(NONE).min_size[1] where stated, else to auto, and replaces each other one the theme states: the gap by toolbar.item_gap; the padding by toolbar.bar(NONE)'s stated sides; the text by toolbar.button_label(NONE)'s size and weight",
        )
        .not_themeable(
            "items",
            "added with content(), not child(): child() would make a Button a compact ghost and wrap it in an input_h box, 1.5 rem at Small (toolbar.rs, ToolbarItem; button/button.rs, Button::prepare_for_toolbar; sizing.rs, input_h)",
        );
    let info = if cfg!(feature = "widgets") {
        info.config(
            "item place",
            "each Button a native_theme_gpui::widgets::ToolbarItem in a group stretched to the row (self_stretch): the Button keeps its height, its top the row's top and half the spare room rounded down to a whole logical pixel, the odd pixel below at every scale, as Qt places a tool button in a QToolBar (kde-more.md K266; native-theme-gpui/widgets/toolbar_item.rs, ToolbarItem), where the Toolbar alone centres its items on the half pixel (gpui-component/toolbar.rs, RenderOnce for Toolbar, items_center)",
        )
    } else {
        info.not_themeable(
            "item place",
            "centred in the row, half the spare room above and half below, so an odd spare pixel is split on the half pixel (gpui-component/toolbar.rs, RenderOnce for Toolbar, items_center): this build has no native_theme_gpui::widgets::ToolbarItem, which places a tool button as Qt does (kde-more.md K266)",
        )
    };
    let none = native.is_some_and(|r| {
        let bar = r.toolbar.bar(WidgetState::NONE);
        bar.fill == native_theme::Paint::None && bar.stated.contains(native_theme::PartStated::FILL)
    });
    let info = match native {
        Some(_)
            if none
                && tools.is_some_and(|r| {
                    r.window.tools_area_placement.is_some()
                        && !super::chrome::tools_area_fill_stated(r)
                }) =>
        {
            info.config(
                "fill",
                "none of its own: the theme states toolbar.bar(NONE).fill as none, which native_theme_gpui::geometry::toolbar draws as no fill, and the window's tools area under the bar is not drawn: the theme states no window.tools_area(normal).fill, and nothing stands in; the window's fill shows (datums decision §16.4)",
            )
        }
        Some(_) if none => info.config(
            "fill",
            "none of its own: the theme states toolbar.bar(NONE).fill as none, which native_theme_gpui::geometry::toolbar draws as no fill, so what lies under the bar shows: the window's tools area at the window's top (chrome::tools_area), the window's fill elsewhere (datums decision §16.4, kde-more.md K950, K971)",
        ),
        Some(_) => info.config(
            "fill",
            "toolbar.bar(NONE).fill, through native_theme_gpui::geometry::toolbar: upstream's Toolbar is transparent and leaves its surface to the caller (gpui-component/toolbar.rs, Toolbar)",
        ),
        None => info.not_themeable(
            "fill",
            "none of its own: upstream's Toolbar is transparent and leaves its surface to the caller (gpui-component/toolbar.rs, Toolbar)",
        ),
    };
    let edge = native.map(|r| {
        r.toolbar
            .bar(WidgetState::NONE)
            .stated
            .contains(PartStated::STROKE)
    });
    let info = match (native, edge) {
        (Some(_), Some(true)) => info.config(
            "edge",
            "the bar's edges, toolbar.bar(NONE).stroke on each side it states and none on the others, inside the bar, through native_theme_gpui::geometry::toolbar: upstream's Toolbar draws no edge of its own (gpui-component/toolbar.rs, RenderOnce for Toolbar)",
        ),
        (Some(_), _) => info.config(
            "edge",
            "none: the theme states no toolbar.bar(NONE).stroke, so native_theme_gpui::geometry::toolbar draws no edge, and upstream's Toolbar draws none of its own (gpui-component/toolbar.rs, RenderOnce for Toolbar)",
        ),
        (None, _) => info.not_themeable(
            "edge",
            "none of its own (gpui-component/toolbar.rs, RenderOnce for Toolbar)",
        ),
    };
    info.instance("group gap", group_gap)
        .instance(
            "groups",
            "Edit (Undo2, Redo2, Copy) and View (Search, Maximize, Settings), each a ToolbarGroup with its accessible label, a vertical Separator between them; each Button reports itself",
        )
}

/// One of the Basic page's icon buttons (`demo::icon_button`), showing its
/// icon where `drawn`, else its name: the toolbar button the window's
/// toolbar buttons are, given the 0.8.0 theme `native`'s `button.body(NONE)`
/// radius and stated padding sides by the showcase (`demo::tool_box_of`)
/// where one is installed, as [`tool_button_size`] says -- not
/// `geometry::button`, so it has no edge at rest; where `native` states the
/// toolbar's outline, `native_theme_gpui::geometry::toolbar_button_rest` gives it a
/// transparent one, coloured under the pointer and while pressed. `checked`
/// is `Some(on)` for the edit-mode switch (`Showcase::basic_edit`), `None`
/// for a button that switches nothing; while on, the Button is selected and
/// refined by `native_theme_gpui::geometry::toolbar_button_checked`, and claims only what
/// that paints ([`toolbar_checked`]). `from` is what its variant is built
/// from (`support::toolbar_variant`).
pub fn icon_button(
    t: &Theme,
    drawn: bool,
    checked: Option<bool>,
    native: Option<&NtTheme>,
    from: ToolVariant,
) -> WidgetInfo {
    let info = WidgetInfo::new("Button").variant(match (checked, drawn) {
        (None | Some(false), true) => "Toolbar, icon",
        (None | Some(false), false) => "Toolbar, labelled",
        (Some(true), true) => "Toolbar, icon, checked",
        (Some(true), false) => "Toolbar, labelled, checked",
    });
    let switch = "an edit-mode switch, on at start; a click switches it (Showcase::basic_edit)";
    let info = match checked {
        Some(true) => from.line(toolbar_checked(info, t, native, from).instance("state", switch)),
        Some(false) => native_toolbar(info.instance("state", switch), t, native, from),
        None => native_toolbar(info, t, native, from),
    };
    let outlined = rest_border(native).is_some();
    let pen = native
        .filter(|r| native_theme_gpui::geometry::toolbar_button_checked(r).is_ok())
        .is_some_and(|r| state_stroke_color_of(&r.toolbar.button(WidgetState::CHECKED)).is_some());
    let info = match (outlined, checked) {
        (true, Some(true)) if pen => info.config(
            "edge",
            "the checked pen, toolbar.button(CHECKED).stroke.color, which native_theme_gpui::geometry::toolbar_button_checked sets on native_theme_gpui::geometry::toolbar_button_rest's border, button.body(NONE).stroke.width wide, and which stays under the pointer and while pressed (the hover outline while checked)",
        ),
        _ => info.not_themeable(
            "edge",
            match (outlined, checked) {
                (true, Some(true)) => "none: native_theme_gpui::geometry::toolbar_button_rest's border is transparent, button.body(NONE).stroke.width wide, and stays so while checked (the hover outline while checked)",
                (true, _) => "none at rest: native_theme_gpui::geometry::toolbar_button_rest's border is transparent, button.body(NONE).stroke.width wide, and takes the variant's colour under the pointer and while pressed (the border, hovered or pressed)",
                (false, _) => "none: upstream gives a border width only to a Default or an outlined Button, and a Ghost is a custom variant (button/button.rs, RenderOnce for Button); the showcase sets none",
            },
        ),
    };
    let info = match native {
        Some(_) => info,
        None => info.config("border-radius", format!("radius: {}px", t.radius.as_f32())),
    };
    toolbar_button_size(info, ToolSize::Medium, drawn, native)
}

/// One of the component `Toolbar`'s flat Buttons, showing `icon` of the
/// icon theme named `set`, coloured as [`native_toolbar`] says and sized as
/// [`tool_button_size`] says under the 0.8.0 theme `native`, its variant
/// built from `from`; it runs nothing. Its icon-size line is recorded where
/// `demo::toolbar_item` applies the builder.
pub fn toolbar_item(
    t: &Theme,
    icon: &ChromeIcon,
    set: &str,
    native: Option<&NtTheme>,
    from: ToolVariant,
) -> WidgetInfo {
    let drawn = !matches!(icon, ChromeIcon::Missing(_) | ChromeIcon::Unlisted(_));
    let info = WidgetInfo::new("Button").variant(if drawn {
        "Toolbar, icon"
    } else {
        "Toolbar, labelled"
    });
    let info =
        native_toolbar(info, t, native, from).not_themeable("fill", toolbar_fill(native, from));
    let info = if drawn {
        info.not_themeable("icon", super::chrome::child_icon_line(icon))
    } else {
        info
    };
    toolbar_button_size(info, ToolSize::Medium, drawn, native)
        .instance(
            "icon",
            chrome_icon_note(icon, set, "the button shows its name as its label instead"),
        )
        .instance(
            "action",
            "none: the section shows the Toolbar, so its Buttons run nothing",
        )
}

/// What a theme-drawn `widgets::Button` is drawn as.
#[cfg(feature = "widgets")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct NativeButton {
    /// Its query: its variant, and CHECKED, DEFAULT and DISABLED as set.
    pub query: ButtonQuery,
    /// A toolbar's button (`Button::toolbar`).
    pub toolbar: bool,
    /// Whether it shows an icon tinted in its icon colour, or its spinner;
    /// an icon drawn as an image, in its own colours, is not one.
    pub icon: bool,
    /// Whether it is loading (`Button::loading`).
    pub loading: bool,
}

/// The states a showcase button's query sets, as a home names them.
#[cfg(feature = "widgets")]
fn query_state_text(state: WidgetState) -> String {
    let named: Vec<&str> = [
        (WidgetState::CHECKED, "CHECKED"),
        (WidgetState::DEFAULT, "DEFAULT"),
        (WidgetState::DISABLED, "DISABLED"),
    ]
    .into_iter()
    .filter(|(bit, _)| state.contains(*bit))
    .map(|(_, name)| name)
    .collect();
    if named.is_empty() {
        "NONE".to_owned()
    } else {
        named.join("|")
    }
}

/// The `drawn by` line of a theme-drawn `widgets::Button`.
#[cfg(feature = "widgets")]
const NATIVE_BUTTON_DRAWN_BY: &str = "native_theme_gpui::widgets::Button on gpui-base's Button, which brings the activation, the focus and the role and draws nothing: a click, Enter and Space press it, a disabled or loading one is inert; its body, label and icon at rest, under the pointer and pressed as the theme states them at its query, and while a focus by key lasts with FOCUS_VISIBLE added where its ring shows (native-theme-gpui/widgets/button.rs, Button)";

/// The page tabs' menu, in the row's info.
#[cfg(feature = "widgets")]
pub(crate) const PAGES_MENU: &str = "after the tabs, a flat native_theme_gpui::widgets::Button of the chosen set's ChevronDown, gpui-component's own where the set has none, its body and icon button.body(<state>; variant=Flat) and button.icon(<state>; variant=Flat), down while the widgets::Menu it opens under itself at a press is open: every page, the shown one checked, whose rows show their pages too (native-theme-gpui/widgets/button.rs, Button::menu). The Button shows whether or not the tabs overflow";

/// The colour of a flat `widgets::Button`'s icon at rest where `r` states
/// one of its own; its label's elsewhere.
#[cfg(feature = "widgets")]
pub(crate) fn flat_icon_colour(r: &NtTheme) -> Option<String> {
    native_theme_gpui::geometry::ghost_button_icon_color(r, WidgetState::NONE).map(|colour| {
        format!(
            "button.icon(NONE; variant=Flat).color {}, under the pointer and pressed the icon's at that state (native-theme-gpui/widgets/button.rs, ButtonLook::of)",
            super::as_rgba(colour)
        )
    })
}

/// How a theme-drawn `widgets::Button` at `query` (a toolbar's, `toolbar`)
/// is sized under `r`: its resting body's padding and least size where
/// stated, the resting framed button's line added to a stated side;
/// gpui-component's medium height, `h_8`, where it states no
/// top or bottom side and no least height, and a labelled button's unstated
/// side `px_2p5` (native-theme-gpui/widgets/button.rs, Button::built).
#[cfg(feature = "widgets")]
fn native_button_size(r: &NtTheme, query: ButtonQuery, toolbar: bool) -> String {
    let resting = query
        .state(query.state & (WidgetState::CHECKED | WidgetState::DEFAULT | WidgetState::DISABLED));
    let (rest, framed, home) = if toolbar {
        (
            r.toolbar.button(resting.state),
            r.toolbar.button(WidgetState::NONE),
            "toolbar.button",
        )
    } else {
        (
            r.button.body(resting),
            r.button.body(ButtonQuery::default()),
            "button.body",
        )
    };
    let at = query_state_text(resting.state);
    // A toolbar's button takes a side `toolbar.button` states none of, and
    // its corners, from the push button.
    let push = r.button.body(WidgetState::NONE);
    let mut sides = padding_of(&rest);
    let mut named = Vec::new();
    for ((side, second), name) in sides
        .iter_mut()
        .zip(padding_of(&push))
        .zip(["top", "right", "bottom", "left"])
    {
        let second = second.filter(|_| toolbar && side.is_none());
        *side = side.or(second);
        named.push(match (*side, second) {
            (Some(v), Some(_)) => format!("{name} {}px of button.body(NONE)'s", px_text(v)),
            (Some(v), None) => format!("{name} {}px", px_text(v)),
            (None, _) => format!("{name} unstated"),
        });
    }
    let [top, right, bottom, left] = sides;
    let mut padding = named.join(", ");
    // Named only where it gives a side: most themes state a toolbar's
    // button none.
    if !toolbar || padding_of(&rest).iter().any(Option::is_some) {
        padding = format!("{padding}, {home}({at}).padding");
    }
    let corners = if toolbar
        && !rest.stated.contains(PartStated::CORNERS)
        && push.stated.contains(PartStated::CORNERS)
    {
        "; rounded by button.body(NONE).corners, the theme stating none of a toolbar's button"
    } else {
        ""
    };
    let line = match stroke_width_of(&framed) {
        Some(width) if width > 0.0 => format!(
            "the resting framed button's line, {home}(NONE).stroke, {}px, added to each stated side",
            px_text(width)
        ),
        _ => format!("no line added: {home}(NONE) draws none"),
    };
    let line = match &r.toolbar.text_button_stroke {
        Some(_) if toolbar && !framed.stated.contains(PartStated::STROKE) => format!(
            "{line}; with a text shown the line is toolbar.text_button_stroke in every state toolbar.button states none for, added likewise"
        ),
        _ => line,
    };
    let height = match rest.min_size[1] {
        Some(h) => format!("at least {}px, {home}({at}).min_size[1]", px_text(h)),
        None if top.is_some() || bottom.is_some() => {
            "its content and its padding: the theme states a top or bottom side".to_owned()
        }
        None => format!(
            "2rem, gpui-component's medium button's h_8: the theme states no {home}({at}).min_size[1] and no top or bottom padding"
        ),
    };
    let across = if left.is_some() && right.is_some() {
        String::new()
    } else {
        "; a labelled button's unstated side 0.625rem, gpui-component's px_2p5, an icon-only one's none".to_owned()
    };
    // A toolbar's button takes its least width with an icon alone too.
    let width = match rest.min_size[0].filter(|_| toolbar) {
        Some(w) => format!(
            "; width at least {}px, {home}({at}).min_size[0], with an icon alone too",
            px_text(w)
        ),
        None => String::new(),
    };
    let image = match r.toolbar.image_button_width.filter(|_| toolbar) {
        Some(w) => format!(
            "; with an icon alone at least {}px wide, toolbar.image_button_width, the icon in its middle with no padding beside it counted",
            px_text(w)
        ),
        None => String::new(),
    };
    format!(
        "padding {padding}; {line}; height {height}{width}{image}{across}{corners} (native-theme-gpui/widgets/button.rs, Button::built)"
    )
}

/// What gives the fill a `widgets::Button` is drawn in.
#[cfg(feature = "widgets")]
#[derive(Clone, Copy, PartialEq)]
enum ButtonFill {
    /// The theme, at the button's state.
    Stated,
    /// gpui-component's own selected Ghost Button, for a flat button that is
    /// on where the theme states no fill for `CHECKED`.
    SecondaryActive,
    /// Its own selected default Button, for a push button that is on.
    ButtonActive,
    /// Its own Button of the variant, for one the theme has no rule for, or
    /// under the pointer and pressed, for a primary button and a toolbar's
    /// no rule fills there ([`component_claims`]).
    Component,
}

/// Whether a `widgets::Button` of `query` that shows gpui-component's
/// colours shows its Button's of that variant.
#[cfg(feature = "widgets")]
fn component_variant(query: ButtonQuery, toolbar: bool) -> bool {
    use native_theme::ButtonVariant;
    !toolbar
        && matches!(
            query.variant.variant,
            ButtonVariant::Destructive | ButtonVariant::Outlined | ButtonVariant::Link
        )
}

/// Which of `look`'s colours, at rest, under the pointer and pressed, a
/// `widgets::Button` takes from gpui-component; one the theme gives, or the
/// button does not show, is false.
#[cfg(feature = "widgets")]
struct ComponentDrawn {
    fills: [bool; 3],
    lines: [bool; 3],
    labels: [bool; 3],
}

/// The claims of the colours of `look`, a `widgets::Button`'s of `query` (a
/// toolbar's, `toolbar`), that are gpui-component's, `own`. A button that is
/// on is drawn as gpui-component's pressed one, `held`.
#[cfg(feature = "widgets")]
fn component_claims(
    info: WidgetInfo,
    dark: bool,
    query: ButtonQuery,
    toolbar: bool,
    look: &ButtonLook,
    own: ComponentDrawn,
) -> WidgetInfo {
    use native_theme::ButtonVariant;
    let held = query.state.contains(WidgetState::CHECKED);
    let [rest, hovered, pressed] = own.fills;
    let [line, hovered_line, pressed_line] = own.lines;
    let [text, hovered_text, pressed_text] = own.labels;
    match (toolbar, query.variant.variant) {
        (true, _) => info
            .colors(stated_claim(
                "hovered fill",
                "accent",
                drawn_fill(&look.body.hovered).filter(|_| hovered),
                "native-theme-gpui/widgets/button/variant.rs:208",
            ))
            .colors(stated_claim(
                "pressed fill",
                "button_active",
                drawn_fill(&look.body.pressed).filter(|_| pressed),
                "native-theme-gpui/widgets/button/variant.rs:206",
            ))
            .colors(stated_claim(
                "hovered text",
                "accent_foreground",
                hovered_text.then_some(look.label.hovered),
                "native-theme-gpui/widgets/button/variant.rs:174",
            )),
        (false, ButtonVariant::Primary) => info
            .colors(stated_claim(
                "hovered fill",
                "button_primary_hover",
                drawn_fill(&look.body.hovered).filter(|_| hovered),
                "native-theme-gpui/widgets/button/variant.rs:210",
            ))
            .colors(stated_claim(
                "pressed fill",
                "button_primary_active",
                drawn_fill(&look.body.pressed).filter(|_| pressed),
                "native-theme-gpui/widgets/button/variant.rs:209",
            )),
        (false, ButtonVariant::Destructive) => info
            .colors(stated_claim(
                "fill",
                "button_danger",
                drawn_fill(&look.body.rest).filter(|_| rest && !held),
                "native-theme-gpui/widgets/button/variant.rs:53",
            ))
            .colors(stated_claim(
                "fill",
                "button_danger_active",
                drawn_fill(&look.body.rest).filter(|_| rest && held),
                "native-theme-gpui/widgets/button/variant.rs:55",
            ))
            .colors(stated_claim(
                "hovered fill",
                "button_danger_hover",
                drawn_fill(&look.body.hovered).filter(|_| hovered && !held),
                "native-theme-gpui/widgets/button/variant.rs:54",
            ))
            .colors(stated_claim(
                "hovered fill",
                "button_danger_active",
                drawn_fill(&look.body.hovered).filter(|_| hovered && held),
                "native-theme-gpui/widgets/button/variant.rs:55",
            ))
            .colors(stated_claim(
                "pressed fill",
                "button_danger_active",
                drawn_fill(&look.body.pressed).filter(|_| pressed),
                "native-theme-gpui/widgets/button/variant.rs:55",
            ))
            .colors(stated_claim(
                "text",
                "button_danger_foreground",
                text.then_some(look.label.rest),
                "native-theme-gpui/widgets/button/variant.rs:58",
            ))
            .colors(stated_claim(
                "hovered text",
                "button_danger_foreground",
                hovered_text.then_some(look.label.hovered),
                "native-theme-gpui/widgets/button/variant.rs:58",
            ))
            .colors(stated_claim(
                "pressed text",
                "button_danger_foreground",
                pressed_text.then_some(look.label.pressed),
                "native-theme-gpui/widgets/button/variant.rs:58",
            )),
        (false, ButtonVariant::Link) => info
            .colors(stated_claim(
                "text",
                "link",
                (text && !held).then_some(look.label.rest),
                "native-theme-gpui/widgets/button/variant.rs:64",
            ))
            .colors(stated_claim(
                "text",
                "link_active",
                (text && held).then_some(look.label.rest),
                "native-theme-gpui/widgets/button/variant.rs:64",
            ))
            .colors(stated_claim(
                "hovered text",
                "link_hover",
                (hovered_text && !held).then_some(look.label.hovered),
                "native-theme-gpui/widgets/button/variant.rs:64",
            ))
            .colors(stated_claim(
                "hovered text",
                "link_active",
                (hovered_text && held).then_some(look.label.hovered),
                "native-theme-gpui/widgets/button/variant.rs:64",
            ))
            .colors(stated_claim(
                "pressed text",
                "link_active",
                pressed_text.then_some(look.label.pressed),
                "native-theme-gpui/widgets/button/variant.rs:64",
            )),
        // At rest the window's `background` in a light theme, else `input`
        // at 0.3, and under the pointer and pressed at 0.5 and 0.7.
        (false, _) => info
            .colors(stated_claim(
                "fill",
                "background",
                drawn_fill(&look.body.rest).filter(|_| rest && !(dark || held)),
                "native-theme-gpui/widgets/button/variant.rs:74",
            ))
            .colors(stated_claim(
                "fill",
                "input",
                drawn_fill(&look.body.rest).filter(|_| rest && (dark || held)),
                "native-theme-gpui/widgets/button/variant.rs:49",
            ))
            .colors(stated_claim(
                "hovered fill",
                "input",
                drawn_fill(&look.body.hovered).filter(|_| hovered),
                "native-theme-gpui/widgets/button/variant.rs:49",
            ))
            .colors(stated_claim(
                "pressed fill",
                "input",
                drawn_fill(&look.body.pressed).filter(|_| pressed),
                "native-theme-gpui/widgets/button/variant.rs:49",
            ))
            .colors(edge_claim(
                "border",
                "input",
                stroke_color_of(&look.body.rest),
                stroke_width_of(&look.body.rest).filter(|_| line),
                "native-theme-gpui/widgets/button/variant.rs:81",
            ))
            .colors(edge_claim(
                "hovered border",
                "input",
                stroke_color_of(&look.body.hovered),
                stroke_width_of(&look.body.hovered).filter(|_| hovered_line),
                "native-theme-gpui/widgets/button/variant.rs:81",
            ))
            .colors(edge_claim(
                "pressed border",
                "input",
                stroke_color_of(&look.body.pressed),
                stroke_width_of(&look.body.pressed).filter(|_| pressed_line),
                "native-theme-gpui/widgets/button/variant.rs:81",
            ))
            .colors(stated_claim(
                "text",
                "button_foreground",
                text.then_some(look.label.rest),
                "native-theme-gpui/widgets/button/variant.rs:80",
            ))
            .colors(stated_claim(
                "hovered text",
                "button_foreground",
                hovered_text.then_some(look.label.hovered),
                "native-theme-gpui/widgets/button/variant.rs:80",
            ))
            .colors(stated_claim(
                "pressed text",
                "button_foreground",
                pressed_text.then_some(look.label.pressed),
                "native-theme-gpui/widgets/button/variant.rs:80",
            )),
    }
}

#[cfg(feature = "widgets")]
impl ButtonFill {
    /// What gives the fill `part` draws, the body under `r` of a button at
    /// `query` (a toolbar's, `toolbar`) with `pointer`, `HOVER` or `PRESSED`,
    /// or at rest.
    fn of(
        r: &NtTheme,
        query: ButtonQuery,
        toolbar: bool,
        pointer: WidgetState,
        part: &PartStyle,
    ) -> Self {
        let state = query.state | pointer;
        let (theirs, flat) = if toolbar {
            (r.toolbar.button(state), true)
        } else {
            let flat = query.variant.variant == native_theme::ButtonVariant::Flat;
            (r.button.body(query.state(state)), flat)
        };
        let on = query.state.contains(WidgetState::CHECKED);
        if drawn_fill(&theirs) == drawn_fill(part) {
            Self::Stated
        } else if component_variant(query, toolbar) || (pointer != WidgetState::NONE && !on) {
            Self::Component
        } else if flat {
            Self::SecondaryActive
        } else {
            Self::ButtonActive
        }
    }
}

/// A theme-drawn `widgets::Button` under the installed 0.8.0 theme `r`, as
/// `button` says it is drawn, `look` its look (`ButtonLook::of` at its
/// query): its body, label and icon colours at rest and, where it answers
/// the pointer, hovered and pressed; its font, its fade and its ring.
#[cfg(feature = "widgets")]
pub(crate) fn native_button(r: &NtTheme, button: NativeButton, look: &ButtonLook) -> WidgetInfo {
    let NativeButton {
        query,
        toolbar,
        icon,
        loading,
    } = button;
    let disabled = query.state.contains(WidgetState::DISABLED);
    let inert = disabled || loading;
    let variant = format!("{:?}", query.variant.variant);
    let states: String = [
        (query.state.contains(WidgetState::CHECKED), ", checked"),
        (query.state.contains(WidgetState::DEFAULT), ", default"),
        (disabled, ", disabled"),
        (loading, ", loading"),
    ]
    .into_iter()
    .filter_map(|(set, name)| set.then_some(name))
    .collect();
    let info = WidgetInfo::new("Button")
        .variant(format!(
            "{}{states}",
            if toolbar { "Toolbar" } else { variant.as_str() }
        ))
        .config("drawn by", NATIVE_BUTTON_DRAWN_BY)
        .config(
            "query",
            if toolbar {
                format!(
                    "toolbar.button, toolbar.button_label and toolbar.button_icon at {}",
                    query_state_text(query.state)
                )
            } else {
                format!(
                    "button.body, button.label and button.icon at {}, variant {variant}",
                    query_state_text(query.state)
                )
            },
        );
    let edge = |part: &PartStyle| stroke_width_of(part);
    let [rest, hovered, pressed] = [
        (WidgetState::NONE, &look.body.rest),
        (WidgetState::HOVER, &look.body.hovered),
        (WidgetState::PRESSED, &look.body.pressed),
    ]
    .map(|(pointer, part)| ButtonFill::of(r, query, toolbar, pointer, part));
    // The labels of a variant the theme has no rule for, and of a toolbar's
    // button in gpui-component's fill, gpui-component's.
    let own_label = |pointer: WidgetState, shown: Hsla| {
        let state = query.state | pointer;
        let stated = if toolbar {
            r.toolbar.button_label(state)
        } else {
            r.button.label(query.state(state))
        };
        (toolbar || component_variant(query, toolbar)) && text_color_of(&stated) != Some(shown)
    };
    // And the line of an outlined one where the theme's cannot be seen.
    let line_seen = |part: &PartStyle| {
        edge(part).is_some_and(|width| width > 0.0)
            && stroke_color_of(part).is_some_and(|colour| colour.a > 0.0)
    };
    let own_line = |pointer: WidgetState, part: &PartStyle| {
        component_variant(query, toolbar)
            && line_seen(part)
            && !line_seen(&r.button.body(query.state(query.state | pointer)))
    };
    let own_edge = own_line(WidgetState::NONE, &look.body.rest);
    let own_hovered_edge = own_line(WidgetState::HOVER, &look.body.hovered);
    let own_pressed_edge = own_line(WidgetState::PRESSED, &look.body.pressed);
    let own_text = own_label(WidgetState::NONE, look.label.rest);
    let own_hovered = own_label(WidgetState::HOVER, look.label.hovered);
    let own_pressed = own_label(WidgetState::PRESSED, look.label.pressed);
    let [own_rest, own_under, own_down] =
        [rest, hovered, pressed].map(|from| from == ButtonFill::Component);
    let own = ComponentDrawn {
        fills: [own_rest, own_under && !inert, own_down && !inert],
        lines: [
            own_edge,
            own_hovered_edge && !inert,
            own_pressed_edge && !inert,
        ],
        labels: [own_text, own_hovered && !inert, own_pressed && !inert],
    };
    let info = component_claims(info, r.is_dark(), query, toolbar, look, own);
    let info = if component_variant(query, toolbar) && rest == ButtonFill::Component {
        info.config(
            "colours",
            "gpui-component's Button's of the variant, on the standard button's box, the theme having no rule for the variant: a Danger one's fills and label, an outlined one's too and 1px of input as its line where the theme's button has none to be seen, a link's label, underlined, with no fill and no line but the one the focus gives the theme's button (gpui-component/button/button.rs, ButtonVariant; native-theme-gpui/widgets/button/variant.rs, Kit); an icon that states no colour otherwise is in its label's",
        )
    } else if !inert && (own_under || own_down) {
        info.config(
            "pointer's fills",
            "gpui-component's own where no rule of the theme fills the button under the pointer or pressed, a toolbar's hovered label then in its accent_foreground where no rule states that either (native-theme-gpui/widgets/button/variant.rs, pointed_fill and pointed_label)",
        )
    } else {
        info
    };
    let info = if matches!(rest, ButtonFill::SecondaryActive | ButtonFill::ButtonActive) {
        let (as_pressed, home) = if rest == ButtonFill::SecondaryActive {
            (
                ButtonQuery::flat(),
                "button.body(PRESSED; variant=Flat).fill",
            )
        } else {
            (ButtonQuery::default(), "button.body(PRESSED).fill")
        };
        let pressed = r.button.body(as_pressed.state(WidgetState::PRESSED));
        let from = if pressed.from_state.contains(PartStated::FILL) {
            format!("{home}, as gpui-component fills a selected Button as a pressed one")
        } else {
            format!("gpui-component's own of a selected Button, the theme stating no {home} either")
        };
        info.config(
            "selected fill",
            format!(
                "{from}: the theme states no fill for CHECKED; the same under the pointer and pressed, as a selected Button answers neither there (gpui-component/button/button.rs, ButtonVariant::selected; native-theme-gpui/mapping.rs, selected_fill; native-theme-gpui/widgets/button.rs, body_at)"
            ),
        )
    } else {
        info
    };
    let info = if toolbar {
        info.colors(stated_claim(
            "fill",
            "toolbar.button",
            drawn_fill(&look.body.rest).filter(|_| rest == ButtonFill::Stated),
            "native-theme-gpui/widgets/button.rs:345",
        ))
        .colors(stated_claim(
            "fill",
            "secondary_active",
            drawn_fill(&look.body.rest).filter(|_| rest == ButtonFill::SecondaryActive),
            "native-theme-gpui/mapping.rs:994",
        ))
        .colors(edge_claim(
            "border",
            "toolbar.button",
            stroke_color_of(&look.body.rest),
            edge(&look.body.rest),
            "native-theme-gpui/widgets/button.rs:345",
        ))
        .colors(stated_claim(
            "text",
            "toolbar.button_label",
            Some(look.label.rest),
            "native-theme-gpui/widgets/button.rs:354",
        ))
        .colors(icon.then_some(()).and_then(|()| {
            stated_claim(
                "icon",
                "toolbar.button_icon",
                Some(look.icon.rest),
                "native-theme-gpui/widgets/button.rs:374",
            )
        }))
    } else {
        info.colors(stated_claim(
            "fill",
            "button.body",
            drawn_fill(&look.body.rest).filter(|_| rest == ButtonFill::Stated),
            "native-theme-gpui/widgets/button.rs:347",
        ))
        .colors(stated_claim(
            "fill",
            "secondary_active",
            drawn_fill(&look.body.rest).filter(|_| rest == ButtonFill::SecondaryActive),
            "native-theme-gpui/mapping.rs:994",
        ))
        .colors(stated_claim(
            "fill",
            "button_active",
            drawn_fill(&look.body.rest).filter(|_| rest == ButtonFill::ButtonActive),
            "native-theme-gpui/mapping.rs:1041",
        ))
        .colors(edge_claim(
            "border",
            "button.body",
            stroke_color_of(&look.body.rest),
            edge(&look.body.rest).filter(|_| !own_edge),
            "native-theme-gpui/widgets/button.rs:347",
        ))
        .colors(stated_claim(
            "text",
            "button.label",
            (!own_text).then_some(look.label.rest),
            "native-theme-gpui/widgets/button.rs:364",
        ))
        .colors(icon.then_some(()).and_then(|()| {
            stated_claim(
                "icon",
                "button.icon",
                (!own_text).then_some(look.icon.rest),
                "native-theme-gpui/widgets/button.rs:381",
            )
        }))
    };
    let info = match (inert, toolbar) {
        (true, _) => info.config(
            "pointer",
            "none: an inert button keeps its look at rest under the pointer and pressed (native-theme-gpui/widgets/button.rs, PartFrame::new)",
        ),
        (false, true) => info
            .colors(stated_claim(
                "hovered fill",
                "toolbar.button",
                drawn_fill(&look.body.hovered).filter(|_| hovered == ButtonFill::Stated),
                "native-theme-gpui/widgets/button.rs:345",
            ))
            .colors(stated_claim(
                "hovered fill",
                "secondary_active",
                drawn_fill(&look.body.hovered).filter(|_| hovered == ButtonFill::SecondaryActive),
                "native-theme-gpui/mapping.rs:994",
            ))
            .colors(edge_claim(
                "hovered border",
                "toolbar.button",
                stroke_color_of(&look.body.hovered),
                edge(&look.body.hovered),
                "native-theme-gpui/widgets/button.rs:345",
            ))
            .colors(stated_claim(
                "pressed fill",
                "toolbar.button",
                drawn_fill(&look.body.pressed).filter(|_| pressed == ButtonFill::Stated),
                "native-theme-gpui/widgets/button.rs:345",
            ))
            .colors(stated_claim(
                "pressed fill",
                "secondary_active",
                drawn_fill(&look.body.pressed).filter(|_| pressed == ButtonFill::SecondaryActive),
                "native-theme-gpui/mapping.rs:994",
            ))
            .colors(edge_claim(
                "pressed border",
                "toolbar.button",
                stroke_color_of(&look.body.pressed),
                edge(&look.body.pressed),
                "native-theme-gpui/widgets/button.rs:345",
            ))
            .colors(stated_claim(
                "hovered text",
                "toolbar.button_label",
                (!own_hovered).then_some(look.label.hovered),
                "native-theme-gpui/widgets/button.rs:354",
            ))
            .colors(stated_claim(
                "pressed text",
                "toolbar.button_label",
                Some(look.label.pressed),
                "native-theme-gpui/widgets/button.rs:354",
            ))
            .colors(icon.then_some(()).and_then(|()| {
                stated_claim(
                    "hovered icon",
                    "toolbar.button_icon",
                    (!own_hovered).then_some(look.icon.hovered),
                    "native-theme-gpui/widgets/button.rs:374",
                )
            }))
            .colors(icon.then_some(()).and_then(|()| {
                stated_claim(
                    "pressed icon",
                    "toolbar.button_icon",
                    Some(look.icon.pressed),
                    "native-theme-gpui/widgets/button.rs:374",
                )
            })),
        (false, false) => info
            .colors(stated_claim(
                "hovered fill",
                "button.body",
                drawn_fill(&look.body.hovered).filter(|_| hovered == ButtonFill::Stated),
                "native-theme-gpui/widgets/button.rs:347",
            ))
            .colors(stated_claim(
                "hovered fill",
                "secondary_active",
                drawn_fill(&look.body.hovered).filter(|_| hovered == ButtonFill::SecondaryActive),
                "native-theme-gpui/mapping.rs:994",
            ))
            .colors(stated_claim(
                "hovered fill",
                "button_active",
                drawn_fill(&look.body.hovered).filter(|_| hovered == ButtonFill::ButtonActive),
                "native-theme-gpui/mapping.rs:1041",
            ))
            .colors(edge_claim(
                "hovered border",
                "button.body",
                stroke_color_of(&look.body.hovered),
                edge(&look.body.hovered).filter(|_| !own_hovered_edge),
                "native-theme-gpui/widgets/button.rs:347",
            ))
            .colors(stated_claim(
                "pressed fill",
                "button.body",
                drawn_fill(&look.body.pressed).filter(|_| pressed == ButtonFill::Stated),
                "native-theme-gpui/widgets/button.rs:347",
            ))
            .colors(stated_claim(
                "pressed fill",
                "secondary_active",
                drawn_fill(&look.body.pressed).filter(|_| pressed == ButtonFill::SecondaryActive),
                "native-theme-gpui/mapping.rs:994",
            ))
            .colors(stated_claim(
                "pressed fill",
                "button_active",
                drawn_fill(&look.body.pressed).filter(|_| pressed == ButtonFill::ButtonActive),
                "native-theme-gpui/mapping.rs:1041",
            ))
            .colors(edge_claim(
                "pressed border",
                "button.body",
                stroke_color_of(&look.body.pressed),
                edge(&look.body.pressed).filter(|_| !own_pressed_edge),
                "native-theme-gpui/widgets/button.rs:347",
            ))
            .colors(stated_claim(
                "hovered text",
                "button.label",
                (!own_hovered).then_some(look.label.hovered),
                "native-theme-gpui/widgets/button.rs:364",
            ))
            .colors(stated_claim(
                "pressed text",
                "button.label",
                (!own_pressed).then_some(look.label.pressed),
                "native-theme-gpui/widgets/button.rs:364",
            ))
            .colors(icon.then_some(()).and_then(|()| {
                stated_claim(
                    "hovered icon",
                    "button.icon",
                    (!own_hovered).then_some(look.icon.hovered),
                    "native-theme-gpui/widgets/button.rs:381",
                )
            }))
            .colors(icon.then_some(()).and_then(|()| {
                stated_claim(
                    "pressed icon",
                    "button.icon",
                    (!own_pressed).then_some(look.icon.pressed),
                    "native-theme-gpui/widgets/button.rs:381",
                )
            })),
    };
    let info = info.config("size", native_button_size(r, query, toolbar));
    let label = if toolbar {
        r.toolbar.button_label(query.state)
    } else {
        r.button.label(query)
    };
    let info = info.config(
        "font",
        format!(
            "{} (native-theme-gpui/widgets/mod.rs, LabelFont::of)",
            super::drawn_font(&label, super::LINE_AT_THE_MULTIPLIER)
        ),
    );
    let info = if !icon {
        info
    } else {
        info.config(
            "icon size",
            match look.icon_size {
                Some(size) => format!(
                    "{}px, {}.size, the label {}px after it (button.icon_text_gap)",
                    px_text(size.as_f32()),
                    if toolbar {
                        "toolbar.button_icon"
                    } else {
                        "button.icon"
                    },
                    px_text(look.gap.as_f32())
                ),
                None => format!(
                    "1rem, gpui-component's medium icon: the theme states no size (native-theme-gpui/widgets/button.rs, BUTTON_ICON_SIZE); the label {}px after it (button.icon_text_gap)",
                    px_text(look.gap.as_f32())
                ),
            },
        )
    };
    let info = match (disabled, loading, look.disabled_opacity) {
        (true, _, Some(opacity)) => info.config(
            "disabled",
            format!(
                "at {}, button.disabled_opacity, each colour above that the theme states for DISABLED as at rest, and a label's that it states as the standard button's at rest; one it states another for as it stands; the label and the icon on an opaque fill so faded are faded with it as one, over colors.window.background (native-theme-gpui/widgets/dim.rs, Dim)",
                percent_text(opacity)
            ),
        ),
        (true, _, None) => info.config(
            "disabled",
            "by the colours the theme states at DISABLED alone: it states no button.disabled_opacity",
        ),
        (false, true, _) => {
            let mut info = info.config(
                "loading",
                format!(
                    "the theme's spinner in the icon's place, in the icon's colour, the whole button, each colour above so faded, at {}, gpui-component's own fade of a loading button (native-theme-gpui/widgets/button.rs, LOADING_OPACITY)",
                    percent_text(native_theme_gpui::widgets::LOADING_OPACITY)
                ),
            );
            for claim in &mut info.colors {
                claim.value = claim
                    .value
                    .opacity(native_theme_gpui::widgets::LOADING_OPACITY);
            }
            info
        }
        (false, false, _) => info,
    };
    if disabled {
        return info.config(
            "focus ring",
            "none: a disabled button takes no focus; one disabled while it has the focus keeps its ring until the focus moves, dimmed as its parts are (native-theme-gpui/widgets/button.rs, Button)",
        );
    }
    let focused = query.state(query.state | WidgetState::FOCUSED);
    if toolbar {
        if r.toolbar.button_focus == Some(native_theme::ToolbarButtonFocus::Never) {
            return info.config(
                "focus ring",
                "none: the theme says a toolbar's button takes no focus, toolbar.button_focus, so it is no Tab stop and a press leaves the focus where it is (native-theme-gpui/widgets/button.rs, Button)",
            );
        }
        super::inputs::focus_ring(
            info,
            r,
            super::inputs::RingControl::Button,
            "button",
            &r.toolbar.button(focused.state),
            "button",
            native_theme_gpui::widgets::RingHomes::TOOLBAR_BUTTON,
        )
    } else {
        super::inputs::focus_ring(
            info,
            r,
            super::inputs::RingControl::Button,
            "button",
            &r.button.body(focused),
            "button",
            native_theme_gpui::widgets::RingHomes::BUTTON,
        )
    }
}
